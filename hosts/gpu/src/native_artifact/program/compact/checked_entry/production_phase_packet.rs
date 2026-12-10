//! Keep the numeric lowerer's private packet accesses tied to the selected ABI.
use super::{Error, Operand, invalid};
use cranelift_codegen::{Context, ir::{self, InstructionData, MemFlags, Opcode, types}};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct PhasePacket(BTreeMap<ir::Inst, Access>);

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
    fn selected(f: &ir::Function, at: ir::Inst) -> Option<Self> {
        let (base, offset, write, flags) = match f.dfg.insts[at] {
            InstructionData::Load { opcode: Opcode::Load, flags, arg, offset } => (arg, offset, false, flags),
            InstructionData::Store { opcode: Opcode::Store, flags, args: [_, arg], offset } => (arg, offset, true, flags),
            _ => return None,
        };
        if f.dfg.ctrl_typevar(at) != types::I64 {
            return None;
        }
        let (relative, terms) = super::super::production_reads::linear_address(Operand::selected(f, base)?);
        let packet = (1..=2).find(|&packet| terms == BTreeMap::from([(Operand::Parameter(packet), 1)]))?;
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
    pub fn capture(context: &mut Context) -> Option<Self> {
        let f = &context.func;
        let accesses = f.layout.blocks().flat_map(|block| f.layout.block_insts(block))
            .filter_map(|at| {
                let lane = Lane::selected(f, at)?;
                let value = lane.write.then(|| f.dfg.inst_args(at)[0]);
                Some((at, lane, value))
            }).collect::<Vec<_>>();
        if accesses.is_empty() {
            return None;
        }
        if !accesses.iter().any(|(_, lane, _)| lane.write) {
            return None;
        }
        Some(Self(accesses.into_iter().map(|(at, lane, value)| {
            context.observe_pruning(at);
            let value = value.map(|word| context.observe_operand(at, 0, word));
            (at, Access { lane, value })
        }).collect()))
    }

    pub(super) fn bind(&self, context: &Context) -> Result<(BTreeSet<ir::Inst>, [u32; 2]), Error> {
        let f = &context.func;
        let mut selected = BTreeSet::new();
        let mut footprint = [0; 2];
        for (&at, access) in &self.0 {
            if context.was_pruned_unreachable(at) {
                continue;
            }
            if f.layout.inst_block(at).is_none() && !access.lane.write {
                // Selection may eliminate an unused packet load. It has no
                // independent memory effect on the proven caller stack.
                continue;
            }
            if Lane::selected(f, at) != Some(access.lane) || f.layout.inst_block(at).is_none()
                || access.value.is_some_and(|value| {
                    let actual = f.dfg.inst_args(at)[0];
                    context.observed_value(value).is_none_or(|expected| {
                        !super::super::production_reads::same_selected_word(f, &context.cfg, expected, actual)
                    })
                })
            {
                if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                    let actual = Lane::selected(f, at);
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
