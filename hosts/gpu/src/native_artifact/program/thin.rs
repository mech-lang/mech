//! Unmetered native computation with statically selected stdin and stdout.
use crate::native_artifact::codegen::backend::object;
use crate::native_artifact::compiler::{backend, compiled_stack_bytes, host_supported, limit};
use crate::native_artifact::{NativeCompileError, NativeCompileLimits};
use cranelift_module::Module;
use mech_core::FunctionCatalog;
use mech_engine::ProgramArtifact;
use mech_engine::native_artifact::lower_native_program_artifact_with_definition_table_limit;

#[path = "thin/emit.rs"]
mod emit;
#[path = "thin/lower.rs"]
mod lower;
#[path = "thin/optimize.rs"]
mod optimize;
#[cfg(feature = "canonical-native-program-host")]
#[path = "thin/hosted_text_jit.rs"]
mod hosted_text_jit;
#[cfg(feature = "canonical-native-program-host")]
pub use hosted_text_jit::{HostedTextInterpreter, HostedTextJit};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThinByteEntry {
    /// The borrowed entry handles all input and errors.
    Complete,
    /// A scan miss preserves stdin for a second native entry.
    CanMiss,
}

pub struct ThinProgramObject {
    pub object: Vec<u8>,
    /// Host value slots needed by a successful invocation.
    pub value_slots: usize,
    /// Lines the entry can queue for atomic publication.
    pub output_lines: usize,
    /// Per-invocation short text builders admitted in the caller stack.
    pub inline_text_slots: usize,
    /// The host lends a private, writable stdin buffer to the native word entry.
    pub byte_entry: Option<ThinByteEntry>,
    /// True when any emitted path can request the host's local word allocator.
    pub needs_word_pool: bool,
    /// The control entry returns its single line after successful completion.
    pub direct_line: bool,
}

impl ThinProgramObject {
    /// Size of one caller-owned ASCII builder slot.
    pub const INLINE_TEXT_BYTES: usize = 8 * 1024;
    /// Owner lane for a borrowed ASCII span with no multi-byte graphemes.
    pub const ASCII_SPAN_OWNER: u64 = u64::MAX - 1;
}

/// Build a host-target object with a direct stdin/stdout entry. The linker
/// admits the actual resource grants before supplying the thin host helpers.
pub fn emit_thin_program_object_with_limits(
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    limits: NativeCompileLimits,
) -> Result<ThinProgramObject, NativeCompileError> {
    host_supported()?;
    let plan = lower_native_program_artifact_with_definition_table_limit(
        artifact,
        catalog,
        limits.max_definition_table_bytes,
    )
    .map_err(backend)?;
    emit_thin_object(&plan, limits, true, true)
}

fn emit_thin_object(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    limits: NativeCompileLimits,
    allow_byte_entry: bool,
    allow_inline_scratch: bool,
) -> Result<ThinProgramObject, NativeCompileError> {
    let mut module = object("mech_standalone", super::compiler::PROGRAM_CODEGEN_FLAGS)?;
    super::compiler::preflight(plan, &module, limits)?;
    plan.validate_current_visits().map_err(backend)?;
    let mut context = module.make_context();
    let mut index_column = None;
    let (emission, child_stack, child_code) = match lower::derive(plan) {
        Ok(mut steps) => {
            // The restricted profile keeps ordinary text, arithmetic, range,
            // table and collection operations. Never combine a whole chain
            // into a different algorithm, even for a borrowed input.
            if !cfg!(feature = "thin-general") {
                optimize::linear(&mut steps);
            }
            // The shared page is optional. Preserve admission under a tight
            // stack or code budget by retrying without the private scratch.
            if allow_inline_scratch
                && limits.max_stack_bytes >= u64::from(emit::word_index::BYTES)
                && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
            {
                index_column = emit::word_index::candidate(&steps);
            }
            if !cfg!(feature = "thin-general")
                && allow_byte_entry
                && let Some((entry, stack, code)) = emit::borrowed::define(&mut module, &steps)?
            {
                if stack > limits.max_stack_bytes || code > limits.max_code_bytes {
                    return emit_thin_object(plan, limits, false, allow_inline_scratch);
                }
                return Ok(ThinProgramObject {
                    object: module.finish().emit().map_err(backend)?,
                    value_slots: 0,
                    output_lines: 1,
                    inline_text_slots: 0,
                    byte_entry: Some(entry),
                    needs_word_pool: false,
                    direct_line: false,
                });
            }
            let emission = emit::define(
                &mut module,
                &mut context,
                emit::Program::Linear {
                    steps: &steps,
                    index_column,
                },
            )?;
            (emission, 0, 0)
        }
        Err(_) => {
            let input = lower::stdin_observation(plan)?;
            let functions = emit::recursive_scalar::compile(&mut module, plan, limits)?;
            let emission = emit::define(
                &mut module,
                &mut context,
                emit::Program::Control {
                    plan,
                    input,
                    result: None,
                    max_stack_bytes: limits.max_stack_bytes,
                    recursive_entries: &functions.entries,
                },
            )?;
            (emission, functions.stack_bytes, functions.code_bytes)
        }
    };
    module
        .define_function(emission.entry, &mut context)
        .map_err(backend)?;
    let code = context
        .compiled_code()
        .ok_or_else(|| backend("thin entry has no machine code"))?;
    let stack = compiled_stack_bytes(&code.buffer)?
        .checked_add(child_stack)
        .ok_or_else(|| backend("thin entry stack bound overflows"))?;
    let code_bytes = u64::from(code.code_info().total_size)
        .checked_add(child_code)
        .ok_or_else(|| backend("thin entry code size overflows"))?;
    if index_column.is_some()
        && (stack > limits.max_stack_bytes || code_bytes > limits.max_code_bytes)
    {
        // Register spills and the actual frame layout are known after
        // codegen. Retry using the ordinary collection operations and heap counters.
        return emit_thin_object(plan, limits, allow_byte_entry, false);
    }
    limit("compiled entry stack bytes", stack, limits.max_stack_bytes)?;
    limit("code bytes", code_bytes, limits.max_code_bytes)?;
    Ok(ThinProgramObject {
        object: module.finish().emit().map_err(backend)?,
        value_slots: emission.value_slots,
        output_lines: emission.output_lines,
        // Leave room for the stdin prefix and other helper frames.
        inline_text_slots: emission.text_builders.min(
            usize::try_from((limits.max_stack_bytes - stack).saturating_sub(32 * 1024) / ThinProgramObject::INLINE_TEXT_BYTES as u64)
                .unwrap_or(usize::MAX),
        ),
        byte_entry: None,
        needs_word_pool: emission.needs_word_pool,
        direct_line: emission.direct_line,
    })
}

// Registers refer to earlier operations in evaluation order. Only direct,
// compile-selected imports and native arithmetic are emitted into the Object.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Arg {
    Literal(u64),
    Register(usize),
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Helper {
    Stdin,
    StdinWithCapacity,
    StdinBytes,
    LiteralText,
    JoinText,
    ConcatText,
    MapGraphemes,
    MapAscii,
    MapAsciiLines,
    MissingMapKey,
    GraphemeMembership,
    JoinedGraphemeMembership,
    JoinedAsciiBits,
    JoinedByteBits,
    JoinedFirstPosition,
    JoinedTextMetrics,
    TextLength,
    JoinedTextLength,
    LineLength,
    Present,
    TextBytes,
    Unique,
    Range,
    SelectorRange,
    Gather,
    Table,
    Sort,
    Text,
    At,
    Stdout,
    StdoutWord,
    Length,
    Data,
    Zeroed,
    DataMut,
    Truncate,
}
impl Helper {
    fn abi(self) -> (&'static str, usize) {
        use Helper::*;
        match self {
            Stdin => ("mech_thin_stdin_text", 0),
            StdinWithCapacity => ("mech_thin_stdin_text_with_capacity", 1),
            StdinBytes => ("mech_thin_stdin_bytes", 0),
            LiteralText => ("mech_thin_literal_text", 2),
            JoinText => ("mech_thin_join_text", 2),
            ConcatText => ("mech_thin_concat_text", 2),
            MapGraphemes => ("mech_thin_map_graphemes", 5),
            MapAscii => ("mech_thin_map_ascii", 4),
            MapAsciiLines => ("mech_thin_map_ascii_lines", 7),
            MissingMapKey => ("mech_thin_missing_map_key", 1),
            GraphemeMembership => ("mech_thin_grapheme_membership", 2),
            JoinedGraphemeMembership => ("mech_thin_joined_grapheme_membership", 2),
            JoinedAsciiBits => ("mech_thin_joined_ascii_bits", 3),
            JoinedByteBits => ("mech_thin_joined_byte_bits", 3),
            JoinedFirstPosition => ("mech_thin_joined_first_position", 3),
            JoinedTextMetrics => ("mech_thin_joined_text_metrics", 4),
            TextLength => ("mech_thin_text_len", 1),
            JoinedTextLength => ("mech_thin_joined_text_len", 1),
            LineLength => ("mech_thin_line_len", 1),
            Present => ("mech_thin_present_u64", 1),
            TextBytes => ("mech_thin_text_bytes", 2),
            Unique => ("mech_thin_unique_u64", 1),
            Range => ("mech_thin_range", 2),
            SelectorRange => ("mech_thin_selector_range", 5),
            Gather => ("mech_thin_gather", 2),
            Table => ("mech_thin_table_u64", 2),
            Sort => ("mech_thin_sort_indices", 3),
            Text => ("mech_thin_text_u64", 1),
            At => ("mech_thin_at", 3),
            Stdout => ("mech_thin_stdout_line", 1),
            StdoutWord => ("mech_thin_stdout_word", 1),
            Length => ("mech_thin_len", 1),
            Data => ("mech_thin_data", 1),
            Zeroed => ("mech_thin_zeroed", 1),
            DataMut => ("mech_thin_data_mut", 1),
            Truncate => ("mech_thin_truncate", 2),
        }
    }
}
enum Step {
    Call(Helper, Vec<Arg>),
    LiteralText(Box<str>),
    MapGraphemes {
        text: Arg,
        map: std::sync::Arc<[(Box<str>, u64)]>,
        joined: Option<JoinedLines>,
    },
    MappedAdjacent {
        text: Arg,
        map: std::sync::Arc<[(Box<str>, u64)]>,
        table: AdjacentByteTable,
        comparison: mech_engine::resident::collection_reductions::WordComparison,
    },
    FilterRange(WordRange),
    JoinedFirstPosition {
        text: Arg,
        probes: Box<[u8]>,
    },
    SelectedFirst(Arg),
    AdjacentCount {
        words: Arg,
        length: Arg,
        comparison: mech_engine::resident::collection_reductions::WordComparison,
    },
    U64Range(Arg, Arg),
    SelectorRange {
        args: [Arg; 5],
        length: Option<u64>,
    },
    UnsignedPosition(Arg),
    FromEnd(Arg, u64),
    Table(Vec<Arg>),
    Sort(Arg, Vec<u64>),
    At(Arg, Arg),
    LoadWord {
        slice: Arg,
        byte_offset: i32,
    },
    Counts {
        keys: Arg,
        probes: Arg,
    },
    Alias(Arg),
    Arithmetic(mech_engine::native_artifact::NativeScalarOp, Arg, Arg),
}

struct AdjacentByteTable {
    previous: u8,
    lookup: AdjacentByteLookup,
}

enum AdjacentByteLookup {
    /// Valid entries encode the word with bit seven set. Holes map to zero.
    Window {
        base: u8,
        words: [u8; 32],
        upper: bool,
    },
    /// Verify the original key after indexing, since unrelated bytes can
    /// share the same four-bit index.
    Hashed {
        shift: u8,
        keys: [u8; 16],
        words: [u8; 16],
    },
}

#[derive(Clone)]
struct JoinedLines {
    affix: Box<str>,
    append: bool,
}

/// Operands of one canonical U64 collection body's straight-line path.
#[derive(Clone, Copy)]
enum LoopArg {
    Ordinal,
    Capture(Arg),
    Local(usize),
}

enum LoopStep {
    Scalar(mech_engine::native_artifact::NativeScalarOp, Vec<LoopArg>),
    Read {
        row: usize,
        index: LoopArg,
    },
    SetContains {
        row: usize,
        member: LoopArg,
        negated: bool,
    },
    Guard {
        condition: LoopArg,
        expected: bool,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TextSource {
    Text(Arg),
    JoinedLines(Arg),
}

#[derive(Debug, Eq, PartialEq)]
enum RangeRow {
    Words(Arg),
    GraphemeMembership { text: TextSource, probes: Arg },
    JoinedAsciiBits { source: Arg, probes: Box<[u8]>, ascii_source: bool },
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum RangeResult {
    All,
    Length,
    First,
}

struct WordRange {
    first: Arg,
    last: Arg,
    inclusive: bool,
    result: RangeResult,
    rows: Vec<RangeRow>,
    steps: Vec<LoopStep>,
    yielded: LoopArg,
}
