//! Share repeated checked regions with explicit continuation boundaries.
use super::checked_entry::resources::ResourceModule;
use super::{body_relocations::matching_relocations, checked_byte_append::ShortAppend};
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, compiled_stack_bytes},
    program::codegen::cfg_cleanup::{controller_passthrough, eliminate_dead_values},
};
use cranelift_codegen::{
    Context,
    control::ControlPlane,
    cursor::{Cursor, FuncCursor},
    dominator_tree::DominatorTree,
    flowgraph::ControlFlowGraph,
    ir::{
        AbiParam, Block, BlockArg, Function, Inst, InstBuilder, InstructionData, Layout, MemFlags,
        Opcode, Signature, StackSlot, StackSlotData, StackSlotKind, Value, ValueDef,
        condcodes::IntCC, types,
    },
};
use cranelift_module::{FuncId, Linkage, Module, ModuleError, ModuleReloc};
use std::{
    cell::OnceCell,
    collections::{BTreeMap, BTreeSet},
};

#[path = "checked_refusal_bounds.rs"]
mod refusal_bounds;
#[path = "checked_region_body.rs"]
mod region_body;
#[path = "checked_region_inputs.rs"]
mod region_inputs;
#[path = "checked_region_literals.rs"]
mod region_literals;
#[path = "checked_region_outputs.rs"]
mod region_outputs;

const MAX_PACKET_WORDS: usize = 256;
const MAX_DIRECT_INPUT_WORDS: usize = 40;
const APPLE_INTEGER_REGISTERS: usize = 8;
const FIRST_ERROR_TAG: i64 = 2;

#[derive(Clone, Copy)]
pub(super) struct Candidate {
    pub resume: Option<Block>,
    pub start: Block,
    pub exit: Block,
    pub header: usize,
    pub origin_base: Option<u32>,
    pub span: usize,
}

impl Candidate {
    fn origin_base(self) -> i64 {
        self.origin_base.map_or(self.header as i64, i64::from)
    }

    fn exits(self) -> [Option<Block>; 2] {
        [self.resume, Some(self.exit)]
    }
}

pub(super) fn controller_candidates(
    ranges: &str,
    source: &[Option<Block>],
) -> Result<Vec<Candidate>, NativeCompileError> {
    let mut result = Vec::new();
    for pair in ranges.split(',') {
        let (first, last) = pair
            .split_once(':')
            .ok_or_else(|| backend("expected controller entry:continuation"))?;
        let header = first.parse::<usize>().map_err(backend)?;
        let end = last.parse::<usize>().map_err(backend)?;
        if end <= header || end >= source.len() {
            return Err(backend("controller window is outside the requested Plan"));
        }
        let (Some(start), Some(exit)) = (source[header], source[end]) else {
            eprintln!("compact checked controller {header} has an unreachable boundary");
            continue;
        };
        result.push(Candidate {
            resume: None,
            start,
            exit,
            header,
            origin_base: None,
            span: end - header,
        });
    }
    Ok(result)
}

#[derive(Clone)]
struct Traversal {
    candidate: Candidate,
    blocks: BTreeSet<Block>,
    retained_returns: BTreeSet<Block>,
    inputs: Vec<Value>,
    input_roles: BTreeMap<Inst, Vec<Option<usize>>>,
    outputs: Vec<Value>,
    aligned_outputs: Vec<Value>,
    finish: Vec<Value>,
    passthrough: BTreeMap<Value, Value>,
    live_captures: Vec<usize>,
    packed_inputs: bool,
    register_inputs: bool,
    register_outputs: bool,
    return_error_origin: bool,
    constants: Vec<Value>,
    slots: Vec<StackSlot>,
    literals: Vec<region_literals::Capture>,
}

#[derive(Clone, Copy)]
struct CallSlots {
    result: Option<StackSlot>,
    captures: Option<StackSlot>,
}

fn targets(f: &Function, inst: Inst) -> &[cranelift_codegen::ir::BlockCall] {
    f.dfg.insts[inst].branch_destination(&f.dfg.jump_tables, &f.dfg.exception_tables)
}

fn inputs(f: &Function, inst: Inst) -> impl Iterator<Item = Value> + '_ {
    f.dfg.inst_args(inst).iter().copied().chain(
        targets(f, inst)
            .iter()
            .flat_map(|edge| edge.args(&f.dfg.value_lists))
            .filter_map(|arg| match arg {
                BlockArg::Value(value) => Some(value),
                _ => None,
            }),
    )
}

fn referenced_slot(data: &InstructionData) -> Option<StackSlot> {
    match *data {
        InstructionData::StackLoad { stack_slot, .. }
        | InstructionData::StackStore { stack_slot, .. } => Some(stack_slot),
        _ => None,
    }
}

fn value_block(f: &Function, value: Value) -> Option<Block> {
    match f.dfg.value_def(value) {
        ValueDef::Param(block, _) => Some(block),
        ValueDef::Result(inst, _) => f.layout.inst_block(inst),
        _ => None,
    }
}

fn bounded_relative_origin(f: &Function, origin: Value, base: i64) -> Option<i64> {
    let ValueDef::Result(inst, _) = f.dfg.value_def(f.dfg.resolve_aliases(origin)) else {
        return None;
    };
    let InstructionData::UnaryImm {
        opcode: Opcode::Iconst,
        imm,
    } = f.dfg.insts[inst]
    else {
        return None;
    };
    u32::try_from(i64::from(imm))
        .ok()?
        .checked_sub(u32::try_from(base).ok()?)
        .map(i64::from)
}

fn relative_error_origin(
    pos: &mut FuncCursor<'_>,
    origin: Value,
    base: i64,
    compose_origins: bool,
) -> Value {
    let mut source = origin;
    let mut offset = -base;
    if let ValueDef::Result(producer, _) = pos.func.dfg.value_def(origin) {
        match pos.func.dfg.insts[producer] {
            InstructionData::UnaryImm {
                opcode: Opcode::Iconst,
                imm,
            } => {
                return pos
                    .ins()
                    .iconst(types::I64, imm.bits().wrapping_add(offset));
            }
            InstructionData::BinaryImm64 {
                opcode: Opcode::IaddImm,
                arg,
                imm,
            } if compose_origins => {
                // A nested checked call already restored its origin relative
                // to the caller. Combine the two wrapping translations.
                source = arg;
                offset = offset.wrapping_add(imm.bits());
            }
            _ => {}
        }
    }
    pos.ins().iadd_imm(source, offset)
}

fn use_blocks(f: &Function) -> Vec<Vec<Block>> {
    let mut users = vec![Vec::new(); f.dfg.num_values()];
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            for value in inputs(f, inst).map(|v| f.dfg.resolve_aliases(v)) {
                let blocks = &mut users[value.as_u32() as usize];
                if blocks.last() != Some(&block) {
                    blocks.push(block);
                }
            }
        }
    }
    users
}

fn region_instructions(f: &Function, start: Block, blocks: &BTreeSet<Block>) -> Vec<Inst> {
    let mut pending = vec![start];
    let mut visited = BTreeSet::new();
    let mut result = Vec::new();
    while let Some(block) = pending.pop() {
        if !blocks.contains(&block) || !visited.insert(block) {
            continue;
        }
        result.extend(f.layout.block_insts(block));
        let inst = f
            .layout
            .last_inst(block)
            .expect("proved region block has a terminator");
        pending.extend(
            targets(f, inst)
                .iter()
                .rev()
                .map(|edge| edge.block(&f.dfg.value_lists)),
        );
    }
    result
}

fn in_use_order<T: Copy + Ord>(
    mut required: BTreeSet<T>,
    uses: impl IntoIterator<Item = T>,
) -> Vec<T> {
    let mut order = Vec::with_capacity(required.len());
    order.extend(uses.into_iter().filter(|value| required.remove(value)));
    order.extend(required);
    order
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RegionKind {
    Refusal,
    Controller { direct_inputs: usize },
    Phase,
    Continuation { direct_inputs: usize },
}

impl RegionKind {
    fn is_continuation(self) -> bool {
        matches!(self, Self::Continuation { .. })
    }

    fn direct_input_limit(self) -> usize {
        match self {
            Self::Controller { direct_inputs } | Self::Continuation { direct_inputs } => {
                direct_inputs
            }
            Self::Refusal | Self::Phase => 0,
        }
    }
}

fn local_cold_return(function: &Function, block: Block, origin_base: i64) -> bool {
    let Some(end) = function.layout.last_inst(block) else {
        return false;
    };
    if !function.layout.is_cold(block)
        || function.dfg.insts[end].opcode() != Opcode::Return
        || function
            .layout
            .block_insts(block)
            .any(|inst| inst != end && function.dfg.insts[inst].opcode() != Opcode::Iconst)
    {
        return false;
    }
    let [status, origin] = *function.dfg.inst_args(end) else {
        return false;
    };
    let status = function.dfg.resolve_aliases(status);
    let origin = function.dfg.resolve_aliases(origin);
    // Both returned words are defined in this block. The enclosing region
    // still checks all captures, output uses, and the relative error origin.
    [status, origin].into_iter().all(|value| {
        function.dfg.value_type(value) == types::I64 && value_block(function, value) == Some(block)
    }) && bounded_relative_origin(function, origin, origin_base).is_some()
}

fn plan(
    compiler_inputs: &CompilationInputs,
    f: &Function,
    cfg: &ControlFlowGraph,
    users: &[Vec<Block>],
    dominance: Option<&DominatorTree>,
    candidate: Candidate,
    pack_large_refusals: bool,
    order_captures: bool,
    kind: RegionKind,
) -> Result<Traversal, &'static str> {
    let exits = candidate.exits();
    let controller = candidate.resume.is_none();
    if exits.contains(&Some(candidate.start))
        || candidate.resume == Some(candidate.exit)
        || [
            Some(candidate.start),
            candidate.resume,
            Some(candidate.exit),
        ]
        .iter()
        .flatten()
        .any(|&b| !f.layout.is_block_inserted(b))
    {
        return Err("entry or continuation did not survive cleanup");
    }
    let mut blocks = BTreeSet::new();
    let mut todo = vec![candidate.start];
    while let Some(block) = todo.pop() {
        if exits.contains(&Some(block)) || !blocks.insert(block) {
            continue;
        }
        let block_limit = if controller { 12_288 } else { 3_072 };
        if blocks.len() > block_limit || f.layout.entry_block() == Some(block) {
            return Err("region exceeded the block budget or reached the function entry");
        }
        let end = f.layout.last_inst(block).ok_or("empty region block")?;
        if !matches!(
            f.dfg.insts[end].opcode(),
            Opcode::Jump | Opcode::Brif | Opcode::Return
        ) {
            return Err("unsupported region terminator");
        }
        todo.extend(
            targets(f, end)
                .iter()
                .map(|edge| edge.block(&f.dfg.value_lists)),
        );
    }
    let mut arguments = BTreeSet::new();
    let mut constants = BTreeSet::new();
    let mut slots = BTreeSet::new();
    if !cfg
        .pred_iter(candidate.start)
        .any(|pred| !blocks.contains(&pred.block))
    {
        return Err("region has no external entry");
    }
    let mut outputs = Vec::new();
    let single_exit_dominance = dominance.filter(|_| {
        cfg.pred_iter(candidate.exit)
            .all(|pred| blocks.contains(&pred.block))
    });
    let allow_retained_returns = kind.is_continuation()
        && compiler_inputs
            .var_os("MECH_COMPACT_KEEP_SHARED_TERMINAL_RETURNS")
            .is_some();
    let mut retained_returns = BTreeSet::new();
    for &block in &blocks {
        let entry = block == candidate.start;
        if !(entry && controller)
            && cfg
                .pred_iter(block)
                .any(|pred| blocks.contains(&pred.block) == entry)
        {
            if entry
                || !allow_retained_returns
                || !local_cold_return(f, block, candidate.origin_base())
            {
                return Err("edge crosses the region entry boundary");
            }
            // The helper copies the return. Keeping this block in the caller
            // preserves external edges and their original status and origin.
            retained_returns.insert(block);
        }
        let definitions = f.dfg.block_params(block).iter().copied().chain(
            f.layout
                .block_insts(block)
                .flat_map(|inst| f.dfg.inst_results(inst).iter().copied()),
        );
        for value in definitions {
            let mut outside = users[value.as_u32() as usize]
                .iter()
                .copied()
                .filter(|user| !blocks.contains(user))
                .peekable();
            if outside.peek().is_none() {
                continue;
            }
            // The result packet restores direct uses on the normal exit. If
            // there is also a resume edge, its code must never need that value.
            if !(controller || kind == RegionKind::Phase)
                || !single_exit_dominance.is_some_and(|dom| {
                    dom.dominates(block, candidate.exit, &f.layout)
                        && (controller
                            || outside.all(|user| dom.dominates(candidate.exit, user, &f.layout)))
                })
            {
                return Err("value escapes without a dominated continuation");
            }
            outputs.push(value);
        }
        for inst in f.layout.block_insts(block) {
            for value in inputs(f, inst)
                .map(|v| f.dfg.resolve_aliases(v))
                .filter(|&v| !value_block(f, v).is_some_and(|b| blocks.contains(&b)))
            {
                if let ValueDef::Result(producer, _) = f.dfg.value_def(value)
                    && matches!(
                        f.dfg.insts[producer].opcode(),
                        Opcode::Iconst | Opcode::F32const | Opcode::F64const
                    )
                {
                    constants.insert(value);
                } else {
                    arguments.insert(value);
                }
            }
            if matches!(
                f.dfg.insts[inst].opcode(),
                Opcode::DynamicStackLoad
                    | Opcode::DynamicStackStore
                    | Opcode::DynamicStackAddr
                    | Opcode::ReturnCall
                    | Opcode::ReturnCallIndirect
                    | Opcode::TryCall
                    | Opcode::TryCallIndirect
                    | Opcode::BrTable
            ) {
                return Err("unsupported region instruction");
            }
            slots.extend(referenced_slot(&f.dfg.insts[inst]));
        }
    }
    arguments.extend(f.dfg.block_params(candidate.start));
    let input_words = arguments.len() + slots.len();
    let finish = f.dfg.block_params(candidate.exit);
    let output_words = finish.len() + outputs.len();
    let resume_words = candidate
        .resume
        .map_or(0, |resume| f.dfg.block_params(resume).len());
    let direct_limit = kind.direct_input_limit();
    let direct_captures = direct_limit != 0 && input_words <= direct_limit && output_words <= 32;
    // A refusal that fits the original bounds keeps its existing native ABI.
    let packed_inputs = (controller && !direct_captures)
        || kind == RegionKind::Phase
        || pack_large_refusals
            && (input_words > MAX_DIRECT_INPUT_WORDS || output_words.max(resume_words) > 32);
    let (input_limit, output_limit) = if packed_inputs {
        (MAX_PACKET_WORDS, MAX_PACKET_WORDS)
    } else {
        (MAX_DIRECT_INPUT_WORDS, 32)
    };
    if controller {
        eprintln!(
            "compact checked controller {} boundary: {} blocks, {} inputs, {} outputs",
            candidate.header,
            blocks.len(),
            input_words,
            output_words,
        );
    }
    if input_words > input_limit
        || packed_inputs
            && arguments
                .iter()
                .any(|&value| f.dfg.value_type(value).bytes() > 8)
    {
        return Err("live inputs exceed the call boundary budget");
    }
    if output_words.max(resume_words) > output_limit
        || exits
            .iter()
            .flatten()
            .flat_map(|&exit| f.dfg.block_params(exit))
            .chain(&outputs)
            .any(|&value| f.dfg.value_type(value).bytes() > 8)
    {
        return Err("live outputs exceed the call boundary budget");
    }
    let passthrough = dominance
        .filter(|_| packed_inputs || direct_captures)
        .map(|dom| {
            let resume = candidate
                .resume
                .iter()
                .flat_map(|&block| f.dfg.block_params(block));
            controller_passthrough(
                f,
                cfg,
                dom,
                candidate.start,
                &blocks,
                finish.iter().chain(&outputs).chain(resume).copied(),
            )
        })
        .unwrap_or_default();
    let (captures, constants, slots) = if order_captures {
        let instructions = region_instructions(f, candidate.start, &blocks);
        let operands = || {
            f.dfg
                .block_params(candidate.start)
                .iter()
                .copied()
                .chain(instructions.iter().flat_map(|&inst| inputs(f, inst)))
                .map(|value| f.dfg.resolve_aliases(value))
        };
        (
            in_use_order(arguments, operands()),
            in_use_order(constants, operands()),
            in_use_order(
                slots,
                instructions
                    .iter()
                    .filter_map(|&inst| referenced_slot(&f.dfg.insts[inst])),
            ),
        )
    } else {
        (
            arguments.into_iter().collect(),
            constants.into_iter().collect(),
            slots.into_iter().collect(),
        )
    };
    if !retained_returns.is_empty() {
        eprintln!(
            "compact checked region {} retains {} shared returns",
            candidate.header,
            retained_returns.len()
        );
    }
    Ok(Traversal {
        candidate,
        blocks,
        retained_returns,
        inputs: captures,
        input_roles: BTreeMap::new(),
        outputs,
        aligned_outputs: Vec::new(),
        finish: finish.to_vec(),
        passthrough,
        live_captures: Vec::new(),
        packed_inputs,
        register_inputs: false,
        register_outputs: false,
        return_error_origin: false,
        constants,
        slots,
        literals: Vec::new(),
    })
}

impl Traversal {
    fn has_bounded_error_origins(&self, f: &Function) -> bool {
        let mut returns = self
            .blocks
            .iter()
            .filter_map(|&block| f.layout.last_inst(block))
            .filter(|&inst| f.dfg.insts[inst].opcode() == Opcode::Return)
            .peekable();
        returns.peek().is_some()
            && returns.all(|inst| {
                let [_, origin] = *f.dfg.inst_args(inst) else {
                    return false;
                };
                bounded_relative_origin(f, origin, self.candidate.origin_base()).is_some()
            })
    }

    fn output_words(&self) -> usize {
        if !self.aligned_outputs.is_empty() {
            return self.aligned_outputs.len();
        }
        self.finish
            .iter()
            .chain(&self.outputs)
            .filter(|v| !self.passthrough.contains_key(v))
            .count()
    }

    fn resume_output_words(&self, f: &Function) -> usize {
        self.candidate.resume.map_or(0, |resume| {
            f.dfg
                .block_params(resume)
                .iter()
                .filter(|v| !self.passthrough.contains_key(v))
                .count()
        })
    }

    fn can_return_register_outputs(&self, f: &Function) -> bool {
        if f.signature.call_conv != cranelift_codegen::isa::CallConv::AppleAarch64
            || self.candidate.resume.is_some()
            || !(1..=APPLE_INTEGER_REGISTERS - 2).contains(&self.output_words())
        {
            return false;
        }
        let is_word = |&value| f.dfg.value_type(value) == types::I64;
        if self.aligned_outputs.is_empty() {
            self.finish
                .iter()
                .chain(&self.outputs)
                .filter(|value| !self.passthrough.contains_key(value))
                .all(is_word)
        } else {
            self.aligned_outputs.iter().all(is_word)
        }
    }

    fn signature(&self, f: &Function) -> Signature {
        let mut result = Signature::new(f.signature.call_conv);
        if self.packed_inputs {
            result.params.push(AbiParam::new(types::I64));
        } else {
            result.params = self
                .inputs
                .iter()
                .map(|&v| AbiParam::new(f.dfg.value_type(v)))
                .collect();
            result
                .params
                .extend((0..self.slots.len()).map(|_| AbiParam::new(types::I64)));
            result.params.extend(
                self.literals
                    .iter()
                    .map(|capture| AbiParam::new(capture.ty)),
            );
        }
        if !self.register_outputs {
            result.params.push(AbiParam::new(types::I64));
        }
        let output_words = if self.register_outputs {
            self.output_words()
        } else {
            0
        };
        result
            .returns
            .extend((0..2 + output_words).map(|_| AbiParam::new(types::I64)));
        result
    }

    fn body(
        &mut self,
        f: &Function,
        signature: &Signature,
        compose_origins: bool,
        register_inputs: bool,
    ) -> (Function, BTreeMap<Value, Value>) {
        let mut body = f.clone();
        body.layout = Layout::new();
        body.sized_stack_slots = Default::default();
        body.signature = signature.clone();
        let entry = body.dfg.make_block();
        body.layout.append_block(entry);
        let mut params = signature
            .params
            .iter()
            .map(|p| body.dfg.append_block_param(entry, p.value_type))
            .collect::<Vec<_>>();
        let packet = (!self.register_outputs).then(|| params.pop().unwrap());
        let mut capture_loads = Vec::new();
        if self.packed_inputs {
            let capture = params[0];
            let capture_types = self
                .inputs
                .iter()
                .map(|&v| f.dfg.value_type(v))
                .chain(std::iter::repeat_n(types::I64, self.slots.len()))
                .chain(self.literals.iter().map(|literal| literal.ty));
            let mut pos = FuncCursor::new(&mut body);
            pos.goto_bottom(entry);
            params = capture_types
                .enumerate()
                .map(|(index, ty)| {
                    pos.ins().load(
                        ty,
                        MemFlags::new().with_notrap(),
                        capture,
                        (index * 8) as i32,
                    )
                })
                .collect();
            capture_loads = params
                .iter()
                .map(|&value| {
                    let ValueDef::Result(inst, _) = body.dfg.value_def(value) else {
                        unreachable!()
                    };
                    inst
                })
                .collect();
        }
        let input_roles = if self.input_roles.is_empty() {
            Vec::new()
        } else {
            params[..self.inputs.len()].to_vec()
        };
        let mut params = params.into_iter();
        let mut map = self
            .inputs
            .iter()
            .copied()
            .zip(params.by_ref())
            .collect::<BTreeMap<_, _>>();
        let slots = self
            .slots
            .iter()
            .copied()
            .zip(params.by_ref())
            .collect::<BTreeMap<_, _>>();
        map.extend(
            self.literals
                .iter()
                .zip(params)
                .flat_map(|(capture, parameter)| {
                    capture.values.iter().map(move |&value| (value, parameter))
                }),
        );
        for &constant in &self.constants {
            if map.contains_key(&constant) {
                continue;
            }
            let ValueDef::Result(inst, _) = f.dfg.value_def(constant) else {
                unreachable!()
            };
            let copied = body.dfg.clone_inst(inst);
            body.layout.append_inst(copied, entry);
            map.insert(constant, body.dfg.first_result(copied));
        }
        let entry_args = f
            .dfg
            .block_params(self.candidate.start)
            .iter()
            .map(|v| map[v].into())
            .collect::<Vec<_>>();
        let mut pos = FuncCursor::new(&mut body);
        pos.goto_bottom(entry);
        pos.ins().jump(self.candidate.start, &entry_args);
        // The copied entry block retains its own phi parameters.
        for value in f.dfg.block_params(self.candidate.start) {
            map.remove(value);
        }
        let exit_blocks = self.candidate.exits();
        let stubs = exit_blocks.map(|exit| {
            exit.map(|block| {
                let stub = body.dfg.make_block();
                for &v in f.dfg.block_params(block) {
                    body.dfg.append_block_param(stub, f.dfg.value_type(v));
                }
                stub
            })
        });
        for block in f.layout.blocks().filter(|b| self.blocks.contains(b)) {
            body.layout.append_block(block);
            if f.layout.is_cold(block) {
                body.layout.set_cold(block);
            }
            for inst in f.layout.block_insts(block) {
                body.layout.append_inst(inst, block);
                let mut roles = self.input_roles.get(&inst).into_iter().flatten();
                body.dfg.map_inst_values(inst, |value| {
                    if let Some(Some(index)) = roles.next() {
                        debug_assert_eq!(
                            f.dfg.resolve_aliases(value),
                            f.dfg.resolve_aliases(self.inputs[*index])
                        );
                        return input_roles[*index];
                    }
                    if value.as_u32() >= f.dfg.num_values() as u32 {
                        return value;
                    }
                    let original = f.dfg.resolve_aliases(value);
                    map.get(&original).copied().unwrap_or(original)
                });
                match body.dfg.insts[inst] {
                    InstructionData::StackLoad {
                        opcode: Opcode::StackAddr,
                        stack_slot,
                        offset,
                    } => {
                        body.dfg
                            .replace(inst)
                            .iadd_imm(slots[&stack_slot], i64::from(i32::from(offset)));
                    }
                    InstructionData::StackLoad {
                        stack_slot, offset, ..
                    } => {
                        let ty = body.dfg.value_type(body.dfg.first_result(inst));
                        body.dfg.replace(inst).load(
                            ty,
                            MemFlags::new().with_notrap(),
                            slots[&stack_slot],
                            offset,
                        );
                    }
                    InstructionData::StackStore {
                        stack_slot,
                        offset,
                        arg,
                        ..
                    } => {
                        body.dfg.replace(inst).store(
                            MemFlags::new().with_notrap(),
                            arg,
                            slots[&stack_slot],
                            offset,
                        );
                    }
                    InstructionData::MultiAry {
                        opcode: Opcode::Return,
                        ..
                    } => {
                        let [status, origin] = *body.dfg.inst_args(inst) else {
                            unreachable!()
                        };
                        let mut pos = FuncCursor::new(&mut body).at_inst(inst);
                        let base = self.candidate.origin_base();
                        let mut returned_origin = None;
                        let tag = if self.return_error_origin {
                            // Zero and one are the two continuations. A proved
                            // relative u32 origin fits above them without wrap.
                            let relative = bounded_relative_origin(pos.func, origin, base)
                                .expect("proved origin must survive region lowering");
                            pos.ins().iconst(types::I64, relative + FIRST_ERROR_TAG)
                        } else {
                            let relative =
                                relative_error_origin(&mut pos, origin, base, compose_origins);
                            if self.register_outputs {
                                // No success value is published on failure. Its
                                // first result register can carry the complete
                                // relative origin, including dynamic origins
                                // returned by a nested checked continuation.
                                returned_origin = Some(relative);
                            } else {
                                let packet = packet.expect("relative origin result slot");
                                pos.ins().store(MemFlags::new(), relative, packet, 0);
                            }
                            pos.ins().iconst(types::I64, FIRST_ERROR_TAG)
                        };
                        let mut returns = vec![tag, status];
                        if self.register_outputs {
                            let empty = pos.ins().iconst(types::I64, 0);
                            returns.resize(signature.returns.len(), empty);
                            if let Some(origin) = returned_origin {
                                returns[2] = origin;
                            }
                        }
                        pos.func.dfg.replace(inst).return_(&returns);
                    }
                    InstructionData::Jump {
                        opcode,
                        mut destination,
                    } => {
                        retarget(
                            &mut destination,
                            &mut body.dfg.value_lists,
                            exit_blocks,
                            stubs,
                        );
                        body.dfg.insts[inst] = InstructionData::Jump {
                            opcode,
                            destination,
                        };
                    }
                    InstructionData::Brif {
                        opcode,
                        arg,
                        mut blocks,
                    } => {
                        for destination in &mut blocks {
                            retarget(destination, &mut body.dfg.value_lists, exit_blocks, stubs);
                        }
                        body.dfg.insts[inst] = InstructionData::Brif {
                            opcode,
                            arg,
                            blocks,
                        };
                    }
                    _ => {}
                }
            }
        }
        for (tag, stub) in stubs.into_iter().enumerate() {
            let Some(stub) = stub else { continue };
            body.layout.append_block(stub);
            let original = exit_blocks[tag].unwrap();
            let params = body.dfg.block_params(stub);
            let words = if tag == 1 && !self.aligned_outputs.is_empty() {
                self.aligned_outputs
                    .iter()
                    .map(|&value| {
                        self.finish
                            .iter()
                            .position(|&formal| formal == value)
                            .map_or(value, |index| params[index])
                    })
                    .collect::<Vec<_>>()
            } else {
                let mut words = params
                    .iter()
                    .copied()
                    .zip(f.dfg.block_params(original))
                    .filter_map(|(param, value)| {
                        (!self.passthrough.contains_key(value)).then_some(param)
                    })
                    .collect::<Vec<_>>();
                if tag == 1 {
                    words.extend(
                        self.outputs
                            .iter()
                            .filter(|v| !self.passthrough.contains_key(v)),
                    );
                }
                words
            };
            let mut pos = FuncCursor::new(&mut body);
            pos.goto_bottom(stub);
            if let Some(packet) = packet {
                for (index, &value) in words.iter().enumerate() {
                    pos.ins()
                        .store(MemFlags::new(), value, packet, (index * 8) as i32);
                }
            }
            let tag = pos.ins().iconst(types::I64, tag as i64);
            let zero = pos.ins().iconst(types::I64, 0);
            let mut returns = vec![tag, zero];
            if self.register_outputs {
                returns.extend(words);
            }
            pos.ins().return_(&returns);
        }
        if self.packed_inputs {
            eliminate_dead_values(&mut body);
            // DCE removes captures used only to transport an unchanged value.
            // The caller initializes only the surviving, densely packed lanes.
            let mut loads = Vec::new();
            for (index, inst) in capture_loads.into_iter().enumerate() {
                if body.layout.inst_block(inst).is_some() {
                    self.live_captures.push(index);
                    loads.push(inst);
                }
            }
            // Normalize and trim the captures before selecting the private
            // calling convention. Count the output pointer if it is needed.
            self.register_inputs = register_inputs
                && signature.call_conv == cranelift_codegen::isa::CallConv::AppleAarch64
                && loads.len() + usize::from(packet.is_some()) <= APPLE_INTEGER_REGISTERS
                && loads
                    .iter()
                    .all(|&inst| body.dfg.value_type(body.dfg.first_result(inst)) == types::I64);
            if self.register_inputs {
                // The input loads above are the only uses of the input packet
                // address. The result pointer keeps its role as the last arg.
                body.dfg.detach_block_params(entry);
                body.signature.params.clear();
                for inst in loads {
                    let original = body.dfg.first_result(inst);
                    let value = body.dfg.append_block_param(entry, types::I64);
                    body.dfg.detach_inst_results(inst);
                    body.layout.remove_inst(inst);
                    body.dfg.change_to_alias(original, value);
                    body.signature.params.push(AbiParam::new(types::I64));
                }
                if let Some(packet) = packet {
                    body.dfg.attach_block_param(entry, packet);
                    body.signature.params.push(AbiParam::new(types::I64));
                }
            } else {
                for (index, inst) in loads.into_iter().enumerate() {
                    let InstructionData::Load { ref mut offset, .. } = body.dfg.insts[inst] else {
                        unreachable!()
                    };
                    *offset = ((index * 8) as i32).into();
                }
            }
        }
        (body, map)
    }

    fn restore_word(
        &self,
        pos: &mut FuncCursor<'_>,
        slot: Option<StackSlot>,
        register_words: &[Value],
        original: Value,
        next: &mut usize,
    ) -> Value {
        if let Some(&source) = self.passthrough.get(&original) {
            return source;
        }
        let index = if self.aligned_outputs.is_empty() {
            let index = *next;
            *next += 1;
            index
        } else {
            self.aligned_outputs
                .iter()
                .position(|&value| value == original)
                .expect("original result has a shared output word")
        };
        if self.register_outputs {
            register_words[index]
        } else {
            let ty = pos.func.dfg.value_type(original);
            pos.ins()
                .stack_load(ty, slot.expect("region result slot"), (index * 8) as i32)
        }
    }

    fn replace<M: Module>(
        &self,
        module: &mut M,
        root: &mut Function,
        function: FuncId,
        packets: CallSlots,
        observer: Option<FuncId>,
        cold: bool,
    ) -> (Inst, Vec<Value>) {
        let candidate = self.candidate;
        let mut args = self.inputs.clone();
        for arg in &mut args {
            if self.outputs.contains(arg) && self.passthrough.get(arg) != Some(&*arg) {
                // The incoming value may be different from the one leaving the
                // controller after a backedge. Keep an independent entry parameter.
                let ty = root.dfg.value_type(*arg);
                *arg = root.dfg.replace_block_param(*arg, ty);
            }
        }
        for &block in self.blocks.difference(&self.retained_returns) {
            while let Some(inst) = root.layout.first_inst(block) {
                if !self.outputs.is_empty() {
                    root.dfg.detach_inst_results(inst);
                }
                root.layout.remove_inst(inst);
            }
            if block != candidate.start {
                if !self.outputs.is_empty() {
                    root.dfg.detach_block_params(block);
                }
                root.layout.remove_block(block);
            }
        }
        let failure = root.dfg.make_block();
        let cont = root.dfg.make_block();
        let arms = candidate
            .resume
            .map(|exit| (root.dfg.make_block(), root.dfg.make_block(), exit));
        let finish = arms.map_or(cont, |(_, finish, _)| finish);
        let continuations = [
            arms.map(|(resume, _, exit)| (resume, exit)),
            Some((finish, candidate.exit)),
        ];
        let mut previous = candidate.start;
        for block in [
            Some(cont),
            arms.map(|(resume, _, _)| resume),
            arms.map(|(_, finish, _)| finish),
            Some(failure),
        ]
        .into_iter()
        .flatten()
        {
            root.layout.insert_block_after(block, previous);
            previous = block;
        }
        root.layout.set_cold(failure);
        if cold {
            for block in [candidate.start, cont] {
                root.layout.set_cold(block);
            }
            if let Some((resume, finish, _)) = arms {
                root.layout.set_cold(resume);
                root.layout.set_cold(finish);
            }
        }
        let reference = module.declare_func_in_func(function, root);
        let observer = observer.map(|id| module.declare_func_in_func(id, root));
        let mut pos = FuncCursor::new(root);
        pos.goto_bottom(candidate.start);
        if let Some(observer) = observer {
            let header = pos.ins().iconst(types::I64, candidate.header as i64);
            pos.ins().call(observer, &[header]);
        }
        for &slot in &self.slots {
            args.push(pos.ins().stack_addr(types::I64, slot, 0));
        }
        args.extend(
            self.literals
                .iter()
                .map(|literal| pos.ins().iconst(literal.ty, literal.bits)),
        );
        if self.register_inputs {
            args = self
                .live_captures
                .iter()
                .map(|&source| args[source])
                .collect();
        } else if self.packed_inputs {
            let capture = packets.captures.expect("packed region input slot");
            for (index, &source) in self.live_captures.iter().enumerate() {
                pos.ins()
                    .stack_store(args[source], capture, (index * 8) as i32);
            }
            args.clear();
            args.push(pos.ins().stack_addr(types::I64, capture, 0));
        }
        if !self.register_outputs {
            let result = packets.result.expect("region result slot");
            args.push(pos.ins().stack_addr(types::I64, result, 0));
        }
        let call = pos.ins().call(reference, &args);
        let results = pos.func.dfg.inst_results(call).to_vec();
        let [tag, status, register_words @ ..] = results.as_slice() else {
            unreachable!()
        };
        let (tag, status) = (*tag, *status);
        let condition = if self.return_error_origin {
            IntCC::UnsignedGreaterThanOrEqual
        } else {
            IntCC::Equal
        };
        let failed = pos.ins().icmp_imm(condition, tag, FIRST_ERROR_TAG);
        pos.ins().brif(failed, failure, &[], cont, &[]);
        pos.goto_bottom(failure);
        let origin = if self.return_error_origin {
            pos.ins()
                .iadd_imm(tag, candidate.origin_base() - FIRST_ERROR_TAG)
        } else if self.register_outputs {
            pos.ins()
                .iadd_imm(register_words[0], candidate.origin_base())
        } else {
            let result = packets.result.expect("relative origin result slot");
            let relative = pos.ins().stack_load(types::I64, result, 0);
            pos.ins().iadd_imm(relative, candidate.origin_base())
        };
        pos.ins().return_(&[status, origin]);
        if let Some((resume, finish, _)) = arms {
            pos.goto_bottom(cont);
            let repeat = pos.ins().icmp_imm(IntCC::Equal, tag, 0);
            pos.ins().brif(repeat, resume, &[], finish, &[]);
        }
        for (block, exit) in continuations.into_iter().flatten() {
            let params = if exit == candidate.exit {
                self.finish.clone()
            } else {
                pos.func.dfg.block_params(exit).to_vec()
            };
            pos.goto_bottom(block);
            let mut next = 0;
            let args = params
                .into_iter()
                .map(|value| {
                    self.restore_word(&mut pos, packets.result, register_words, value, &mut next)
                        .into()
                })
                .collect::<Vec<_>>();
            if exit == candidate.exit {
                for &value in &self.outputs {
                    let restored = self.restore_word(
                        &mut pos,
                        packets.result,
                        register_words,
                        value,
                        &mut next,
                    );
                    if restored != value {
                        pos.func.dfg.change_to_alias(value, restored);
                    }
                }
            }
            pos.ins().jump(exit, &args);
        }
        (call, args)
    }
}

fn retarget(
    edge: &mut cranelift_codegen::ir::BlockCall,
    pool: &mut cranelift_codegen::ir::ValueListPool,
    exits: [Option<Block>; 2],
    stubs: [Option<Block>; 2],
) {
    if let Some(index) = exits
        .iter()
        .position(|&block| block == Some(edge.block(pool)))
    {
        edge.set_block(stubs[index].unwrap(), pool);
    }
}

use super::checked_entry::{
    invalid, production_marks,
    production_reads::{CapturedRead, ReadControl},
    production_owner_access::{CapturedOwnerAccess, OwnerAccess},
    production_retirement::{CapturedRetirement, OwnerObservation, Retirement},
    production_scalar_stores::{CapturedStores, ScalarStores, StoreObservations},
    production_spans::{CapturedCopy, CapturedOwners, CapturedWritable, ObservedSpan, ObservedWritable, OwnerObservations, SpanOwners, WritableSpan},
    resources::{self, FunctionFacts, SelectedBindings},
};

pub(super) struct OutlineProjection<'a> {
    pub instruction: &'a dyn Fn(Inst) -> Option<Inst>,
    pub block: &'a dyn Fn(Block) -> Option<Block>,
    pub word: &'a dyn Fn(Value) -> Option<Value>,
}

#[derive(Default)]
pub(super) struct ContinuationWrites {
    pub copies: Vec<CapturedCopy>,
    pub writables: Vec<CapturedWritable>,
    pub owners: Vec<CapturedOwners>,
    pub owner_accesses: Vec<CapturedOwnerAccess>,
    pub stores: Vec<CapturedStores>,
}

impl ContinuationWrites {
    fn observe(
        &self,
        context: &mut Context,
        map: &OutlineProjection<'_>,
        bindings: &mut OutlinedBindings,
    ) -> Result<(), NativeCompileError> {
        for copy in &self.copies {
            if (map.instruction)(copy.instruction()).is_some() {
                bindings.spans.push(copy.transfer(context, map)
                    .ok_or_else(|| invalid("outlined copy changed its exact append operands"))?);
            }
        }
        for row in &self.writables {
            if (map.instruction)(row.instruction()).is_some() {
                bindings.writables.push(row.transfer(context, map)
                    .ok_or_else(|| invalid("outlined writable changed its current row or heap"))?);
            }
        }
        for owners in &self.owners {
            if owners.instructions().any(|at| (map.instruction)(at).is_some()) {
                bindings.scalar_owners.push(owners.transfer(context, map)
                    .ok_or_else(|| invalid("outlined append split its current owner transfer"))?);
            }
        }
        for owner in &self.owner_accesses {
            if owner.instructions().any(|at| (map.instruction)(at).is_some()) {
                bindings.owner_accesses.push(owner.transfer(context, map)
                    .ok_or_else(|| invalid("outlined phase changed its exact owner access"))?);
            }
        }
        for stores in &self.stores {
            if stores.instructions().any(|at| (map.instruction)(at).is_some()) {
                bindings.scalar_stores.push(stores.transfer(context, map)
                    .ok_or_else(|| invalid("outlined scalar append split its exact byte stores"))?);
            }
        }
        Ok(())
    }

    fn instructions(&self) -> impl Iterator<Item = Inst> + '_ {
        self.copies.iter().map(CapturedCopy::instruction)
            .chain(self.writables.iter().map(CapturedWritable::instruction))
            .chain(self.owners.iter().flat_map(CapturedOwners::instructions))
            .chain(self.owner_accesses.iter().flat_map(CapturedOwnerAccess::instructions))
            .chain(self.stores.iter().flat_map(CapturedStores::instructions))
    }
}

#[derive(Default)]
struct OutlinedBindings {
    reads: Vec<super::checked_entry::production_reads::ObservedRead>,
    retirements: Vec<Retirement<OwnerObservation>>,
    spans: Vec<ObservedSpan>,
    writables: Vec<WritableSpan<ObservedWritable>>,
    scalar_owners: Vec<SpanOwners<OwnerObservations>>,
    owner_accesses: Vec<OwnerAccess<usize>>,
    scalar_stores: Vec<ScalarStores<StoreObservations>>,
}

impl OutlinedBindings {
    fn selected(&self) -> SelectedBindings<'_> {
        SelectedBindings {
            reads: &self.reads,
            retirements: &self.retirements,
            spans: &self.spans,
            writables: &self.writables,
            scalar_owners: &self.scalar_owners,
            owner_accesses: &self.owner_accesses,
            scalar_stores: &self.scalar_stores,
            ..SelectedBindings::default()
        }
    }
}

pub(super) struct ContinuationEffects<'a> {
    pub writes: &'a ContinuationWrites,
    pub reads: &'a [CapturedRead],
    pub retirements: &'a [CapturedRetirement],
    pub calls: &'a mut Vec<ContinuationCall>,
    pub moved: &'a mut BTreeSet<Inst>,
}

pub(super) struct ContinuationCall {
    pub at: Inst,
    pub callee: FuncId,
    pub arguments: Vec<Value>,
    pub facts: Result<FunctionFacts, NativeCompileError>,
}

struct SelectedContinuation {
    moved: Vec<Inst>,
    facts: Result<FunctionFacts, NativeCompileError>,
}

struct Prepared {
    function: FuncId,
    signature: Signature,
    bytes: Box<[u8]>,
    alignment: u32,
    relocs: Vec<ModuleReloc>,
    stack: u64,
    traversals: Vec<Traversal>,
    contexts: Vec<Option<SelectedContinuation>>,
    short_append: Option<ShortAppend>,
}

pub(super) fn share<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    root: &mut Function,
    families: BTreeMap<FuncId, Vec<Candidate>>,
    all_families: bool,
) -> Result<Option<serde_json::Value>, NativeCompileError> {
    let mut families = families
        .into_values()
        .filter(|group| group.len() > 1)
        .collect::<Vec<_>>();
    families.sort_by_key(|group| {
        std::cmp::Reverse((group.iter().map(|t| t.span).sum::<usize>(), group[0].header))
    });
    if !all_families {
        families.truncate(1);
    }
    let pack_large_refusals = compiler_inputs
        .var_os("MECH_COMPACT_PACK_LARGE_REFUSALS")
        .is_some();
    let literal_mode = compiler_inputs.var_os("MECH_COMPACT_BIND_REFUSAL_LITERALS");
    share_families(
        compiler_inputs,
        module,
        root,
        families,
        RegionKind::Refusal,
        pack_large_refusals,
        CaptureBindings {
            shared_literal_columns: literal_mode.is_some(),
            retry_refusal_bounds: literal_mode.is_some_and(|mode| mode == "retry"),
            ..CaptureBindings::default()
        },
    )
}

#[derive(Clone, Copy, Default)]
pub(super) struct CaptureBindings {
    pub(super) literals: bool,
    pub(super) shared_literal_columns: bool,
    pub(super) retry_refusal_bounds: bool,
    pub(super) input_roles: bool,
    pub(super) return_error_origin: bool,
    pub(super) align_outputs: bool,
    pub(super) pad_outputs: bool,
    pub(super) register_inputs: bool,
    pub(super) register_outputs: bool,
}

impl CaptureBindings {
    pub(super) fn capture(compiler_inputs: &CompilationInputs) -> Self {
        Self {
            literals: compiler_inputs
                .var_os("MECH_COMPACT_BIND_REGION_LITERALS")
                .is_some(),
            shared_literal_columns: false,
            retry_refusal_bounds: false,
            input_roles: compiler_inputs
                .var_os("MECH_COMPACT_BIND_REGION_INPUT_ROLES")
                .is_some(),
            return_error_origin: compiler_inputs
                .var_os("MECH_COMPACT_RETURN_REGION_ERROR_ORIGIN")
                .is_some(),
            align_outputs: compiler_inputs
                .var_os("MECH_COMPACT_ALIGN_REGION_OUTPUTS")
                .is_some(),
            pad_outputs: compiler_inputs
                .var_os("MECH_COMPACT_PAD_REGION_OUTPUTS")
                .is_some(),
            register_inputs: compiler_inputs
                .var_os("MECH_COMPACT_REGION_REGISTER_INPUTS")
                .is_some(),
            register_outputs: compiler_inputs
                .var_os("MECH_COMPACT_REGION_REGISTER_OUTPUTS")
                .is_some(),
        }
    }
}

pub(super) fn share_controllers<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    root: &mut Function,
    families: Vec<Vec<Candidate>>,
    bindings: CaptureBindings,
    effects: Option<ContinuationEffects<'_>>,
) -> Result<Option<serde_json::Value>, NativeCompileError> {
    if families.iter().map(Vec::len).sum::<usize>() < 2 {
        return Ok(None);
    }
    let direct_inputs =
        direct_input_limit(compiler_inputs, "MECH_COMPACT_DIRECT_CONTROLLER_WORDS")?;
    share_families_with_effects(
        compiler_inputs,
        module,
        root,
        families,
        RegionKind::Controller { direct_inputs },
        false,
        bindings,
        effects,
    )
}

pub(super) fn share_phase_regions<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    root: &mut Function,
    families: Vec<Vec<Candidate>>,
    bindings: CaptureBindings,
) -> Result<Option<serde_json::Value>, NativeCompileError> {
    // The resume path can be a shared failure continuation inside the phase.
    // Its original block arguments and preceding stores travel through the
    // same checked boundary as any other partial continuation.
    share_families(
        compiler_inputs,
        module,
        root,
        families,
        RegionKind::Phase,
        true,
        bindings,
    )
}

pub(super) fn share_continuations<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    root: &mut Function,
    families: Vec<Vec<Candidate>>,
    effects: Option<ContinuationEffects<'_>>,
) -> Result<Option<serde_json::Value>, NativeCompileError> {
    let direct_inputs =
        direct_input_limit(compiler_inputs, "MECH_COMPACT_DIRECT_CONTINUATION_WORDS")?;
    share_families_with_effects(
        compiler_inputs,
        module,
        root,
        families,
        RegionKind::Continuation { direct_inputs },
        false,
        CaptureBindings::capture(compiler_inputs),
        effects,
    )
}

fn direct_input_limit(
    compiler_inputs: &CompilationInputs,
    variable: &str,
) -> Result<usize, NativeCompileError> {
    let limit = compiler_inputs
        .var(variable)
        .ok()
        .map(|n| n.parse::<usize>().map_err(backend))
        .transpose()?
        .unwrap_or(0);
    if limit > MAX_DIRECT_INPUT_WORDS {
        return Err(backend(format!("{variable} exceeds the ABI input limit")));
    }
    Ok(limit)
}

fn prepare_bodies<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    root: &Function,
    traversals: impl IntoIterator<Item = Traversal>,
    dominance: Option<&DominatorTree>,
    region_kind: RegionKind,
    register_inputs: bool,
    register_outputs: bool,
    effects: Option<&ContinuationEffects<'_>>,
) -> Result<Vec<Prepared>, NativeCompileError> {
    let refusal_regions = region_kind == RegionKind::Refusal;
    let compose_origins = region_kind.is_continuation();
    let short_appends = compose_origins
        && module.isa().name() == "aarch64"
        && compiler_inputs
            .var_os("MECH_COMPACT_SHORT_BYTE_APPENDS")
            .is_some();
    let compact_layout_bodies = compiler_inputs
        .var_os("MECH_COMPACT_PREPARE_LAYOUT_REGION_IR")
        .is_some();
    let compact_refusal_bodies = refusal_regions
        && compiler_inputs
            .var_os("MECH_COMPACT_PREPARE_REFUSAL_IR")
            .is_some();
    let layout_regions_last = compiler_inputs
        .var_os("MECH_COMPACT_LAYOUT_REGIONS_LAST")
        .is_some();
    let share_retirements = compiler_inputs
        .var_os("MECH_COMPACT_SHARE_OWNER_RETIREMENT")
        .is_some_and(|scope| scope == "helpers" || scope == "all");
    let pair_words = super::word_pairs::available(module.isa())
        && compiler_inputs
            .var_os("MECH_COMPACT_PAIR_WORDS")
            .is_some_and(|scope| scope == "helpers" || scope == "all");
    let order = OnceCell::new();
    let mut groups: Vec<Prepared> = Vec::new();
    let register_inputs = register_inputs || effects.is_some();
    let register_outputs = register_outputs || effects.is_some();
    for mut traversal in traversals {
        traversal.live_captures.clear();
        traversal.register_outputs =
            register_outputs && traversal.can_return_register_outputs(root);
        let candidate = traversal.candidate;
        let kind = if region_kind == RegionKind::Phase {
            "phase"
        } else if region_kind.is_continuation() {
            "layout_continuation"
        } else if refusal_regions {
            "traversal"
        } else if layout_regions_last && candidate.origin_base.is_some() {
            "layout"
        } else {
            "controller"
        };
        let signature = traversal.signature(root);
        let (body, captures, region_map) = if (compact_refusal_bodies
            || compact_layout_bodies && candidate.origin_base.is_some())
            && let Some(dominance) = dominance
            && let Some((seed, mut local, region_map)) = region_body::prepare(
                root,
                &traversal,
                dominance,
                order.get_or_init(|| region_body::BlockOrder::new(root, dominance)),
            ) {
            let (body, captures) = local.body(&seed, &signature, compose_origins, register_inputs);
            traversal.live_captures = local.live_captures;
            traversal.register_inputs = local.register_inputs;
            eprintln!(
                "compact checked {kind} {} prepared local IR",
                candidate.header
            );
            (body, captures, Some(region_map))
        } else {
            let (body, captures) = traversal.body(root, &signature, compose_origins, register_inputs);
            (body, captures, None)
        };
        let signature = body.signature.clone();
        let mut context = Context::for_function(body);
        let remap_instruction = |inst| match &region_map {
            Some(map) => map.instructions.get(&inst).copied(),
            None => root.layout.inst_block(inst).filter(|block| traversal.blocks.contains(block)).map(|_| inst),
        };
        let remap_word = |word| {
            let word = match &region_map {
                Some(map) => *map.words.get(&word)?,
                None => word,
            };
            Some(captures.get(&word).copied().unwrap_or(word))
        };
        let remap_block = |block| {
            if !traversal.blocks.contains(&block) {
                return None;
            }
            match &region_map {
                Some(map) => map.blocks.get(&block).copied(),
                None => Some(block),
            }
        };
        let projection = OutlineProjection { instruction: &remap_instruction, block: &remap_block, word: &remap_word };
        let reads = effects.into_iter().flat_map(|effects| effects.reads)
            .filter(|read| remap_instruction(read.original_load()).is_some())
            .collect::<Vec<_>>();
        let retirements = effects.into_iter().flat_map(|effects| effects.retirements)
            .filter(|retirement| remap_instruction(retirement.original_call()).is_some())
            .collect::<Vec<_>>();
        let moved = reads.iter().map(|read| read.original_load())
            .chain(retirements.iter().map(|retirement| retirement.original_call()))
            .chain(effects.into_iter().flat_map(|effects| effects.writes.instructions())
                .filter(|&at| remap_instruction(at).is_some()))
            .collect::<Vec<_>>();
        let observed = (|| {
            let mut bindings = OutlinedBindings::default();
            if effects.is_none() {
                return Ok(bindings);
            }
            if !traversal.register_outputs || traversal.packed_inputs && !traversal.register_inputs || !traversal.slots.is_empty() {
                return Err(invalid("outlined effects require their verified direct register captures"));
            }
            if let Some(effects) = effects {
                effects.writes.observe(&mut context, &projection, &mut bindings)?;
            }
            let control = ReadControl::new(&context.func);
            bindings.reads = reads.iter()
                .map(|read| read.transfer(&mut context, &control, remap_instruction, remap_word))
                .collect::<Result<_, _>>()?;
            bindings.retirements = retirements.iter()
                .map(|retirement| retirement.transfer(&mut context, remap_instruction, remap_word))
                .collect::<Result<_, _>>()?;
            Ok(bindings)
        })();
        let mut observed = match observed {
            Ok(bindings) => bindings,
            Err(reason) => {
                eprintln!("compact checked {kind} {} retained its original path: {reason}", candidate.header);
                continue;
            }
        };
        if region_kind == RegionKind::Phase {
            // Local IR preparation deliberately starts with a fresh Function.
            // Keep the enclosing checked function's backend policies when a
            // phase bounds its compilation, independently of its value IDs.
            context.func.share_cold_epilogues = root.share_cold_epilogues;
            context.func.forward_spill_reloads = root.forward_spill_reloads;
            context.func.aarch64_prefer_preserved_regs = root.aarch64_prefer_preserved_regs;
            context.func.aarch64_share_cold_tails = root.aarch64_share_cold_tails;
            context.func.aarch64_share_frame_copies = root.aarch64_share_frame_copies;
            context.func.aarch64_branch_on_zero = root.aarch64_branch_on_zero;
        }
        if share_retirements {
            let shared = super::owner_retirement::share(module, &mut context.func)?;
            if !shared.is_empty() {
                for retirement in &mut observed.retirements {
                    retirement.bind_shared(&shared)?;
                }
                eprintln!(
                    "compact checked {kind} {} retirement sites shared: {}",
                    candidate.header, shared.len()
                );
            }
        }
        if pair_words {
            let result = (!traversal.register_outputs).then(|| {
                let entry = context.func.layout.entry_block().expect("region entry");
                let packet = *context
                    .func
                    .dfg
                    .block_params(entry)
                    .last()
                    .expect("result pointer");
                (packet, traversal.output_words())
            });
            super::word_pairs::fold(&mut context.func, result, false);
        }
        if traversal.packed_inputs {
            eprintln!(
                "compact checked {kind} {} packet: {} captures, {} results",
                candidate.header,
                traversal.live_captures.len(),
                traversal.output_words()
            );
        }
        if region_kind == RegionKind::Phase {
            if compiler_inputs
                .var_os("MECH_COMPACT_SHARE_STATIC_ERROR_STATUS")
                .is_some()
            {
                context.flowgraph();
                let shared = super::cold_status::share(&mut context.func, &context.cfg);
                if shared != 0 {
                    context.flowgraph();
                }
                eprintln!(
                    "compact checked phase {} shared error returns: {shared}",
                    candidate.header
                );
            }
            if super::word_pairs::available(module.isa())
                && compiler_inputs
                    .var_os("MECH_COMPACT_SELECT_DEFAULTED_LOADS")
                    .is_some()
            {
                let folded =
                    crate::native_artifact::program::codegen::cfg_cleanup::defaulted_loads::fold(
                        module,
                        &mut context,
                    )?;
                eprintln!(
                    "compact checked phase {} defaulted loads folded: {folded}",
                    candidate.header
                );
            }
        }
        let release_stubs = if region_kind == RegionKind::Phase
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_RELEASE_SETUP")
                .is_some()
        {
            super::release_stubs::ReleaseStubs::prepare_captured(
                compiler_inputs,
                module,
                &mut context.func,
                candidate.header,
            )?
        } else {
            None
        };
        context.verify(module.isa()).map_err(backend)?;
        let function = module
            .declare_function(
                &format!("mech_compact_checked_{kind}_{}", candidate.header),
                Linkage::Local,
                &signature,
            )
            .map_err(backend)?;
        if region_kind == RegionKind::Phase {
            // Keep the Object's existing private-helper selection within the
            // new compilation unit. Unused alternatives remain unreferenced.
            module
                .define_function(function, &mut context)
                .map_err(backend)?;
        } else {
            context
                .compile(module.isa(), &mut ControlPlane::default())
                .map_err(ModuleError::from)
                .map_err(backend)?;
        }
        let compiled = context.compiled_code().unwrap();
        if let Some(stubs) = release_stubs {
            let frame = compiled
                .buffer
                .frame_layout()
                .ok_or_else(|| backend("checked phase release setup needs a frame"))?;
            stubs.define(module, frame)?;
        }
        let relocs = compiled
            .buffer
            .relocs()
            .iter()
            .map(|reloc| ModuleReloc::from_mach_reloc(reloc, &context.func, function))
            .collect::<Vec<_>>();
        let selected = effects.is_some().then(|| SelectedContinuation {
            facts: resources::summarize_with_bindings(
                &context, function, &relocs, observed.selected(), Some(module.declarations()),
            ),
            moved,
        });
        if let Some(selected) = &selected {
            match &selected.facts {
                Ok(facts) if facts.has_complete_inline_effects() => (),
                Ok(_) => {
                    eprintln!("compact checked {kind} {} retained its original path after an unmatched selected effect", candidate.header);
                    continue;
                }
                Err(reason) => {
                    eprintln!("compact checked {kind} {} retained its original path: {reason}", candidate.header);
                    continue;
                }
            }
        }
        let short_append = (short_appends && effects.is_none())
            .then(|| ShortAppend::recognize(compiler_inputs, &context.func))
            .flatten();
        let bytes = compiled.buffer.data();
        let alignment = compiled.buffer.alignment;
        let stack = compiled_stack_bytes(&compiled.buffer)?;
        eprintln!(
            "compact checked {kind} {} {} bytes, {} arguments, {} frame bytes",
            candidate.header,
            bytes.len(),
            signature.params.len(),
            stack
        );
        let dump = if refusal_regions {
            "MECH_COMPACT_DUMP_REFUSAL_MATCHES"
        } else {
            "MECH_COMPACT_DUMP_CONTROLLER_MATCHES"
        };
        if let Some(folder) = compiler_inputs.var_os(dump) {
            let folder = std::path::PathBuf::from(folder);
            std::fs::create_dir_all(&folder).map_err(backend)?;
            let stem = candidate.header.to_string();
            std::fs::write(
                folder.join(format!("{stem}.clif")),
                context.func.to_string(),
            )
            .map_err(backend)?;
            std::fs::write(folder.join(format!("{stem}.bin")), bytes).map_err(backend)?;
            let relocations = relocs
                .iter()
                .map(|r| format!("{} {:?} {:?} {}", r.offset, r.kind, r.name, r.addend,))
                .collect::<Vec<_>>()
                .join("\n");
            std::fs::write(folder.join(format!("{stem}.relocs")), relocations).map_err(backend)?;
        }
        if let Some(winner) = groups.iter_mut().find(|other| {
            other.signature == signature
                && other.traversals[0].return_error_origin == traversal.return_error_origin
                && other.alignment == alignment
                && other.bytes.as_ref() == bytes
                && matching_relocations(other.function, &other.relocs, function, &relocs)
        }) {
            if winner.short_append != short_append {
                winner.short_append = None;
            }
            winner.traversals.push(traversal);
            winner.contexts.push(selected);
        } else {
            groups.push(Prepared {
                function,
                signature,
                bytes: bytes.into(),
                alignment,
                relocs,
                stack,
                traversals: vec![traversal],
                contexts: vec![selected],
                short_append,
            });
        }
    }
    Ok(groups)
}

fn share_families<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    root: &mut Function,
    families: Vec<Vec<Candidate>>,
    region_kind: RegionKind,
    pack_large_refusals: bool,
    bindings: CaptureBindings,
) -> Result<Option<serde_json::Value>, NativeCompileError> {
    share_families_with_effects(compiler_inputs, module, root, families, region_kind, pack_large_refusals, bindings, None)
}

fn share_families_with_effects<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    root: &mut Function,
    families: Vec<Vec<Candidate>>,
    region_kind: RegionKind,
    pack_large_refusals: bool,
    bindings: CaptureBindings,
    mut effects: Option<ContinuationEffects<'_>>,
) -> Result<Option<serde_json::Value>, NativeCompileError> {
    let refusal_regions = region_kind == RegionKind::Refusal;
    if families.is_empty() {
        return Ok(None);
    }
    let excluded = refusal_regions
        .then(|| {
            compiler_inputs
                .var("MECH_COMPACT_TRAVERSAL_SKIP_HEADERS")
                .ok()
        })
        .flatten()
        .map(|list| {
            list.split(',')
                .map(|part| part.parse::<usize>().map_err(backend))
                .collect::<Result<BTreeSet<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    let order_layout_captures = compiler_inputs
        .var_os("MECH_COMPACT_ORDER_REGION_CAPTURES")
        .is_some();
    let mut proven = BTreeSet::new();
    let cfg = ControlFlowGraph::with_function(root);
    let users = use_blocks(root);
    let dominance =
        (!refusal_regions || pack_large_refusals).then(|| DominatorTree::with_function(root, &cfg));
    let mut traversals = Vec::new();
    let mut family_ids = BTreeMap::new();
    for (family_index, family) in families.into_iter().enumerate() {
        let first = traversals.len();
        for candidate in family {
            if excluded.contains(&candidate.header) {
                continue;
            }
            let mut traversal = match plan(
                compiler_inputs,
                root,
                &cfg,
                &users,
                dominance.as_ref(),
                candidate,
                pack_large_refusals,
                order_layout_captures && candidate.origin_base.is_some(),
                region_kind,
            ) {
                Ok(traversal) => traversal,
                Err(reason) => {
                    eprintln!(
                        "compact checked region {} declined: {reason}",
                        candidate.header
                    );
                    continue;
                }
            };
            if !proven.is_disjoint(&traversal.blocks) {
                continue;
            }
            proven.extend(&traversal.blocks);
            traversal.return_error_origin = bindings.return_error_origin
                && traversal.packed_inputs
                && traversal.has_bounded_error_origins(root);
            if bindings.align_outputs || bindings.pad_outputs {
                family_ids.insert(candidate.header, family_index);
            }
            traversals.push(traversal);
        }
        let family = &mut traversals[first..];
        if bindings.literals {
            let compact_columns = matches!(region_kind, RegionKind::Continuation { direct_inputs } if direct_inputs != 0);
            region_literals::bind(root, family, compact_columns);
        }
        if bindings.input_roles {
            region_inputs::bind(root, family);
        }
    }
    if bindings.shared_literal_columns {
        region_literals::bind(root, &mut traversals, true);
    }
    drop((users, proven));
    let mut groups = prepare_bodies(
        compiler_inputs,
        module,
        root,
        traversals,
        dominance.as_ref(),
        region_kind,
        bindings.register_inputs,
        bindings.register_outputs,
        effects.as_ref(),
    )?;
    if (bindings.align_outputs || bindings.pad_outputs)
        && let Some(dom) = dominance.as_ref()
    {
        // Preserve exact matches with their original packets. Only unmatched
        // members can justify wider output packets and another compilation.
        let mut unmatched = BTreeMap::<_, Vec<_>>::new();
        for strategy in [
            bindings
                .align_outputs
                .then_some(region_outputs::Strategy::Union),
            bindings
                .pad_outputs
                .then_some(region_outputs::Strategy::Pad),
        ]
        .into_iter()
        .flatten()
        {
            groups.retain_mut(|group| {
                if group.traversals.len() > 1 || region_kind == RegionKind::Phase {
                    return true;
                }
                let mut traversal = group.traversals.pop().unwrap();
                traversal.aligned_outputs.clear();
                let family = family_ids[&traversal.candidate.header];
                unmatched.entry(family).or_default().push(traversal);
                false
            });
            for family in unmatched.values_mut() {
                region_outputs::bind(root, &cfg, dom, family, strategy);
            }
            let aligned = unmatched
                .values_mut()
                .flat_map(|family| family.extract_if(.., |t| !t.aligned_outputs.is_empty()));
            groups.extend(prepare_bodies(
                compiler_inputs,
                module,
                root,
                aligned,
                Some(dom),
                region_kind,
                bindings.register_inputs,
                bindings.register_outputs,
                effects.as_ref(),
            )?);
        }
    }
    if refusal_regions && bindings.retry_refusal_bounds {
        refusal_bounds::retry(
            compiler_inputs,
            module,
            root,
            &mut groups,
            dominance.as_ref(),
        )?;
    }
    drop((cfg, dominance));
    let groups = groups
        .into_iter()
        // A phase bounds backend work even with a single call site. Other
        // region kinds remain duplicate-sharing transformations.
        .filter(|group| region_kind == RegionKind::Phase || group.traversals.len() > 1)
        .collect::<Vec<_>>();
    if groups.is_empty() {
        return Ok(None);
    }
    // These calls are synchronous and publish their result before a later
    // traversal can reuse the same caller-owned slot.
    let result = groups
        .iter()
        .flat_map(|group| &group.traversals)
        .filter(|t| !t.register_outputs)
        .flat_map(|t| {
            let finish = t.output_words();
            [finish, t.resume_output_words(root)]
        })
        .max()
        .map(|words| {
            root.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                (words.max(1) * 8) as u32,
                3,
            ))
        });
    let captures = groups
        .iter()
        .flat_map(|group| &group.traversals)
        .filter(|t| t.packed_inputs && !t.register_inputs)
        .map(|t| t.live_captures.len())
        .max()
        .map(|words| {
            root.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                (words.max(1) * 8) as u32,
                3,
            ))
        });
    let packets = CallSlots { result, captures };
    let observe_refusals = refusal_regions
        && compiler_inputs
            .var_os("MECH_COMPACT_OBSERVE_CHECKED_TRAVERSALS")
            .is_some();
    let observer_flag = if region_kind.is_continuation() {
        "MECH_COMPACT_OBSERVE_CONTINUATIONS"
    } else {
        "MECH_COMPACT_OBSERVE_LAYOUT_REGIONS"
    };
    let observe_layout = compiler_inputs.var_os(observer_flag).is_some()
        && groups.iter().any(|group| {
            group
                .traversals
                .iter()
                .any(|t| t.candidate.origin_base.is_some())
        });
    let observer = (observe_refusals || observe_layout)
        .then_some(())
        .map(|_| {
            let mut signature = module.make_signature();
            signature.params.push(AbiParam::new(types::I64));
            module
                .declare_function(
                    "mech_compact_checked_traversal_observe",
                    Linkage::Import,
                    &signature,
                )
                .map_err(backend)
        })
        .transpose()?;
    let cold = refusal_regions
        && compiler_inputs
            .var_os("MECH_COMPACT_CHECKED_TRAVERSALS_COLD_LAYOUT")
            .is_some();
    if region_kind != RegionKind::Phase {
        // Lay out the checked bodies before adding specialized entries.
        for selected in &groups {
            module
                .define_function_bytes(
                    selected.function,
                    selected.alignment.into(),
                    &selected.bytes,
                    &selected.relocs,
                )
                .map_err(backend)?;
            module.published_frame(selected.function, Ok(selected.stack));
        }
    }
    let mut report = Vec::new();
    let inline_short_appends = compiler_inputs
        .var_os("MECH_COMPACT_INLINE_SHORT_BYTE_APPENDS")
        .is_some();
    let mut short_bodies = BTreeMap::new();
    for selected in groups {
        let mut code_bytes = selected.bytes.len();
        let mut stack_bytes = selected.stack;
        let mut short_append_report = None;
        let target = if let Some(append) = selected.short_append {
            let header = selected.traversals[0].candidate.header;
            let symbol = format!("mech_compact_checked_layout_continuation_{header}_short");
            let entry = module
                .declare_function(&symbol, Linkage::Local, &selected.signature)
                .map_err(backend)?;
            let context = append.define(compiler_inputs, module, entry, selected.function)?;
            let fast = context.compiled_code().expect("compiled short append");
            let fast_stack = compiled_stack_bytes(&fast.buffer)?;
            code_bytes = fast.code_info().total_size as usize;
            stack_bytes += fast_stack;
            short_append_report = Some(serde_json::json!({
                "symbol": symbol,
                "stack_bytes": fast_stack,
                "checked_code_bytes": selected.bytes.len(),
                "checked_stack_bytes": selected.stack,
            }));
            if append.maximum > 1 {
                short_append_report.as_mut().expect("short append report")["maximum_bytes"] =
                    serde_json::json!(append.maximum);
            }
            if inline_short_appends {
                short_bodies.insert(entry, context.func);
            }
            entry
        } else {
            selected.function
        };
        for (traversal, context) in selected.traversals.iter().zip(selected.contexts) {
            let (at, arguments) = traversal.replace(module, root, target, packets, observer, cold);
            if let (Some(effects), Some(context)) = (effects.as_mut(), context) {
                let marker = production_marks::continuation(traversal.candidate.header)
                    .ok_or_else(|| invalid("selected continuation source identity is too large"))?;
                root.set_srcloc(at, marker);
                let facts = if target == selected.function {
                    context.facts
                } else {
                    Err(invalid("outlined effect is hidden behind an unverified short continuation"))
                };
                for moved in context.moved {
                    if !effects.moved.insert(moved) {
                        return Err(invalid("selected continuation duplicated an original effect"));
                    }
                }
                effects.calls.push(ContinuationCall { at, callee: target, arguments, facts });
            }
        }
        let mut entry = serde_json::json!({
            "headers":selected.traversals.iter().map(|t| t.candidate.header).collect::<Vec<_>>(),
            "code_bytes":code_bytes,"stack_bytes":stack_bytes,
            "input_words":selected.signature.params.len(),
        });
        if let Some(short_append) = short_append_report {
            entry["short_byte_append"] = short_append;
        }
        if selected.traversals[0].return_error_origin {
            entry["returns_error_origin"] = serde_json::json!(true);
        }
        if selected
            .traversals
            .iter()
            .any(|t| !t.aligned_outputs.is_empty())
        {
            entry["aligned_outputs"] = serde_json::json!(true);
        }
        if selected
            .traversals
            .iter()
            .any(|t| !t.input_roles.is_empty())
        {
            entry["aligned_input_words"] = serde_json::json!(
                selected
                    .traversals
                    .iter()
                    .map(|t| t.inputs.len())
                    .collect::<Vec<_>>()
            );
        }
        if selected.traversals.iter().any(|t| !t.literals.is_empty()) {
            entry["literal_inputs"] = serde_json::json!(
                selected
                    .traversals
                    .iter()
                    .map(|t| t.literals.iter().map(|c| c.bits).collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            );
        }
        if selected.traversals.iter().any(|t| t.packed_inputs) {
            entry["packet_words"] = serde_json::json!(
                selected
                    .traversals
                    .iter()
                    .map(|t| [t.live_captures.len(), t.output_words()])
                    .collect::<Vec<_>>()
            );
            if refusal_regions
                || selected
                    .traversals
                    .iter()
                    .any(|t| t.candidate.resume.is_some())
            {
                entry["resume_packet_words"] = serde_json::json!(
                    selected
                        .traversals
                        .iter()
                        .map(|t| t.resume_output_words(root))
                        .collect::<Vec<_>>()
                );
            }
        }
        if selected.traversals.iter().any(|t| t.register_inputs) {
            entry["register_input_words"] =
                serde_json::json!(selected.traversals[0].live_captures.len());
        }
        if selected.traversals.iter().any(|t| t.register_outputs) {
            entry["register_output_words"] =
                serde_json::json!(selected.traversals[0].output_words());
        }
        report.push(entry);
    }
    if !short_bodies.is_empty() {
        let bodies = short_bodies.iter().map(|(&id, body)| (id, body)).collect();
        let mut context = Context::for_function(root.clone());
        // The short body retains the call to the original checked continuation.
        // Its inlined hot path returns through the same continuation arguments.
        if context
            .inline(super::inlining::OnceCalled { bodies: &bodies, production: None })
            .map_err(backend)?
        {
            context.verify(module.isa()).map_err(backend)?;
            *root = context.func;
        }
    }
    Ok((!report.is_empty()).then_some(serde_json::Value::Array(report)))
}

#[cfg(test)]
#[path = "checked_traversal_tests.rs"]
mod tests;
