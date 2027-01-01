//! Lower a checked prepared phase's optional page before its ordinary scan.
use super::{
    checked_entry::{invalid, nested_table::{PreparedScan, Query}, production_marks::prepared_match_lane},
    layout::{ARRAY_OWNER, ARRAY_WORDS, Layout, LayoutKind, Type},
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::common::ssa_words::Words,
    compiler::{backend, offset},
};
use cranelift_codegen::ir::{
    AbiParam, Inst, InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind, Value,
    condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::{FuncId, Linkage, Module};

const PACKET_WORDS: usize = 16;
const REPLY_WORDS: usize = 3;

pub(super) struct PreparedMatches {
    pub table: cranelift_module::DataId,
    pub scan: PreparedScan,
    pub queries: [FuncId; 3],
    seed: [usize; 12],
    carrier: [usize; 12],
}

fn scalar(ty: &Type, width: u8) -> bool {
    matches!(ty.kind, LayoutKind::Scalar { bytes, signed: false, float: false } if bytes == width)
}

fn row(ty: &Type, width: u8) -> bool {
    ty.words == ARRAY_WORDS && ty.owners == [ARRAY_OWNER]
        && ty.element().is_ok_and(|ty| scalar(ty, width))
}

impl PreparedMatches {
    pub(super) fn check_query(layout: &Layout, query: &Query, scalars: usize) -> bool {
        let [data, history, fields @ ..] = query.inputs.as_slice() else { return false };
        row(layout.ty(*data), 1) && row(layout.ty(*history), 2)
            && fields.len() == scalars && fields.iter().all(|&v| scalar(layout.ty(v), 8))
            && scalar(layout.ty(query.output), 8) && scalar(layout.ty(query.decision), 1)
    }

    pub(super) fn new<M: Module>(
        module: &mut M,
        layout: &Layout,
        scan: PreparedScan,
        queries: [FuncId; 3],
        feedback: bool,
    ) -> Result<Self, NativeCompileError> {
        let frame = |value| {
            let ty = layout.ty(value);
            let fields = ty.fields()?;
            if fields.len() != 12
                || ![1, 2, 2, 8, 4].into_iter().zip([0, 1, 2, 4, 5])
                    .all(|(width, lane)| row(&fields[lane].ty, width))
                || ![3, 6, 7, 8, 9, 10, 11].into_iter().all(|lane| scalar(&fields[lane].ty, 8))
            {
                return Err(invalid("prepared matches changed the checked scan frame"));
            }
            let base = layout.slot(value);
            Ok(core::array::from_fn(|i| base + fields[i].offset))
        };
        let seed = frame(scan.seed.get())?;
        let carrier = frame(scan.carrier.get())?;
        // Only the proved symbol domain and storage bounds cross
        // this boundary. All decisions run inside the private functions.
        let [distance, position] = scan.fields.shifts();
        let mut bytes: Vec<u8> = [scan.minimum, scan.maximum, scan.token_limit, scan.overrun, distance, position, u64::from(feedback)]
            .into_iter().flat_map(u64::to_ne_bytes).collect();
        bytes.extend(scan.symbols.iter().copied().flat_map(u16::to_ne_bytes));
        let table = module
            .declare_anonymous_data(false, false)
            .map_err(backend)?;
        let mut desc = cranelift_module::DataDescription::new();
        desc.define(bytes.into_boxed_slice());
        desc.set_align(8);
        module.define_data(table, &desc).map_err(backend)?;
        Ok(Self {
            table,
            scan,
            queries,
            seed,
            carrier,
        })
    }

    pub(super) fn state(&self, b: &mut FunctionBuilder<'_>) -> State {
        let stack = |b: &mut FunctionBuilder<'_>, words: usize| {
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, (words * 8) as u32, 3))
        };
        State {
            pin: stack(b, 2),
            input: stack(b, PACKET_WORDS),
            output: stack(b, REPLY_WORDS),
            bindings: Vec::new(),
        }
    }

    pub(super) fn pin<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        heap: Value,
        state: &mut State,
    ) -> Result<(), NativeCompileError> {
        let [input, _, _, through, _, _, _, position, _, _, extent, floor] = self.seed;
        let len = words.read(b, input + 1);
        let through = words.read(b, through);
        let zero = b.ins().iconst(types::I64, 0);
        let take = b.create_block();
        let resume = b.create_block();
        let pin = b.append_block_param(resume, types::I64);
        // The borrowed row may extend beyond this scan's logical end. Only
        // speculate when both cover the minimum parallel history window.
        // The optional pin still receives the full loan for identity checks.
        let extent = words.read(b, extent);
        let available = b.ins().umin(len, extent);
        let enough = b.ins().icmp_imm(
            IntCC::UnsignedGreaterThanOrEqual,
            available,
            self.scan.layout.minimum() as i64,
        );
        b.ins().brif(enough, take, &[], resume, &[zero.into()]);
        b.switch_to_block(take);
        let data = words.read(b, input);
        let position = words.read(b, position);
        let floor = words.read(b, floor);
        let args = [heap, data, len, through, position, floor];
        let call = runtime(module, b, "mech_compact_pin_prepared_matches", &args)?;
        state.bindings.push(Access::call(self.scan.initialize, Use::Pin, call, &args));
        let raw_index = b.inst_results(call)[0];
        b.ins().jump(resume, &[raw_index.into()]);
        b.switch_to_block(resume);
        b.ins().stack_store(pin, state.pin, 0);
        b.ins().stack_store(through, state.pin, 8);
        Ok(())
    }

    pub(super) fn apply<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        heap: Value,
        state: &mut State,
    ) -> Result<(), NativeCompileError> {
        let [input, _, _, through, tokens, tally, observations, position, begin, limit, _, floor] = self.carrier;
        let lookup = b.create_block();
        let run = b.create_block();
        let applied = b.create_block();
        let resume = b.create_block();

        let index = b.ins().stack_load(types::I64, state.pin, 0);
        let pinned = b.ins().stack_load(types::I64, state.pin, 8);
        let through_now = words.read(b, through);
        let position_now = words.read(b, position);
        let base = b.ins().iadd_imm(pinned, -(self.scan.layout.tile as i64));
        let delta = b.ins().isub(position_now, base);
        let same = b.ins().icmp(IntCC::Equal, through_now, pinned);
        let inside = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, delta, self.scan.layout.tile as i64);
        let ready = b.ins().icmp_imm(IntCC::NotEqual, index, 0);
        let in_page = b.ins().band(same, inside);
        let ready = b.ins().band(in_page, ready);
        let guard = b.ins().brif(ready, lookup, &[], resume, &[]);
        b.switch_to_block(lookup);
        let byte_offset = b.ins().ishl_imm(delta, 1);
        let address = b.ins().iadd(index, byte_offset);
        let group = b.ins().load(types::I16, MemFlags::new(), address, 0);
        let cranelift_codegen::ir::ValueDef::Result(load, _) = b.func.dfg.value_def(group) else {
            unreachable!("group index load defines its result");
        };
        state.bindings.push(Access {
            site: self.scan.header,
            kind: Use::Index,
            instruction: load,
            operands: vec![address],
            branch: Some((guard, ready, lookup)),
        });
        b.ins().brif(group, run, &[], resume, &[]);
        b.switch_to_block(run);
        let lanes = [
            input, input + 1, through, position, begin, limit, floor,
            tokens, tokens + 1, tokens + 2, tokens + ARRAY_OWNER,
            tally, tally + 1, tally + 2, tally + ARRAY_OWNER, observations,
        ];
        for (lane, slot) in lanes.into_iter().enumerate() {
            let v = words.read(b, slot);
            let store = b.ins().stack_store(v, state.input, offset(lane)?);
            b.func.set_srcloc(store, prepared_match_lane(lane));
            state.bindings.push(Access {
                site: self.scan.header,
                kind: Use::Packet,
                instruction: store,
                operands: vec![v],
                branch: None,
            });
        }
        let input = b.ins().stack_addr(types::I64, state.input, 0);
        let output = b.ins().stack_addr(types::I64, state.output, 0);
        let args = [heap, input, output];
        let call = runtime(module, b, "mech_compact_apply_prepared_matches", &args)?;
        state.bindings.push(Access::call(self.scan.header, Use::Apply, call, &args));
        let status = b.inst_results(call)[0];
        let success = b.ins().brif(status, applied, &[], resume, &[]);
        b.switch_to_block(applied);
        let at = b.ins().stack_load(types::I64, state.output, 0);
        let size = b.ins().stack_load(types::I64, state.output, 8);
        let seen = b.ins().stack_load(types::I64, state.output, 16);
        for (lane, value) in [at, size, seen].into_iter().enumerate() {
            let cranelift_codegen::ir::ValueDef::Result(instruction, _) = b.func.dfg.value_def(value) else {
                unreachable!("prepared reply load defines its result");
            };
            b.func.set_srcloc(instruction, prepared_match_lane(PACKET_WORDS + lane));
            state.bindings.push(Access {
                site: self.scan.header,
                kind: Use::Reply,
                instruction,
                operands: Vec::new(),
                branch: Some((success, status, applied)),
            });
        }
        words.write(b, position, at);
        words.write(b, tokens + 1, size);
        words.write(b, tokens + 4, size);
        words.write(b, observations, seen);
        b.ins().jump(resume, &[]);
        b.switch_to_block(resume);
        Ok(())
    }
}

fn runtime<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    symbol: &str,
    args: &[Value],
) -> Result<Inst, NativeCompileError> {
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); args.len()];
    signature.returns.push(AbiParam::new(types::I64));
    let target = module.declare_function(symbol, Linkage::Import, &signature).map_err(backend)?;
    let target = module.declare_func_in_func(target, b.func);
    Ok(b.ins().call(target, args))
}

pub(super) struct State {
    pin: StackSlot,
    input: StackSlot,
    output: StackSlot,
    pub bindings: Vec<Access>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Use {
    Pin,
    StripedIndex,
    Index,
    Packet,
    Apply,
    Reply,
}

pub(super) struct Access {
    pub site: u32,
    pub kind: Use,
    pub instruction: Inst,
    pub operands: Vec<Value>,
    pub branch: Option<(Inst, Value, cranelift_codegen::ir::Block)>,
}

impl Access {
    pub(super) fn call(site: u32, kind: Use, instruction: Inst, operands: &[Value]) -> Self {
        Self { site, kind, instruction, operands: operands.to_vec(), branch: None }
    }
}

pub(super) struct CompactedAccess {
    proof: Access,
    operands: Vec<super::checked_entry::production_values::Words<1>>,
    condition: Option<super::checked_entry::production_values::Words<1>>,
}

impl Access {
    pub(super) fn before_compaction(self, function: &cranelift_codegen::ir::Function) -> Result<CompactedAccess, NativeCompileError> {
        use super::checked_entry::production_values::Words;
        let remember = |word| Words::before_compaction(function, [word])
            .ok_or_else(|| invalid("prepared match access lacks a current operand"));
        let operands = self.operands.iter().copied().map(remember).collect::<Result<Vec<_>, _>>()?;
        let condition = self.branch.map(|(_, word, _)| remember(word)).transpose()?;
        Ok(CompactedAccess { proof: self, operands, condition })
    }
}

pub(super) struct ObservedAccess {
    proof: Access,
    observed: Vec<usize>,
    condition: Option<usize>,
    slot: Option<StackSlot>,
    offset: Option<i32>,
}

impl CompactedAccess {
    pub(super) fn observe(self, context: &mut cranelift_codegen::Context) -> Result<ObservedAccess, NativeCompileError> {
        let word = |definition: super::checked_entry::production_values::Words<1>| {
            definition.after_compaction(&context.func).map(|[word]| word)
                .ok_or_else(|| invalid("prepared match access lost a compacted operand"))
        };
        let operands = self.operands.into_iter().map(word).collect::<Result<Vec<_>, _>>()?;
        let condition = self.condition.map(word).transpose()?;
        let inst = self.proof.instruction;
        let (slot, offset) = match context.func.dfg.insts[inst] {
            cranelift_codegen::ir::InstructionData::StackStore { stack_slot, offset, .. }
            | cranelift_codegen::ir::InstructionData::StackLoad { stack_slot, offset, .. } =>
                (Some(stack_slot), Some(i32::from(offset))),
            _ => (None, None),
        };
        let observed = operands.into_iter().enumerate()
            .map(|(lane, value)| context.observe_operand(inst, lane, value)).collect();
        let condition = self.proof.branch.zip(condition)
            .map(|((branch, _, _), test)| context.observe_operand(branch, 0, test));
        Ok(ObservedAccess { proof: self.proof, observed, condition, slot, offset })
    }
}

impl ObservedAccess {
    pub(super) fn bind(
        &self,
        context: &cranelift_codegen::Context,
    ) -> Result<(Inst, u32, Use), NativeCompileError> {
        use cranelift_codegen::ir::{InstructionData, Opcode};
        let f = &context.func;
        let inst = self.proof.instruction;
        let at = f.layout.inst_block(inst).ok_or_else(|| {
            eprintln!("compact-stage: prepared {:?} site {} {inst} was removed", self.proof.kind, self.proof.site);
            invalid("selected prepared match access disappeared")
        })?;
        let args = f.dfg.inst_args(inst);
        let args = match self.proof.kind {
            Use::Packet => args.get(..1).ok_or_else(|| invalid("prepared packet store lost its value"))?,
            Use::Reply => &[],
            _ => args,
        };
        if args.len() != self.observed.len() || !args.iter().zip(&self.observed).all(|(&word, &seen)| {
            context.observed_value(seen).is_some_and(|source| {
                super::checked_entry::production_reads::same_selected_word(f, &context.cfg, source, word)
            })
        }) {
            if std::env::var_os("MECH_DIAGNOSTIC_ROUTE").is_some() {
                let expected = self.observed.iter().map(|&seen| context.observed_value(seen)).collect::<Vec<_>>();
                eprintln!("compact-stage: prepared {:?} site {} {inst}, expected {expected:?}, selected {args:?}",
                    self.proof.kind, self.proof.site);
            }
            return Err(invalid("selected prepared match access changed its operands"));
        }
        let stack_lane = |slot, offset| self.slot == Some(slot) && self.offset == Some(offset);
        let lowered_lane = |address, offset| {
            let Some((slot, base)) = super::checked_entry::packet_stack_address(f, address) else {
                return false;
            };
            f.dfg.ctrl_typevar(inst) == types::I64
                && base.checked_add(offset).is_some_and(|offset| stack_lane(slot, offset))
        };
        let valid = match (self.proof.kind, f.dfg.insts[inst]) {
            (Use::Pin | Use::Apply | Use::StripedIndex, InstructionData::Call { opcode: Opcode::Call, .. }) => true,
            (Use::Packet, InstructionData::StackStore { stack_slot, offset, .. })
            | (Use::Reply, InstructionData::StackLoad { stack_slot, offset, .. }) =>
                stack_lane(stack_slot, i32::from(offset)),
            (Use::Packet, InstructionData::Store { opcode: Opcode::Store, args: [_, address], offset, .. })
            | (Use::Reply, InstructionData::Load { opcode: Opcode::Load, arg: address, offset, .. }) =>
                lowered_lane(address, i32::from(offset)),
            (Use::Index, InstructionData::Load { opcode, offset, .. }) =>
                i32::from(offset) == 0 && (opcode == Opcode::Uload16
                    || opcode == Opcode::Load && f.dfg.ctrl_typevar(inst) == types::I16),
            _ => false,
        };
        if !valid {
            return Err(invalid("selected prepared match access changed its layout"));
        }
        if let Some((branch, _, pass)) = self.proof.branch {
            let from = f.layout.inst_block(branch).ok_or_else(|| invalid("selected prepared match guard disappeared"))?;
            let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[branch]
                else { return Err(invalid("selected prepared match guard changed shape")) };
            let [yes, no] = blocks.map(|edge| edge.block(&f.dfg.value_lists));
            let condition = self.condition.and_then(|seen| context.observed_value(seen));
            if yes != pass || yes == no || f.dfg.try_resolve_aliases(arg) != condition {
                return Err(invalid("selected prepared match access lost its true guard"));
            }
            let mut pending = f.layout.entry_block().into_iter().collect::<Vec<_>>();
            let mut visited = std::collections::BTreeSet::new();
            while let Some(block) = pending.pop() {
                if block == at {
                    return Err(invalid("prepared match access can bypass its guard"));
                }
                if visited.insert(block) {
                    pending.extend(f.block_successors(block).filter(|&next| block != from || next != pass));
                }
            }
        }
        Ok((inst, self.proof.site, self.proof.kind))
    }
}

#[path = "prepared_sample.rs"]
mod sampler;
pub(super) use sampler::sample_function;
