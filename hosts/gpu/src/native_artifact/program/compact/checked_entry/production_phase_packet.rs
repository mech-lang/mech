//! Keep the numeric lowerer's private packet accesses tied to the selected ABI.
use super::{Error, Operand, invalid};
use cranelift_codegen::{Context, ir::{self, InstructionData, MemFlags, Opcode, types}};
use cranelift_module::FuncId;
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct PhasePacket {
    parameters: [usize; 2],
    accesses: BTreeMap<ir::Inst, Access>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lane {
    packet: usize,
    offset: u32,
    write: bool,
    flags: MemFlags,
}

struct Access {
    lane: Lane,
    value: Option<usize>,
}

impl Lane {
    fn selected(f: &ir::Function, at: ir::Inst, parameters: [usize; 2]) -> Option<Self> {
        let (base, offset, write, flags) = match f.dfg.insts[at] {
            InstructionData::Load { opcode: Opcode::Load, flags, arg, offset } => (arg, offset, false, flags),
            InstructionData::Store { opcode: Opcode::Store, flags, args: [_, arg], offset } => (arg, offset, true, flags),
            _ => return None,
        };
        if f.dfg.ctrl_typevar(at) != types::I64 {
            return None;
        }
        let (relative, terms) = super::super::production_reads::linear_address(Operand::selected(f, base)?);
        let packet = 1 + parameters.into_iter()
            .position(|parameter| terms == BTreeMap::from([(Operand::Parameter(parameter), 1)]))?;
        let offset = relative.checked_add(i64::from(i32::from(offset)))?;
        let offset = u32::try_from(offset).ok()?;
        if offset % 8 != 0 || write && packet != 2 {
            return None;
        }
        // Only the status origin is read from the private result packet.
        if !write && packet == 2 && offset != 0 {
            return None;
        }
        Some(Self { packet, offset, write, flags })
    }
}

impl PhasePacket {
    pub fn reads_input(f: &ir::Function, at: ir::Inst) -> bool {
        Lane::selected(f, at, [1, 2]).is_some_and(|lane| lane.packet == 1 && !lane.write)
    }

    pub fn capture(context: &mut Context) -> Option<Self> {
        Self::capture_parameters(context, [1, 2])
    }

    pub(crate) fn capture_parameters(context: &mut Context, parameters: [usize; 2]) -> Option<Self> {
        let f = &context.func;
        let accesses = f.layout.blocks().flat_map(|block| f.layout.block_insts(block))
            .filter_map(|at| {
                let lane = Lane::selected(f, at, parameters)?;
                let value = lane.write.then(|| f.dfg.inst_args(at)[0]);
                Some((at, lane, value))
            }).collect::<Vec<_>>();
        if accesses.is_empty() {
            return None;
        }
        if !accesses.iter().any(|(_, lane, _)| lane.write) {
            return None;
        }
        let accesses = accesses.into_iter().map(|(at, lane, value)| {
            context.observe_pruning(at);
            let value = value.map(|word| context.observe_operand(at, 0, word));
            (at, Access { lane, value })
        }).collect();
        Some(Self { parameters, accesses })
    }

    pub(super) fn bind(&self, context: &Context) -> Result<(BTreeSet<ir::Inst>, [u32; 2]), Error> {
        let f = &context.func;
        let mut selected = BTreeSet::new();
        let mut footprint = [0; 2];
        for (&at, access) in &self.accesses {
            if context.was_pruned_unreachable(at) {
                continue;
            }
            if f.layout.inst_block(at).is_none() && !access.lane.write {
                // Selection may eliminate an unused packet load. It has no
                // independent memory effect on the proven caller stack.
                continue;
            }
            if Lane::selected(f, at, self.parameters) != Some(access.lane) || f.layout.inst_block(at).is_none()
                || access.value.is_some_and(|value| {
                    let actual = f.dfg.inst_args(at)[0];
                    context.observed_value(value).is_none_or(|expected| {
                        !super::super::production_reads::same_selected_word(f, &context.cfg, expected, actual)
                    })
                })
            {
                if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                    let actual = Lane::selected(f, at, self.parameters);
                    let word = access.value.and_then(|value| context.observed_value(value));
                    eprintln!("compact-stage: phase packet {:?} at {at} expected value {word:?}, selected {actual:?} in {:?}: {}",
                        access.lane, f.layout.inst_block(at), f.dfg.display_inst(at));
                    let filename = format!("phase-packet-{}-{}.clif", access.lane.packet, access.lane.offset);
                    let _ = std::fs::write(std::path::PathBuf::from(dir).join(filename), f.to_string());
                }
                return Err(invalid("selected numeric packet changed its current lane"));
            }
            let end = access.lane.offset.checked_add(8)
                .ok_or_else(|| invalid("selected numeric packet extent overflows"))?;
            let bytes = &mut footprint[access.lane.packet - 1];
            *bytes = (*bytes).max(end);
            selected.insert(at);
        }
        Ok((selected, footprint))
    }
}


struct PhaseGate {
    branch: ir::Inst,
    observed: usize,
    pass: ir::Block,
}

impl PhaseGate {
    fn observe(context: &mut Context, branch: ir::Inst) -> Self {
        let InstructionData::Brif { arg, blocks: [pass, _], .. } = context.func.dfg.insts[branch]
            else { unreachable!("guarded phase issues a conditional branch") };
        let pass = pass.block(&context.func.dfg.value_lists);
        let observed = context.observe_operand(branch, 0, arg);
        Self { branch, observed, pass }
    }

    fn selected(&self, context: &Context) -> Option<(ir::Block, ir::Block)> {
        let f = &context.func;
        let from = f.layout.inst_block(self.branch)?;
        let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[self.branch] else { return None };
        let [pass, reject] = blocks.map(|edge| edge.block(&f.dfg.value_lists));
        let expected = context.observed_value(self.observed)?;
        (pass != reject && pass == self.pass && f.dfg.try_resolve_aliases(arg) == Some(expected))
            .then_some((from, pass))
    }
}

fn reachable_without(
    f: &ir::Function, destination: ir::Block, removed: &[(ir::Block, ir::Block)],
) -> bool {
    let mut remaining = f.layout.entry_block().into_iter().collect::<Vec<_>>();
    let mut seen = BTreeSet::new();
    while let Some(block) = remaining.pop() {
        if block == destination {
            return true;
        }
        if seen.insert(block) {
            remaining.extend(f.block_successors(block)
                .filter(|&next| !removed.contains(&(block, next))));
        }
    }
    false
}

/// A guarded histogram inherits the same private packet only on the
/// exact admitted span and on an empty or capacity-checked route.
pub(in crate::native_artifact::program::compact) struct HistogramCall {
    pub instruction: ir::Inst,
    pub scope: u32,
    header: u32,
    callee: FuncId,
    span: PhaseGate,
    counters: Option<([PhaseGate; 2], ir::Inst)>,
    sample: Option<(PhaseGate, Vec<ir::Inst>)>,
    variant: u8,
}

impl HistogramCall {
    pub fn observe(
        context: &mut Context,
        call: ir::Inst,
        callee: FuncId,
        header: u32,
        scope: u32,
        span: ir::Inst,
        counters: Option<([ir::Inst; 2], ir::Inst)>,
    ) -> Self {
        Self {
            instruction: call, scope, header, callee,
            span: PhaseGate::observe(context, span),
            counters: counters.map(|(branches, read)| {
                (branches.map(|branch| PhaseGate::observe(context, branch)), read)
            }),
            sample: None,
            variant: 0,
        }
    }

    pub fn with_variant(mut self, variant: u8) -> Self {
        self.variant = variant;
        self
    }

    pub fn with_sample(mut self, context: &mut Context, guard: ir::Inst, reads: Vec<ir::Inst>) -> Self {
        self.sample = Some((PhaseGate::observe(context, guard), reads));
        self
    }

    pub(super) fn bind(&self, context: &Context, callee: FuncId, args: &[ir::Value]) -> Result<u32, Error> {
        let f = &context.func;
        if callee != self.callee || args.len() != 3
            || args.iter().enumerate().any(|(lane, &word)| Operand::selected(f, word) != Some(Operand::Parameter(lane)))
        {
            return Err(invalid("guarded histogram changed its current phase packet"));
        }
        let span = self.span.selected(context)
            .ok_or_else(|| invalid("selected histogram changed its admitted span condition"))?;
        let entry = f.layout.inst_block(self.instruction)
            .ok_or_else(|| invalid("selected histogram lost its guarded call"))?;
        if reachable_without(f, entry, &[span]) {
            return Err(invalid("selected histogram bypasses its span admission"));
        }
        if let Some(([empty, capacity], read)) = &self.counters {
            let error = || invalid("selected histogram bypasses its counter capacity admission");
            let empty = empty.selected(context).ok_or_else(error)?;
            let capacity = capacity.selected(context).ok_or_else(error)?;
            let read = f.layout.inst_block(*read).ok_or_else(error)?;
            if reachable_without(f, read, &[span]) || reachable_without(f, entry, &[empty, capacity]) {
                return Err(error());
            }
        }
        if let Some((limit, reads)) = &self.sample {
            let error = || invalid("selected tally bypasses its initialized sample window");
            let limit = limit.selected(context).ok_or_else(error)?;
            if reachable_without(f, entry, &[limit]) || reads.iter().any(|&read| {
                f.layout.inst_block(read).is_none_or(|block| {
                    reachable_without(f, block, &[span]) || reachable_without(f, block, &[limit])
                })
            }) {
                return Err(error());
            }
        }
        super::super::production_marks::histogram_call(self.header, self.variant)
            .ok_or_else(|| invalid("guarded histogram has no available source identity"))
    }
}

/// The gap-sort recognizer supplies the exact initialized U32 view, bound
/// and gap word. Keep the three argument roles through normal selection.
pub(in crate::native_artifact::program::compact) struct GapSortCall {
    pub instruction: ir::Inst,
    pub scope: u32,
    pub header: u32,
    callee: FuncId,
    branch: ir::Inst,
}

impl GapSortCall {
    pub fn new(instruction: ir::Inst, callee: FuncId, branch: ir::Inst, scope: u32, header: u32) -> Self {
        Self { instruction, scope, header, callee, branch }
    }

    pub(super) fn bind(&self, f: &ir::Function, callee: FuncId, args: &[ir::Value]) -> Result<u32, Error> {
        let error = || invalid("selected gap sort changed its current packet, target or continuation");
        if callee != self.callee || args.len() != 3 {
            return Err(error());
        }
        for (&arg, expected) in args.iter().zip([16, 0, 8]) {
            let lane = f.dfg.try_resolve_aliases(arg)
                .and_then(|word| f.dfg.value_def(word).inst())
                .and_then(|load| Lane::selected(f, load, [1, 2]));
            if lane.is_none_or(|lane| lane.packet != 1 || lane.offset != expected || lane.write) {
                return Err(error());
            }
        }
        let InstructionData::Brif { arg, .. } = f.dfg.insts[self.branch] else {
            return Err(error());
        };
        if f.layout.inst_block(self.instruction) != f.layout.inst_block(self.branch)
            || f.dfg.try_resolve_aliases(arg) != Some(f.dfg.first_result(self.instruction))
        {
            return Err(error());
        }
        super::super::production_marks::gap_sort(self.header).ok_or_else(error)
    }
}

/// The preserving capacity helper writes one word to its caller's stack.
pub(in crate::native_artifact::program::compact) struct CapacityPacket {
    store: ir::Inst,
    word: usize,
}

impl CapacityPacket {
    pub fn observe(context: &mut Context, store: ir::Inst) -> Self {
        let word = context.func.dfg.inst_args(store)[0];
        Self { store, word: context.observe_operand(store, 0, word) }
    }

    pub(super) fn bind(&self, context: &Context) -> Result<ir::Inst, Error> {
        let f = &context.func;
        let error = || invalid("capacity helper changed its exact private result word");
        let InstructionData::Store { opcode: Opcode::Store, args: [value, address], flags, offset } = f.dfg.insts[self.store]
            else { return Err(error()) };
        let word = ir::AbiParam::new(types::I64);
        if f.signature.call_conv != cranelift_codegen::isa::CallConv::PreserveAll
            || f.signature.params.as_slice() != [word; 4] || !f.signature.returns.is_empty()
            || f.layout.inst_block(self.store).is_none()
            || flags != MemFlags::new() || i32::from(offset) != 0
            || f.dfg.value_type(value) != types::I64
            || Operand::selected(f, address) != Some(Operand::Parameter(3))
            || context.observed_value(self.word).is_none_or(|expected| {
                !super::super::production_reads::same_selected_word(f, &context.cfg, expected, value)
            })
        {
            return Err(error());
        }
        Ok(self.store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn histogram_call_cannot_bypass_its_issued_span_gate() {
        use cranelift_jit::{JITBuilder, JITModule};
        use cranelift_module::{Linkage, Module, default_libcall_names};

        let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        let mut context = module.make_context();
        let word = AbiParam::new(types::I64);
        context.func.signature.params.extend([word; 3]);
        let signature = context.func.signature.clone();
        let callee = module.declare_function("test_histogram", Linkage::Import, &signature).unwrap();
        let function = module.declare_func_in_func(callee, &mut context.func);

        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        let fast = b.create_block();
        let fallback = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let &[heap, packet, output] = b.block_params(entry) else { unreachable!() };
        let span = b.ins().brif(heap, fast, &[], fallback, &[]);
        b.switch_to_block(fast);
        let args = [heap, packet, output];
        let call = b.ins().call(function, &args);
        b.ins().return_(&[]);
        b.switch_to_block(fallback);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        let witness = HistogramCall::observe(&mut context, call, callee, 19, 7, span, None);
        assert!(witness.bind(&context, callee, &args).is_ok());
        assert!(witness.bind(&context, callee, &[heap, output, packet]).is_err());
        context.func.dfg.replace(span).brif(packet, fast, &[], fallback, &[]);
        assert!(witness.bind(&context, callee, &args).is_err());
        context.func.dfg.replace(span).jump(fast, &[]);
        assert!(witness.bind(&context, callee, &args).is_err());
    }

    #[test]
    fn gap_sort_requires_the_current_data_length_and_gap_packet() {
        use cranelift_jit::{JITBuilder, JITModule};
        use cranelift_module::{Linkage, Module, default_libcall_names};

        let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        let mut context = module.make_context();
        let word = AbiParam::new(types::I64);
        context.func.signature.params.extend([word; 3]);
        let mut signature = module.make_signature();
        signature.params.extend([word; 3]);
        signature.returns.push(word);
        let callee = module.declare_function("test_sort", Linkage::Import, &signature).unwrap();
        let function = module.declare_func_in_func(callee, &mut context.func);

        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        let sorted = b.create_block();
        let original = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let &[_, packet, _] = b.block_params(entry) else { unreachable!() };
        let flags = MemFlags::new();
        let length = b.ins().load(types::I64, flags, packet, 0);
        let gaps = b.ins().load(types::I64, flags, packet, 8);
        let current = b.ins().load(types::I64, flags, packet, 16);
        let stale = b.ins().load(types::I64, flags, packet, 24);
        let call = b.ins().call(function, &[current, length, gaps]);
        let result = b.inst_results(call)[0];
        let branch = b.ins().brif(result, sorted, &[], original, &[]);
        for exit in [sorted, original] {
            b.switch_to_block(exit);
            b.ins().return_(&[]);
        }
        b.seal_all_blocks();
        b.finalize();

        let witness = GapSortCall::new(call, callee, branch, 7, 19);
        let f = &mut context.func;
        assert!(witness.bind(f, callee, &[current, length, gaps]).is_ok());
        assert!(witness.bind(f, callee, &[stale, length, gaps]).is_err());
        assert!(witness.bind(f, callee, &[current, stale, gaps]).is_err());
        assert!(witness.bind(f, callee, &[current, gaps, length]).is_err());
        let InstructionData::Brif { arg, .. } = &mut f.dfg.insts[branch] else { unreachable!() };
        *arg = current;
        assert!(witness.bind(f, callee, &[current, length, gaps]).is_err());
    }

    #[test]
    fn capacity_packet_requires_its_result_word_and_address() {
        for case in 0..3 {
            let mut context = Context::new();
            context.func.signature.call_conv = cranelift_codegen::isa::CallConv::PreserveAll;
            context.func.signature.params.extend([AbiParam::new(types::I64); 4]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let &[value, stale_address, stale_word, output] = b.block_params(entry) else { unreachable!() };
            let store = b.ins().store(MemFlags::new(), value, output, 0);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();

            let packet = CapacityPacket::observe(&mut context, store);
            if case == 1 {
                context.func.dfg.replace(store).store(MemFlags::new(), value, stale_address, 0);
            } else if case == 2 {
                context.func.dfg.replace(store).store(MemFlags::new(), stale_word, output, 0);
            }
            context.flowgraph();
            assert_eq!(packet.bind(&context).is_ok(), case == 0);
        }
    }

    #[test]
    fn result_packet_requires_the_current_rematerialized_word() {
        for stale in [false, true] {
            let mut context = Context::new();
            context.func.signature.params.extend([AbiParam::new(types::I64); 3]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let &[count, decrement, result] = b.block_params(entry) else { unreachable!() };
            let expected = b.ins().isub(count, decrement);
            let current = if stale { result } else { decrement };
            let rematerialized = b.ins().isub(count, current);
            let store = b.ins().store(MemFlags::new(), expected, result, 112);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();

            let packet = PhasePacket::capture(&mut context).unwrap();
            context.func.dfg.replace(store).store(MemFlags::new(), rematerialized, result, 112);
            context.flowgraph();
            assert_eq!(packet.bind(&context).is_ok(), !stale);
        }
    }
}
