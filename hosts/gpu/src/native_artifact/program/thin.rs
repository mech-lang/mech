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

pub struct ThinProgramObject {
    pub object: Vec<u8>,
    /// Host value slots needed by a successful invocation.
    pub value_slots: usize,
    /// Lines the entry can queue for atomic publication.
    pub output_lines: usize,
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
    let mut module = object("mech_standalone", super::compiler::PROGRAM_CODEGEN_FLAGS)?;
    super::compiler::preflight(&plan, &module, limits)?;
    plan.validate_current_visits().map_err(backend)?;
    let steps = lower::derive(&plan)?;
    let mut context = module.make_context();
    let (entry, value_slots, output_lines) = emit::define(&mut module, &mut context, &steps)?;
    module
        .define_function(entry, &mut context)
        .map_err(backend)?;
    let code = context
        .compiled_code()
        .ok_or_else(|| backend("thin entry has no machine code"))?;
    limit(
        "compiled entry stack bytes",
        compiled_stack_bytes(&code.buffer)?,
        limits.max_stack_bytes,
    )?;
    limit(
        "code bytes",
        u64::from(code.code_info().total_size),
        limits.max_code_bytes,
    )?;
    Ok(ThinProgramObject {
        object: module.finish().emit().map_err(backend)?,
        value_slots,
        output_lines,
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
    Lines,
    LiteralText,
    JoinText,
    ConcatText,
    MapGraphemes,
    MapAscii,
    MapAsciiLines,
    TextLength,
    LineLength,
    Optional,
    Present,
    Unique,
    Range,
    SelectorRange,
    Gather,
    Table,
    Sort,
    Text,
    At,
    Stdout,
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
            Lines => ("mech_thin_text_lines", 1),
            LiteralText => ("mech_thin_literal_text", 2),
            JoinText => ("mech_thin_join_text", 2),
            ConcatText => ("mech_thin_concat_text", 2),
            MapGraphemes => ("mech_thin_map_graphemes", 5),
            MapAscii => ("mech_thin_map_ascii", 4),
            MapAsciiLines => ("mech_thin_map_ascii_lines", 7),
            TextLength => ("mech_thin_text_len", 1),
            LineLength => ("mech_thin_line_len", 1),
            Optional => ("mech_thin_optional_u64", 1),
            Present => ("mech_thin_present_u64", 1),
            Unique => ("mech_thin_unique_u64", 1),
            Range => ("mech_thin_range", 2),
            SelectorRange => ("mech_thin_selector_range", 5),
            Gather => ("mech_thin_gather", 2),
            Table => ("mech_thin_table_u64", 2),
            Sort => ("mech_thin_sort_indices", 3),
            Text => ("mech_thin_text_u64", 1),
            At => ("mech_thin_at", 3),
            Stdout => ("mech_thin_stdout_line", 1),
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
    FilterRange(WordRange),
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
    Counts {
        keys: Arg,
        probes: Arg,
    },
    Arithmetic(mech_engine::native_artifact::NativeScalarOp, Arg, Arg),
}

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
    Read { row: usize, index: LoopArg },
    Guard { condition: LoopArg, expected: bool },
}

struct WordRange {
    first: Arg,
    last: Arg,
    inclusive: bool,
    count_only: bool,
    rows: Vec<Arg>,
    steps: Vec<LoopStep>,
    yielded: LoopArg,
}
