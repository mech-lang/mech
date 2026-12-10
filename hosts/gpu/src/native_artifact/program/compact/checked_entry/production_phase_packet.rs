//! Keep the numeric lowerer's private packet accesses tied to the selected ABI.
use super::{Error, Operand, invalid};
use cranelift_codegen::{Context, ir::{self, InstructionData, MemFlags, Opcode, types}};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct PhasePacket(BTreeMap<ir::Inst, Access>);

#[derive(Clone, Copy, PartialEq, Eq)]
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
            let value = value.map(|word| context.observe_scoped_value(at, word));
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
                    let actual = f.dfg.try_resolve_aliases(f.dfg.inst_args(at)[0]);
                    actual.is_none() || actual != context.observed_value(value)
                })
            {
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
