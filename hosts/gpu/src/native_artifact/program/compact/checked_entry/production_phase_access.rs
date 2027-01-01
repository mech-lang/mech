//! Selected memory effects of the ordinary checked numeric phase lowerer.
use super::super::{production_marks, production_reads::IndexFormula, production_values::Words, provenance::LoopSites};
use super::{Error, invalid};
use cranelift_codegen::{
    Context,
    flowgraph::ControlFlowGraph,
    ir::{self, InstructionData, MemFlags, Opcode, ValueDef, condcodes::IntCC, types},
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeIterationAction as Action,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program) struct PhaseAccessAnchor {
    instruction: ir::Inst,
    marker: u32,
    address: ir::Value,
    value: Option<ir::Value>,
    division: Option<(ir::Inst, [ir::Value; 2])>,
    scope: Option<u32>,
    width: u8,
    write: bool,
    flags: MemFlags,
    offset: i32,
    group_parent: Option<Option<u32>>,
    fused_stores: Option<[u32; 2]>,
}

#[derive(Clone)]
pub(in crate::native_artifact::program) struct PhaseAccess {
    anchor: PhaseAccessAnchor,
    address: usize,
    indexed_address: Option<IndexFormula>,
    value: Option<usize>,
    division: Option<(ir::Inst, [usize; 2])>,
    moved_from: Option<u32>,
    seed_guard: Option<SeedGuard>,
}

#[derive(Clone, Copy)]
struct SeedGuard {
    branch: ir::Inst,
    length: usize,
}

impl SeedGuard {
    fn admits(self, context: &Context, load: ir::Inst) -> bool {
        let f = &context.func;
        let Some(block) = f.layout.inst_block(load) else { return false };
        let Some(guard) = f.layout.inst_block(self.branch) else { return false };
        let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[self.branch] else {
            return false;
        };
        let Some(condition) = f.dfg.try_resolve_aliases(arg) else { return false };
        let ValueDef::Result(compare, 0) = f.dfg.value_def(condition) else { return false };
        let Some(length) = context.observed_value(self.length) else { return false };
        let nonempty = match f.dfg.insts[compare] {
            InstructionData::IntCompareImm { cond, arg, imm, .. }
                if f.dfg.try_resolve_aliases(arg) == Some(length) && imm.bits() == 0 => cond,
            InstructionData::IntCompare { cond, args, .. }
                if [args, [args[1], args[0]]].into_iter().any(|[arg, zero]| {
                    f.dfg.try_resolve_aliases(arg) == Some(length)
                        && matches!(f.dfg.try_resolve_aliases(zero).map(|v| f.dfg.value_def(v)),
                            Some(ValueDef::Result(at, 0)) if matches!(f.dfg.insts[at],
                                InstructionData::UnaryImm { opcode: Opcode::Iconst, imm, .. } if imm.bits() == 0))
                }) => cond,
            _ => return false,
        };
        let lane = match nonempty {
            IntCC::NotEqual => 0,
            IntCC::Equal => 1,
            _ => return false,
        };
        if f.layout.last_inst(guard) != Some(self.branch)
            || blocks[lane].block(&f.dfg.value_lists) != block
            || blocks[1 - lane].block(&f.dfg.value_lists) == block
        {
            return false;
        }
        let cfg = ControlFlowGraph::with_function(f);
        let mut preds = cfg.pred_iter(block);
        preds.next().is_some_and(|edge| edge.inst == self.branch) && preds.next().is_none()
    }
}

impl PhaseAccessAnchor {
    pub fn record(
        sites: &LoopSites,
        site: usize,
        source_action: &Action,
        instruction: ir::Inst,
        width: u8,
        address: ir::Value,
        value: Option<ir::Value>,
        division: Option<(ir::Inst, [ir::Value; 2])>,
    ) -> Result<Option<Self>, Error> {
        let write = value.is_some();
        let Some((site, scope)) = Self::certified_source(sites, site, source_action, width, write)? else {
            return Ok(None);
        };
        let marker = production_marks::phase_access(site, write)
            .ok_or_else(|| invalid("numeric phase access exceeds its source marker range"))?;
        Ok(Some(Self {
            instruction,
            marker,
            address,
            value,
            division,
            scope,
            width,
            write,
            flags: MemFlags::new(),
            offset: 0,
            group_parent: scope.and_then(|scope| sites.production_parent(scope)),
            fused_stores: None,
        }))
    }

    pub fn certified_source(
        sites: &LoopSites, site: usize, source_action: &Action, width: u8, write: bool,
    ) -> Result<Option<(u32, Option<u32>)>, Error> {
        if write && let Ok(id) = u32::try_from(site)
            && let Some(source) = sites.element_appends.get(&id)
        {
            if width != source.width || !matches!(source_action,
                Action::LibraryCall { template, operands, output }
                    if template.primitive() == Primitive::SequenceAppend
                        && operands.as_ref() == [source.row, source.element] && *output == source.output)
            {
                return Err(invalid("numeric append changed its source row, element, result or width"));
            }
            return Ok(Some((id, source.scope)));
        }
        let source = if write {
            sites.replacement(site)
        } else {
            sites.read(site)
        };
        let Some(source) = source else {
            return Ok(None);
        };
        let operation = if write {
            Primitive::MatrixIndexedReplace
        } else {
            Primitive::MatrixScalarAccess
        };
        if width != source.width
            || !matches!(
                source_action,
                Action::LibraryCall { template, operands, output }
                    if template.primitive() == operation
                        && operands.first() == Some(&source.row.value)
                        && operands.last() == Some(&source.selector.value)
                        && *output == source.output
            )
        {
            return Err(invalid(
                "numeric phase access changed its certified source row, selector or width",
            ));
        }
        Ok(Some((source.site, source.scope)))
    }

    pub(in crate::native_artifact::program::compact) fn collection_read(
        sites: &LoopSites,
        site: usize,
        iteration: u32,
        source: mech_engine::native_artifact::NativeMatchValue,
        element: mech_engine::native_artifact::NativeMatchValue,
        instruction: ir::Inst,
        address: ir::Value,
        width: u8,
    ) -> Result<Option<Self>, Error> {
        let site = u32::try_from(site).map_err(|_| invalid("collection read site overflows"))?;
        let Some(expected) = sites.collection_reads.get(&site) else { return Ok(None) };
        if *expected != (iteration, source, element, width) {
            return Err(invalid("collection read lost its current row and cursor"));
        }
        let marker = production_marks::phase_access(site, false)
            .ok_or_else(|| invalid("collection read exceeds its marker range"))?;
        Ok(Some(Self { instruction, marker, address, value: None, division: None, scope: Some(iteration), width, write: false, flags: MemFlags::new(), offset: 0, group_parent: None, fused_stores: None }))
    }

    pub(in crate::native_artifact::program::compact) fn before_collection_compaction(
        self, function: &ir::Function,
    ) -> Result<CompactedCollectionRead, Error> {
        let operands = Words::before_compaction(function, [self.address, self.value.unwrap_or(self.address)])
            .ok_or_else(|| invalid("collection access lost its selected operands"))?;
        Ok(CompactedCollectionRead { anchor: self, operands })
    }

    /// Each vector access belongs to one certified source read or builder push.
    /// Keep the expected address, byte displacement and store value independent
    /// of the operands that survive selection.
    pub(in crate::native_artifact::program::compact) fn collection_group(
        site: u32, scope: u32, lane: usize, instruction: ir::Inst, address: ir::Value,
        value: Option<ir::Value>,
    ) -> Result<Self, Error> {
        let marker = production_marks::grouped_access(site, lane)
            .ok_or_else(|| invalid("collection group exceeds its source identity range"))?;
        Ok(Self {
            instruction, marker, address, value, division: None, scope: Some(scope),
            width: 16, write: value.is_some(), flags: MemFlags::new(), offset: (lane * 16) as i32,
            group_parent: None, fused_stores: None,
        })
    }

    pub fn grouped(
        f: &ir::Function, site: u32, scope: Option<u32>, lane: usize, instruction: ir::Inst,
    ) -> Result<Self, Error> {
        let marker = production_marks::grouped_access(site, lane)
            .ok_or_else(|| invalid("grouped row effect exceeds its source identity range"))?;
        let (address, value, width, flags, offset) = match f.dfg.insts[instruction] {
            InstructionData::Load { opcode, arg, flags, offset } => {
                let width = match opcode {
                    Opcode::Uload8 => 1,
                    Opcode::Uload16 => 2,
                    Opcode::Uload32 => 4,
                    Opcode::Load if matches!(f.dfg.ctrl_typevar(instruction), types::I8 | types::I32 | types::I64 | types::I64X2 | types::I32X4 | types::I8X16) =>
                        f.dfg.ctrl_typevar(instruction).bytes() as u8,
                    _ => return Err(invalid("grouped read changed its admitted width")),
                };
                (arg, None, width, flags, offset)
            }
            InstructionData::Store { opcode: Opcode::Store, args: [value, address], flags, offset }
                if matches!(f.dfg.value_type(value), types::I8 | types::I32 | types::I64 | types::I32X4) =>
                    (address, Some(value), f.dfg.value_type(value).bytes() as u8, flags, offset),
            _ => return Err(invalid("grouped row effect changed its scalar access shape")),
        };
        Ok(Self { instruction, marker, address, value, division: None, scope,
            width, write: value.is_some(), flags, offset: offset.into(), group_parent: None, fused_stores: None })
    }

    pub fn with_group_parent(mut self, parent: Option<u32>) -> Self {
        self.group_parent = Some(parent);
        self
    }

    pub fn observe(self, context: &mut Context) -> PhaseAccess {
        context.observe_pruning(self.instruction);
        if !self.write {
            context.observe_load_forwarding(self.instruction);
        }
        // A repeated typed access may use a neighboring element's base
        // and a signed byte displacement. Save the original arithmetic
        // before the old address definition disappears.
        let indexed_address = if matches!(self.width, 2 | 4 | 8)
            && production_marks::phase_access_site(self.marker).is_some()
        {
            if !context.cfg.is_valid() {
                context.compute_cfg();
            }
            IndexFormula::byte_offset(context, self.instruction, self.address)
        } else {
            None
        };
        let address =
            context.observe_operand(self.instruction, usize::from(self.write), self.address);
        let value = self
            .value
            .map(|value| context.observe_operand(self.instruction, 0, value));
        let division = self.division.map(|(at, [ordinal, rows])| {
            (
                at,
                [
                    context.observe_operand(at, 0, ordinal),
                    context.observe_operand(at, 1, rows),
                ],
            )
        });
        PhaseAccess {
            anchor: self,
            address,
            indexed_address,
            value,
            division,
            moved_from: None,
            seed_guard: None,
        }
    }
}

pub(in crate::native_artifact::program::compact) struct CompactedCollectionRead {
    anchor: PhaseAccessAnchor,
    operands: Words<2>,
}

impl CompactedCollectionRead {
    pub fn observe(self, context: &mut Context) -> Result<PhaseAccess, Error> {
        let [address, stored] = self.operands.after_compaction(&context.func)
            .ok_or_else(|| invalid("collection operands did not survive value compaction"))?;
        let value = self.anchor.value.map(|_| stored);
        Ok(PhaseAccessAnchor { address, value, ..self.anchor }.observe(context))
    }
}

impl PhaseAccess {
    pub(in crate::native_artifact::program::compact) fn tagged_store_copies(
        context: &mut Context, effects: &mut Vec<Self>, copies: &[(ir::Inst, [ir::Inst; 2])],
    ) -> Result<(), Error> {
        for &(original, selected) in copies {
            let source = effects.iter().find(|effect| effect.anchor.instruction == original)
                .map(|effect| effect.anchor)
                .ok_or_else(|| invalid("tagged store tail lacks its exact source effect"))?;
            for instruction in selected {
                let InstructionData::Store { opcode: Opcode::Store, args: [stored, address], flags, offset }
                    = context.func.dfg.insts[instruction]
                    else { return Err(invalid("tagged tail changed its copied store")); };
                if !source.write || context.func.dfg.value_type(stored).bytes() != u32::from(source.width)
                    || flags != source.flags || i32::from(offset) != source.offset
                {
                    return Err(invalid("tagged tail changed its certified store layout"));
                }
                let copy = PhaseAccessAnchor { instruction, address, value: Some(stored), ..source };
                effects.push(copy.observe(context));
            }
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn dense_lookup(
        context: &mut Context,
        effects: &mut Vec<Self>,
        site: u32,
        selected: crate::native_artifact::program::codegen::cfg_cleanup::composed_reads::DenseSelection,
    ) -> Result<(), Error> {
        let error = || invalid("composed dense lookup lacks its current certified cost read");
        let cost = effects.iter().find(|effect| effect.anchor.instruction == selected.cost)
            .map(|effect| effect.anchor)
            .filter(|cost| !cost.write && cost.width == 4)
            .ok_or_else(error)?;
        if effects.iter().any(|effect| {
            let slot = effect.anchor;
            slot.instruction == selected.slot && (slot.write || slot.width != 1 || slot.scope != cost.scope)
        }) {
            return Err(invalid("composed dense lookup changed its literal slot read"));
        }
        let count = selected.loads.len();
        if !matches!(count, 2 | 3) {
            return Err(invalid("composed dense lookup changed its issued loads"));
        }
        for (lane, instruction) in selected.loads.into_iter().enumerate() {
            let marker = 224 + lane;
            let mut access = PhaseAccessAnchor::grouped(&context.func, site, cost.scope, marker, instruction)?;
            if access.write || access.width != if lane + 1 == count { 4 } else { 1 } {
                return Err(invalid("composed dense lookup changed its issued access geometry"));
            }
            access.group_parent = cost.group_parent;
            effects.push(access.observe(context));
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn narrow_composed_reads(
        context: &mut Context, effects: &mut [Self], site: u32, reads: &[ir::Inst],
    ) -> Result<(), Error> {
        for (lane, &instruction) in reads.iter().enumerate() {
            let effect = effects.iter_mut().find(|effect| effect.anchor.instruction == instruction)
                .ok_or_else(|| invalid("narrowed composed read lacks a certified source"))?;
            let original = effect.anchor;
            let mut selected = PhaseAccessAnchor::grouped(&context.func, site, original.scope, 232 + lane, instruction)?;
            if original.write || original.width != 8 || selected.write || selected.width != 4 {
                return Err(invalid("composed read narrowing changed its exact word range"));
            }
            selected.group_parent = original.group_parent;
            *effect = selected.observe(context);
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn seeded_previous(
        context: &mut Context,
        effects: &mut [Self],
        site: u32,
        seed: crate::native_artifact::program::codegen::append_run::SeededRead,
    ) -> Result<(), Error> {
        let effect = effects.iter_mut().find(|effect| effect.anchor.instruction == seed.original)
            .ok_or_else(|| invalid("entry previous word lacks its certified recurring read"))?;
        let original = effect.anchor;
        let mut selected = PhaseAccessAnchor::grouped(&context.func, site, original.scope, 240, seed.load)?;
        if original.write || selected.write || selected.width != original.width
            || context.func.layout.inst_block(seed.original).is_some()
        {
            return Err(invalid("previous-word forwarding changed the certified element width"));
        }
        selected.group_parent = original.group_parent;
        *effect = selected.observe(context);
        let length = context.observe_operand(seed.compare, 0, seed.length);
        effect.seed_guard = Some(SeedGuard { branch: seed.guard, length });
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn defaulted_reads(
        context: &mut Context, effects: &mut Vec<Self>, sites: &LoopSites,
        replacements: &[(ir::Inst, ir::Inst)],
    ) -> Result<(), Error> {
        let mut bound = BTreeSet::new();
        for &(old, replacement) in replacements {
            let index = effects.iter().position(|effect| effect.anchor.instruction == old)
                .ok_or_else(|| invalid("defaulted load has no exact certified source read"))?;
            let source = effects[index].anchor;
            let site = production_marks::phase_access_site(source.marker)
                .ok_or_else(|| invalid("defaulted load lost its source identity"))?;
            let mut selected = PhaseAccessAnchor::grouped(
                &context.func, site, source.scope, 0, replacement,
            )?;
            if source.write || selected.write || source.width != selected.width {
                return Err(invalid("defaulted load changed its certified access geometry"));
            }
            if old == replacement {
                selected.marker = source.marker;
                effects[index] = selected.observe(context);
            } else if bound.insert(replacement) {
                // The rewrite proved both the immutable current view and
                // the guarded zero cell. Selection may duplicate this exact
                // load, so keep the identity of each retained copy.
                selected.group_parent = source.scope.and_then(|scope| sites.production_parent(scope));
                let mut effect = selected.observe(context);
                effect.moved_from = Some(site);
                context.observe_movable_load(replacement);
                effects.push(effect);
            }
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn repair_scheduled_halfwords(
        context: &mut Context, effects: &mut [Self], [load, store]: [ir::Inst; 2],
    ) -> Result<(), Error> {
        for effect in effects {
            let at = effect.anchor.instruction;
            let (address, value, flags, offset) = match context.func.dfg.insts[at] {
                InstructionData::Load { opcode: Opcode::Uload16, arg, flags, offset }
                    if at == load && !effect.anchor.write => (arg, None, flags, offset),
                InstructionData::Store { opcode: Opcode::Store, args: [value, address], flags, offset }
                    if at == store && effect.anchor.write && context.func.dfg.value_type(value) == types::I16 =>
                        (address, Some(value), flags, offset),
                _ if at != load && at != store => continue,
                _ => return Err(invalid("scheduled halfword changed the source access shape")),
            };
            if effect.anchor.width != 2 {
                return Err(invalid("scheduled halfword lost its two-byte source effect"));
            }
            *effect = PhaseAccessAnchor { address, value, flags, offset: offset.into(), ..effect.anchor }.observe(context);
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn fuse_halfwords(
        context: &mut Context,
        effects: &mut Vec<Self>,
        fusion: crate::native_artifact::program::codegen::cfg_cleanup::packed_halfword_reads::Fusion,
    ) -> Result<(), Error> {
        let [a, b] = fusion.original.map(|original| {
            effects.iter().find(|effect| effect.anchor.instruction == original).map(|effect| effect.anchor)
        });
        let (first, second) = match (a, b) {
            (None, None) => return Ok(()),
            (Some(first), Some(second)) => (first, second),
            _ => return Err(invalid("packed halfwords lack two source effects")),
        };
        if first.width != 2 || second.width != 2
            || first.scope != second.scope || first.write != second.write
        {
            return Err(invalid("packed halfwords changed their original scope or width"));
        }
        let site = production_marks::phase_access_site(first.marker)
            .ok_or_else(|| invalid("packed halfwords lost their source site"))?;
        let mut anchor = PhaseAccessAnchor::grouped(
            &context.func, site, first.scope, 128 + usize::from(first.write), fusion.fused,
        )?;
        anchor.group_parent = first.group_parent;
        if anchor.width != 4 || anchor.write != first.write {
            return Err(invalid("packed halfword fusion changed its selected effect"));
        }
        if anchor.write {
            anchor.fused_stores = Some([first.marker, second.marker]);
        }
        effects.retain(|effect| !fusion.original.contains(&effect.anchor.instruction));
        effects.push(anchor.observe(context));
        Ok(())
    }

    pub(super) fn fused_stores(&self) -> Option<[u32; 2]> {
        self.anchor.fused_stores
    }

    pub(in crate::native_artifact::program::compact) fn is_byte_effect(
        &self, scope: u32, instruction: ir::Inst, write: bool,
    ) -> bool {
        self.anchor.scope == Some(scope) && self.anchor.instruction == instruction
            && self.anchor.width == 1 && self.anchor.write == write
    }

    // The existing checked ordinal establishes a nonempty current matrix.
    // Its layout has length = rows * columns, so the retained division by
    // these exact rows is defined even on the general matrix-order branch.
    pub(super) fn division(&self, context: &Context) -> Result<Option<ir::Inst>, Error> {
        let Some((at, operands)) = self.division else {
            return Ok(None);
        };
        let f = &context.func;
        if f.layout.inst_block(at).is_none() {
            return Ok(None);
        }
        let same = |index, value| {
            context
                .observed_value(index)
                .is_some_and(|expected| f.dfg.try_resolve_aliases(value) == Some(expected))
        };
        if !matches!(f.dfg.insts[at], InstructionData::Binary { opcode: Opcode::Udiv, args: [ordinal, rows] }
            if f.dfg.ctrl_typevar(at) == types::I64 && same(operands[0], ordinal) && same(operands[1], rows))
        {
            return Err(invalid(
                "selected numeric matrix division changed its current ordinal or rows",
            ));
        }
        Ok(Some(at))
    }

    pub(super) fn selected_scope(&self, natural_scope: Option<u32>) -> Result<Option<u32>, Error> {
        let Some(parent) = self.anchor.group_parent else { return Ok(self.anchor.scope) };
        let scope = natural_scope.or(parent);
        if scope != self.anchor.scope && scope != parent {
            return Err(invalid("selected phase memory moved outside its certified activation"));
        }
        Ok(scope)
    }

    pub(super) fn bind_selected(&self, context: &Context) -> Result<Vec<(ir::Inst, u32)>, Error> {
        let Some(source) = self.moved_from else {
            return self.bind(context).map(|effect| effect.into_iter().map(|(inst, marker, _)| (inst, marker)).collect());
        };
        let f = &context.func;
        context.observed_load_instances(self.anchor.instruction).enumerate().map(|(lane, (inst, address))| {
            let InstructionData::Load { opcode: Opcode::Load, arg, flags, offset } = f.dfg.insts[inst] else {
                return Err(invalid("rematerialized phase access is not its issued load"));
            };
            if f.dfg.try_resolve_aliases(arg) != f.dfg.try_resolve_aliases(address)
                || flags != self.anchor.flags || i32::from(offset) != self.anchor.offset
                || f.dfg.ctrl_typevar(inst).bytes() != u32::from(self.anchor.width)
            {
                return Err(invalid("rematerialized phase load changed its current address or layout"));
            }
            let marker = production_marks::movable_access(source, lane)
                .ok_or_else(|| invalid("rematerialized phase load exceeds its source identity range"))?;
            Ok((inst, marker))
        }).collect()
    }

    fn bind(
        &self,
        context: &Context,
    ) -> Result<Option<(ir::Inst, u32, Option<u32>)>, Error> {
        let f = &context.func;
        let at = self.anchor.instruction;
        if context.was_pruned_unreachable(at) {
            return Ok(None);
        }
        let missing = || {
            if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                eprintln!("compact-stage: phase effect {:#x} expects width {}, offset {}, flags {:?}, address {:?}, value {:?}; selected {:?}: {}, forwarded={}",
                    self.anchor.marker, self.anchor.width, self.anchor.offset, self.anchor.flags,
                    context.observed_value(self.address), self.value.and_then(|value| context.observed_value(value)),
                    f.layout.inst_block(at), f.dfg.display_inst(at), context.was_load_forwarded(at));
                let name = format!("phase-effect-{:08x}.clif", self.anchor.marker);
                let _ = std::fs::write(std::path::PathBuf::from(dir).join(name), f.to_string());
            }
            invalid("selected numeric phase changed its current row access")
        };
        if !self.anchor.write
            && context.was_load_forwarded(at)
            && matches!(f.dfg.inst_args(at), [address]
                if context.observed_value(self.address).is_some_and(|expected| f.dfg.try_resolve_aliases(*address) == Some(expected)))
        {
            return Ok(None);
        }
        if f.layout.inst_block(at).is_none() {
            return Err(missing());
        }
        if self.seed_guard.is_some_and(|guard| !guard.admits(context, at)) {
            return Err(invalid("selected previous-word seed lost its current nonempty guard"));
        }
        let (width, flags, offset) = match f.dfg.insts[at] {
            InstructionData::Load {
                opcode,
                flags,
                offset,
                ..
            } if !self.anchor.write => {
                let width = match opcode {
                    Opcode::Load => f.dfg.ctrl_typevar(at).bytes(),
                    Opcode::Uload8 => 1,
                    Opcode::Uload16 => 2,
                    Opcode::Uload32 => 4,
                    _ => return Err(missing()),
                };
                (width, flags, offset)
            }
            InstructionData::Store {
                opcode,
                flags,
                offset,
                ..
            } if self.anchor.write => {
                let width = match opcode {
                    Opcode::Store => f.dfg.ctrl_typevar(at).bytes(),
                    Opcode::Istore8 => 1,
                    Opcode::Istore16 => 2,
                    Opcode::Istore32 => 4,
                    _ => return Err(missing()),
                };
                (width, flags, offset)
            }
            _ => return Err(missing()),
        };
        let args = f.dfg.inst_args(at);
        let address = args[usize::from(self.anchor.write)];
        let delta = i64::from(i32::from(offset)) - i64::from(self.anchor.offset);
        let same_address = if delta == 0 {
            context.observed_value(self.address)
                .is_some_and(|known| f.dfg.try_resolve_aliases(address) == Some(known))
        } else {
            delta.unsigned_abs() == u64::from(self.anchor.width)
                && self.indexed_address.as_ref().is_some_and(|formula| {
                    formula.matches_displaced_address(context, address, delta)
                })
        };
        if width != u32::from(self.anchor.width)
            || flags != self.anchor.flags
            || f.dfg.value_type(address) != types::I64
            || !same_address
            || self.value.is_some_and(|value| {
                context.observed_value(value) != f.dfg.try_resolve_aliases(args[0])
            })
        {
            return Err(missing());
        }
        Ok(Some((at, self.anchor.marker, self.anchor.scope)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn grouped_collection_preserves_both_rows_and_the_current_vector_across_compaction() {
        let mut context = Context::new();
        context.func.signature.params.extend([AbiParam::new(types::I64); 2]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [src, dst]: [_; 2] = b.block_params(entry).try_into().unwrap();
        let v = b.ins().load(types::I16X8, MemFlags::new(), src, 48);
        let load = b.func.dfg.value_def(v).unwrap_inst();
        let threshold = b.ins().iconst(types::I16, 123);
        let threshold = b.ins().splat(types::I16X8, threshold);
        let out = b.ins().usub_sat(v, threshold);
        let store = b.ins().store(MemFlags::new(), out, dst, 48);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let input = PhaseAccessAnchor::collection_group(11, 4, 3, load, src, None).unwrap()
            .before_collection_compaction(&context.func).unwrap();
        let output = PhaseAccessAnchor::collection_group(17, 4, 3, store, dst, Some(out)).unwrap()
            .before_collection_compaction(&context.func).unwrap();
        context.func.dfg.compact_values();
        let input = input.observe(&mut context).unwrap();
        let output = output.observe(&mut context).unwrap();
        context.flowgraph();
        assert_eq!(input.bind_selected(&context).unwrap(), [(load, production_marks::grouped_access(11, 3).unwrap())]);
        assert_eq!(output.bind_selected(&context).unwrap(), [(store, production_marks::grouped_access(17, 3).unwrap())]);
        let [src, dst]: [_; 2] = context.func.dfg.block_params(entry).try_into().unwrap();
        let v = context.func.dfg.inst_results(load)[0];
        let out = context.func.dfg.inst_args(store)[0];
        for (address, value, offset) in [(src, out, 48), (dst, out, 32), (dst, v, 48)] {
            context.func.dfg.replace(store).store(MemFlags::new(), value, address, offset);
            assert!(output.bind_selected(&context).is_err());
        }
        for (address, offset) in [(dst, 48), (src, 64)] {
            context.func.dfg.replace(load).load(types::I16X8, MemFlags::new(), address, offset);
            assert!(input.bind_selected(&context).is_err());
        }
    }

    #[test]
    fn displaced_phase_store_keeps_the_original_byte_address_and_value() {
        let mut context = Context::new();
        context.func.signature.params.extend([AbiParam::new(types::I64); 4]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [row, cursor, word, other]: [_; 4] = b.block_params(entry).try_into().unwrap();
        let index = b.ins().band_imm(cursor, 65535);
        let next = b.ins().iadd_imm(index, 2);
        let bytes = b.ins().imul_imm(next, 2);
        let original = b.ins().iadd(row, bytes);
        let first = b.ins().iadd_imm(row, 2);
        let scaled = b.ins().ishl_imm(index, 1);
        let adjacent = b.ins().iadd(first, scaled);
        let wrong_row = b.ins().iadd(other, scaled);
        let value = b.ins().ireduce(types::I16, word);
        let stale = b.ins().ireduce(types::I16, cursor);
        let at = b.ins().store(MemFlags::new(), value, original, 0);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let access = PhaseAccessAnchor {
            instruction: at, marker: production_marks::phase_access(11, true).unwrap(),
            address: original, value: Some(value), division: None, scope: Some(4),
            width: 2, write: true, flags: MemFlags::new(), offset: 0,
            group_parent: None, fused_stores: None,
        }.observe(&mut context);
        context.flowgraph();
        assert!(access.bind_selected(&context).is_ok());
        for (address, stored, offset, valid) in [
            (adjacent, value, 2, true), (wrong_row, value, 2, false),
            (original, value, 2, false), (adjacent, value, -2, false),
            (adjacent, stale, 2, false), (adjacent, value, 4, false),
        ] {
            context.func.dfg.replace(at).store(MemFlags::new(), stored, address, offset);
            assert_eq!(access.bind_selected(&context).is_ok(), valid);
        }
    }
}
