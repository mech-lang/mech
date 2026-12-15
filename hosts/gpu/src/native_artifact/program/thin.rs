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
#[cfg(feature = "canonical-native-program-host-runtime")]
#[path = "thin/hosted_grid_jit.rs"]
mod hosted_grid_jit;
#[path = "thin/lower.rs"]
mod lower;
#[path = "thin/optimize.rs"]
mod optimize;
#[cfg(feature = "canonical-native-program-host-runtime")]
pub use hosted_grid_jit::HostedGridJit;
#[cfg(feature = "canonical-native-program-host")]
#[path = "thin/hosted_text_jit.rs"]
mod hosted_text_jit;
#[cfg(feature = "canonical-native-program-host")]
pub use hosted_text_jit::{HostedTextInterpreter, HostedTextJit};

#[cfg(feature = "canonical-native-program-host-runtime")]
use super::compiled_module::PackedGridSpec;

#[cfg(feature = "canonical-native-program-host-runtime")]
pub(super) fn has_grid_candidate(artifact: &ProgramArtifact) -> bool {
    use mech_engine::native_artifact::{NativeRotatedSquareCount, NativeSquareCount};
    NativeRotatedSquareCount::has_candidate(artifact) || NativeSquareCount::has_candidate(artifact)
}

/// The whole resource-hosted program must reduce to one captured input,
/// a finished grid kernel, and its decimal output effect.
#[cfg(feature = "canonical-native-program-host-runtime")]
pub(super) fn fused_grid_marker(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
) -> Option<PackedGridSpec> {
    let steps = lower::derive(plan).ok()?;
    match steps.as_slice() {
        [
            Step::Call(Helper::Stdin, read),
            Step::SquareCount {
                text: Arg::Register(0),
                needle,
            },
            Step::Call(Helper::StdoutWord, write),
        ] if read.is_empty() && write.as_slice() == [Arg::Register(1)] => {
            Some(PackedGridSpec::Aligned(*needle))
        }
        [
            Step::Call(Helper::Stdin, read),
            Step::PackShiftedRows {
                text: Arg::Register(0),
                needle,
            },
            Step::RotatedSquareCount(Arg::Register(1)),
            Step::Call(Helper::StdoutWord, write),
        ] if read.is_empty() && write.as_slice() == [Arg::Register(2)] => {
            Some(PackedGridSpec::Rotated(*needle))
        }
        _ => None,
    }
}

pub(super) fn define_grid<M: Module>(
    module: &mut M,
    limits: NativeCompileLimits,
    rotated: bool,
) -> Result<(cranelift_module::FuncId, u64, u64), NativeCompileError> {
    let mut context = module.make_context();
    let entry = emit::define_grid(module, &mut context, rotated)?;
    module
        .define_function(entry, &mut context)
        .map_err(backend)?;
    let code = context
        .compiled_code()
        .ok_or_else(|| backend("packed grid entry has no machine code"))?;
    let stack = compiled_stack_bytes(&code.buffer)?;
    let bytes = u64::from(code.code_info().total_size);
    limit("packed grid stack bytes", stack, limits.max_stack_bytes)?;
    limit("packed grid code bytes", bytes, limits.max_code_bytes)?;
    Ok((entry, stack, bytes))
}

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
    /// The control entry returns its single line after successful completion.
    pub direct_line: bool,
    /// The small context can keep both captured input and retained ranks inline.
    pub inline_ranked_input: bool,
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
    allow_inline_histogram: bool,
) -> Result<ThinProgramObject, NativeCompileError> {
    let mut module = object("mech_standalone", super::compiler::PROGRAM_CODEGEN_FLAGS)?;
    super::compiler::preflight(plan, &module, limits)?;
    plan.validate_current_visits().map_err(backend)?;
    let mut context = module.make_context();
    let mut inline_histogram = false;
    let mut captures_ranked_input = false;
    let (emission, child_stack, child_code) = match lower::derive(plan) {
        Ok(mut steps) => {
            // The restricted profile keeps ordinary text, arithmetic, range,
            // table and collection operations. Never combine a whole chain
            // into a different algorithm, even for a borrowed input.
            if !cfg!(feature = "thin-general") {
                optimize::linear(&mut steps);
            }
            inline_histogram = allow_inline_histogram
                && limits.max_stack_bytes >= u64::from(emit::decimal_histogram::COUNTER_BYTES)
                && steps.iter().any(|step| matches!(step, Step::DecimalHistogram { .. }));
            if !cfg!(feature = "thin-general")
                && allow_byte_entry
                && let Some((entry, stack, code)) = emit::borrowed::define(&mut module, &steps)?
            {
                if stack > limits.max_stack_bytes || code > limits.max_code_bytes {
                    return emit_thin_object(plan, limits, false, allow_inline_histogram);
                }
                return Ok(ThinProgramObject {
                    object: module.finish().emit().map_err(backend)?,
                    value_slots: 0,
                    output_lines: 1,
                    inline_text_slots: 0,
                    byte_entry: Some(entry),
                    direct_line: false,
                    inline_ranked_input: false,
                });
            }
            captures_ranked_input = inline_histogram && steps.iter().any(|step| {
                matches!(
                    step,
                    Step::DecimalHistogram {
                        text: Arg::Register(source),
                        ranks: Some(_),
                    } if matches!(steps.get(*source), Some(Step::Call(Helper::StdinBytes, _)))
                )
            });
            let packed = steps
                .iter()
                .any(|step| matches!(step, Step::RotatedSquareCount(_)))
                .then(|| define_grid(&mut module, limits, true))
                .transpose()?;
            let emission = emit::define(
                &mut module,
                &mut context,
                emit::Program::Linear {
                    steps: &steps,
                    inline_histogram,
                },
                packed.map(|(entry, _, _)| entry),
            )?;
            (emission,
                packed.map_or(0, |(_, stack, _)| stack),
                packed.map_or(0, |(_, _, bytes)| bytes))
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
                None,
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
    if inline_histogram && (stack > limits.max_stack_bytes || code_bytes > limits.max_code_bytes) {
        // Register spills and the actual frame layout are known after
        // codegen. Preserve admission for programs that need heap counters.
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
        direct_line: emission.direct_line,
        // Leave room in the stack allowance for the 16 KiB stdin prefix,
        // the inline value slots, and the host's helper frames.
        inline_ranked_input: captures_ranked_input
            && emission.value_slots <= 16
            && limits.max_stack_bytes - stack >= 32 * 1024,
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
    GraphemeMembership,
    JoinedGraphemeMembership,
    JoinedAsciiBits,
    JoinedByteBits,
    JoinedFirstPosition,
    JoinedTextMetrics,
    PackRows,
    PackShiftedRows,
    TextLength,
    JoinedTextLength,
    LineLength,
    Present,
    DecimalHistogram,
    RankedHistogram,
    TextBytes,
    Unique,
    Range,
    SelectorRange,
    Gather,
    WordSlice,
    Table,
    Sort,
    SortEnds,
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
            GraphemeMembership => ("mech_thin_grapheme_membership", 2),
            JoinedGraphemeMembership => ("mech_thin_joined_grapheme_membership", 2),
            JoinedAsciiBits => ("mech_thin_joined_ascii_bits", 3),
            JoinedByteBits => ("mech_thin_joined_byte_bits", 3),
            JoinedFirstPosition => ("mech_thin_joined_first_position", 3),
            JoinedTextMetrics => ("mech_thin_joined_text_metrics", 4),
            PackRows => ("mech_thin_pack_rows", 4),
            PackShiftedRows => ("mech_thin_pack_shifted_rows", 4),
            TextLength => ("mech_thin_text_len", 1),
            JoinedTextLength => ("mech_thin_joined_text_len", 1),
            LineLength => ("mech_thin_line_len", 1),
            Present => ("mech_thin_present_u64", 1),
            DecimalHistogram => ("mech_thin_decimal_histogram", 4),
            RankedHistogram => ("mech_thin_ranked_histogram", 6),
            TextBytes => ("mech_thin_text_bytes", 2),
            Unique => ("mech_thin_unique_u64", 1),
            Range => ("mech_thin_range", 2),
            SelectorRange => ("mech_thin_selector_range", 5),
            Gather => ("mech_thin_gather", 2),
            WordSlice => ("mech_thin_word_slice", 3),
            Table => ("mech_thin_table_u64", 2),
            Sort => ("mech_thin_sort_indices", 3),
            SortEnds => ("mech_thin_sort_ends", 5),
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
        joined: JoinedLines,
        table: AdjacentByteTable,
        comparison: mech_engine::resident::collection_reductions::WordComparison,
    },
    FilterRange(WordRange),
    JoinedFirstPosition {
        text: Arg,
        probes: Box<[u8]>,
    },
    SquareCount {
        text: Arg,
        needle: u8,
    },
    PackShiftedRows {
        text: Arg,
        needle: u8,
    },
    RotatedSquareCount(Arg),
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
    Sort(Arg, Vec<u64>, Option<RankEnds>),
    At(Arg, Arg),
    WordSlice {
        words: Arg,
        first: i64,
        last: i64,
    },
    LoadWord {
        slice: Arg,
        byte_offset: i32,
    },
    Counts {
        keys: Arg,
        probes: Arg,
    },
    DecimalHistogram {
        text: Arg,
        ranks: Option<HistogramRanks>,
    },
    Alias(Arg),
    HistogramColumn {
        histogram: Arg,
        offset: u8,
    },
    Arithmetic(mech_engine::native_artifact::NativeScalarOp, Arg, Arg),
}

/// Row positions to keep at each end of an ordered vector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RankEnds {
    first: u64,
    last: u64,
}

#[derive(Clone, Copy)]
struct HistogramRanks {
    ends: RankEnds,
    count_descending: bool,
    key_descending: bool,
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
