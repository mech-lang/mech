//! Bind a complete row concatenation to the selected ABI, backing and copies.

use super::super::{
    nested_table::PhaseInitialization,
    production_entry::{Join, RowFact},
    production_marks::{self, AllocationOwner, Role},
    production_operands::{CopySpan, Operand},
    production_spans::{OwnerTransfer, SourceSpan},
    production_terminal::{Marks, SelectedTerminal},
    production_values::RetirementLoad,
};
use super::production::{Effect, Helper, Initialization, MemoryEffect, MemorySite, Operation};
use super::{Error, FunctionFacts, MemoryFact, invalid};
use crate::native_artifact::{CompactPortKind, compact_runtime::{View, invocation_abi::BYTE_PAIR_CAPACITY_OFFSET}};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op, WorkDag};
use cranelift_codegen::ir::{MemFlags, Opcode, types};
use cranelift_module::{FuncId, Linkage, ModuleDeclarations};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Ledger {
    pub effects: BTreeMap<Operation, Effect>,
    pub memory: BTreeMap<MemorySite, MemoryEffect>,
    pub fused_phase_stores: BTreeMap<MemorySite, u8>,
    pub copies: super::production::CopyBindings,
    pub terminal_writes: super::production::TerminalWrites,
    pub forwarded_owner_loads: Vec<u32>,
    pub exit_reads: Vec<(u32, u32, Option<u32>)>,
}

/// Exit corridors can lie outside the selected natural loop, even when the
/// source statement is part of its terminal visit. Charge the retained
/// operation once on that corridor, after validating the ancestry.
fn effect_scope(
    facts: &FunctionFacts, parents: &BTreeMap<u32, Option<u32>>,
    expected: Option<u32>, physical: Option<u32>,
) -> Result<Option<u32>, Error> {
    let selected = if let Some(physical) = physical {
        Some(facts.source_scope(physical))
    } else if let Some(root) = facts.cycles.iter().find(|cycle| cycle.parent.is_none()) {
        parents.get(&facts.source_scope(root.id)).copied()
            .ok_or_else(|| invalid("selected effect has no enclosing activation"))?
    } else {
        // An acyclic outlined body inherits the call's validated source scope.
        expected
    };
    let mut scope = expected;
    while selected != scope {
        scope = scope.and_then(|inner| parents.get(&inner).copied())
            .ok_or_else(|| invalid("selected effect left its source scope ancestry"))?;
    }
    Ok(selected)
}

fn selected_call_scope(
    facts: &FunctionFacts, parents: &BTreeMap<u32, Option<u32>>,
    source: Option<u32>, marker: u32,
) -> Result<Option<u32>, Error> {
    let mut blocks = facts.blocks.iter()
        .filter(|block| block.calls.iter().any(|call| call.source == marker));
    let block = blocks.next().ok_or_else(|| invalid("selected effect lost its call block"))?;
    if blocks.next().is_some() {
        return Err(invalid("selected effect retained more than one call block"));
    }
    effect_scope(facts, parents, source, block.scope)
}

fn call(
    f: &FunctionFacts,
    role: Role,
    ordinal: usize,
) -> Result<(FuncId, &[Option<Operand>]), Error> {
    let Some([(callee, args)]) = f
        .production
        .calls
        .get(&role.marker(ordinal))
        .map(Vec::as_slice)
    else {
        return Err(invalid("production effect lacks a unique selected call"));
    };
    Ok((*callee, args))
}

fn equal_arguments(actual: &[Option<Operand>], expected: &[Operand]) -> bool {
    actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(actual, expected)| actual.as_ref() == Some(expected))
}

fn read(role: Role, ordinal: usize) -> Operand {
    Operand::Read(role.marker(ordinal))
}

fn memory_site(role: Role, ordinal: usize) -> MemorySite {
    MemorySite {
        scope: None,
        marker: role.marker(ordinal),
    }
}

pub(super) fn verify_publication_packet(facts: &FunctionFacts) -> Result<(), Error> {
    let mut written = [false; 6];
    for access in facts.memory.values().flatten() {
        let Some(lane) = (0..written.len()).find(|&lane| access.marker == Role::Publish.marker(lane)) else {
            continue;
        };
        if access.shape.opcode != Opcode::Store
            || access.shape.value_type != types::I64
            || access.shape.offset != (lane * 8) as i32
            || access.shape.flags != MemFlags::new()
            || access.address != Some(Operand::Parameter(2))
            || std::mem::replace(&mut written[lane], true)
        {
            return Err(invalid("selected publication store changes its public packet lane"));
        }
    }
    if written.into_iter().all(|lane| lane) {
        Ok(())
    } else {
        Err(invalid("selected publication packet is incomplete"))
    }
}

fn view_packet(slots: &BTreeMap<cranelift_codegen::ir::StackSlot, (u32, u8)>, slot: cranelift_codegen::ir::StackSlot) -> bool {
    slots.get(&slot).is_some_and(|&(bytes, alignment)| {
        bytes as usize >= size_of::<View>() && u32::from(alignment) >= align_of::<View>().ilog2()
    })
}

fn count_operand(dag: &WorkDag, extent: Expr) -> Option<Operand> {
    fn derive(records: &[[u64; 3]], [op, left, right]: [u64; 3], depth: u8) -> Option<Operand> {
        let remaining = depth.checked_sub(1)?;
        let args = || {
            let operand = |index| derive(records, *records.get(index)?, remaining);
            Some((operand(usize::try_from(left).ok()?)?, operand(usize::try_from(right).ok()?)?))
        };
        match op {
            op if op == Op::Constant as u64 => Some(Operand::Constant(i64::try_from(left).ok()?)),
            op if op == Op::RowLength as u64 && left < 2 && right == CompactPortKind::U8 as u64 => {
                Some(read(Role::LoanLoad, (left as usize) * 6 + 1))
            }
            op if op == Op::Add as u64 => { let (a, b) = args()?; Some(Operand::add(a, b)) }
            op if op == Op::Multiply as u64 => { let (a, b) = args()?; Some(Operand::product(a, b)) }
            op if op == Op::Minimum as u64 => { let (a, b) = args()?; Some(Operand::minimum(a, b)) }
            op if op == Op::FloorDivide as u64 && right.is_power_of_two() => {
                let value = derive(records, *records.get(usize::try_from(left).ok()?)?, remaining)?;
                Some(Operand::shift_right(value, i64::from(right.trailing_zeros())))
            }
            _ => None,
        }
    }
    derive(dag.records(), dag.record(extent), 12)
}

fn allocation_layout(
    helper: Helper,
    args: &[Option<Operand>],
    capacity: &Operand,
    width: u8,
    initialize: bool,
    slots: &BTreeMap<cranelift_codegen::ir::StackSlot, (u32, u8)>,
) -> bool {
    use Operand::{Constant, LocalAddress, Parameter};
    let [Some(Parameter(0)), Some(actual), Some(Constant(stride)), Some(Constant(align)), Some(Constant(zeroed)), result @ ..] = args else {
        return false;
    };
    actual == capacity
        && *stride == i64::from(width)
        && *align == i64::from(width)
        && *zeroed == i64::from(initialize)
        && match helper {
            Helper::Allocate => match result {
                [Some(LocalAddress(slot, 0))] => view_packet(slots, *slot),
                _ => false,
            },
            Helper::AllocateBacking => result.is_empty(),
            _ => false,
        }
}

impl Ledger {
    pub(super) fn append_span(
        &mut self,
        facts: &FunctionFacts,
        entry: FuncId,
        declarations: &ModuleDeclarations,
        parents: &BTreeMap<u32, Option<u32>>,
        source: &SourceSpan,
    ) -> Result<(), Error> {
        let marker = production_marks::span_copy(source.site)
            .ok_or_else(|| invalid("append span has no selected identity"))?.bits();
        let (width, actual) = facts.production.spans.get(&marker)
            .filter(|(width, _)| *width == source.width)
            .ok_or_else(|| invalid("selected append is missing the certified copy operands"))?;
        let Some([(callee, _)]) = facts.production.calls.get(&marker).map(Vec::as_slice) else {
            return Err(invalid("selected append span has no unique native copy"));
        };
        let helper = match declarations.get_function_decl(*callee).name.as_deref() {
            Some("memcpy") => Helper::Memcpy,
            Some("memmove") => Helper::Memmove,
            _ => return Err(invalid("selected append span changed its copy helper")),
        };
        let scope = selected_call_scope(facts, parents, source.scope, marker)?;
        let op = Operation { scope, marker, helper };
        let effect = Effect {
            width: *width, consume: false, max_per_visit: 1,
            copied_bytes: source.maximum_bytes, initialized_bytes: None,
        };
        if self.effects.insert(op, effect).is_some() {
            return Err(invalid("duplicate production span effect"));
        }
        self.copies.insert((entry, op), actual.clone());
        Ok(())
    }

    pub(super) fn writable(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
        parents: &BTreeMap<u32, Option<u32>>,
        site: u32,
        scope: Option<u32>,
        width: u8,
        copied: Expr,
    ) -> Result<(), Error> {
        let writable = production_marks::span_writable(site)
            .ok_or_else(|| invalid("writable helper has no source effect identity"))?.bits();
        if !facts.production.pruned_writables.contains(&writable) {
            let &(helper, actual_width, consume) = facts.production.span_writables.get(&writable)
                .filter(|(_, actual_width, _)| *actual_width == width)
                .ok_or_else(|| invalid("selected mutation lacks its current writable owner"))?;
            let Some([(callee, _)]) = facts.production.calls.get(&writable).map(Vec::as_slice) else {
                return Err(invalid("selected writable has no unique native acquisition"));
            };
            let expected = match helper {
                Helper::Writable => "mech_compact_writable",
                Helper::WritableScalar => "mech_compact_writable_scalar",
                Helper::WritableScalarBacking => "mech_compact_writable_scalar_backing",
                _ => return Err(invalid("selected mutation changed its writable ABI")),
            };
            let decl = declarations.get_function_decl(*callee);
            if let Some(&mode) = facts.production.shared_writables.get(&writable) {
                let shared = definitions.get(callee).and_then(|result| result.as_ref().ok())
                    .and_then(|body| body.production.register_backing);
                if decl.linkage != Linkage::Local || shared != Some(mode) {
                    return Err(invalid("selected mutation has an uncertified shared writable helper"));
                }
            } else if decl.name.as_deref() != Some(expected) {
                return Err(invalid("selected mutation changed its writable helper"));
            }
            let scope = selected_call_scope(facts, parents, scope, writable)?;
            let operation = Operation { scope, marker: writable, helper };
            let effect = Effect {
                width: actual_width, consume, max_per_visit: 1,
                copied_bytes: copied, initialized_bytes: None,
            };
            if self.effects.insert(operation, effect).is_some() {
                return Err(invalid("duplicate production writable effect"));
            }
        }
        let unique = production_marks::span_uniqueness(cranelift_codegen::ir::SourceLoc::new(writable))
            .ok_or_else(|| invalid("writable uniqueness has no source identity"))?.bits();
        if facts.production.span_unique_reads.contains(&unique) {
            self.owner_memory(facts, parents, scope, unique)?;
        }
        Ok(())
    }

    pub(super) fn scalar_writes(
        &mut self, facts: &FunctionFacts, parents: &BTreeMap<u32, Option<u32>>,
        site: u32, scope: Option<u32>,
    ) -> Result<(), Error> {
        for &marker in &facts.production.scalar_stores[&site] {
            self.owner_memory(facts, parents, scope, marker)?;
        }
        Ok(())
    }

    pub(super) fn append_owner_move(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        parents: &BTreeMap<u32, Option<u32>>,
        site: u32,
        scope: Option<u32>,
        transfer: OwnerTransfer,
        zero: Expr,
    ) -> Result<(), Error> {
        let [load_new, store_new, load_old, store_old, free] = production_marks::span_owner(site)
            .ok_or_else(|| invalid("source append owner effect exceeds its marker range"))?
            .map(|location| location.bits());
        if transfer.retain {
            self.owner_memory(facts, parents, scope, load_new)?;
            self.owner_memory(facts, parents, scope, store_new)?;
        }
        if let Some(helper) = transfer.release {
            self.retirement(facts, declarations, parents, scope, [load_old, store_old, free], helper, zero)?;
        }
        Ok(())
    }

    pub(super) fn last_use_retirements(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        parents: &BTreeMap<u32, Option<u32>>,
        zero: Expr,
    ) -> Result<(), Error> {
        for (&id, &(scope, effect)) in &facts.production.retirements {
            let [load, store, call] = production_marks::retirement(id)
                .ok_or_else(|| invalid("source retirement identity exceeds the production range"))?
                .map(|location| location.bits());
            for (retained, marker) in effect.memory.into_iter().zip([load, store]) {
                if retained {
                    self.owner_memory(facts, parents, scope, marker)?;
                }
            }
            if let Some(helper) = effect.release {
                let selected = selected_call_scope(facts, parents, scope, call)?;
                self.release_call(facts, declarations, selected, call, helper, zero)?;
            }
        }
        Ok(())
    }

    pub(super) fn owner_memory(
        &mut self, facts: &FunctionFacts, parents: &BTreeMap<u32, Option<u32>>,
        scope: Option<u32>, marker: u32,
    ) -> Result<(), Error> {
        let mut positions = facts.memory.iter().filter(|(_, accesses)| accesses.iter().any(|access| access.marker == marker));
        let (&at, _) = positions.next().ok_or_else(|| invalid("owner update lost its selected access block"))?;
        if positions.next().is_some() {
            return Err(invalid("owner update retained more than one access block"));
        }
        let selected = effect_scope(facts, parents, scope, facts.blocks[at].scope)?;
        self.memory_access(facts, selected, marker)
    }

    fn retirement(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        parents: &BTreeMap<u32, Option<u32>>,
        scope: Option<u32>,
        [load, store, free]: [u32; 3],
        helper: Helper,
        zero: Expr,
    ) -> Result<(), Error> {
        if helper == Helper::Free {
            self.owner_memory(facts, parents, scope, load)?;
            self.owner_memory(facts, parents, scope, store)?;
        } else if facts.memory.values().flatten().any(|access| [load, store].contains(&access.marker)) {
            return Err(invalid("shared retirement retained an inline owner effect"));
        }
        let selected = selected_call_scope(facts, parents, scope, free)?;
        self.release_call(facts, declarations, selected, free, helper, zero)
    }

    fn release_call(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        scope: Option<u32>,
        free: u32,
        helper: Helper,
        zero: Expr,
    ) -> Result<(), Error> {
        let Some([(callee, _)]) = facts.production.calls.get(&free).map(Vec::as_slice) else {
            return Err(invalid("selected retirement has no unique owner release"));
        };
        let name = match helper {
            Helper::Free => "mech_compact_free",
            Helper::ReleaseOwner => "mech_compact_release_owner",
            Helper::ReleaseNullable => "mech_compact_release_nullable",
            Helper::ReleaseTwo => "mech_compact_release_two",
            Helper::ReleaseThree => "mech_compact_release_three",
            Helper::ReleaseFour => "mech_compact_release_four",
            _ => return Err(invalid("selected retirement has an unsupported helper")),
        };
        if declarations.get_function_decl(*callee).name.as_deref() != Some(name) {
            return Err(invalid("selected retirement changed its helper"));
        }
        let op = Operation { scope, marker: free, helper };
        let effect = Effect { width: 0, consume: false, max_per_visit: 1, copied_bytes: zero, initialized_bytes: None };
        if self.effects.insert(op, effect).is_some() {
            return Err(invalid("duplicate production owner release"));
        }
        Ok(())
    }

    pub(super) fn memory_access(&mut self, facts: &FunctionFacts, scope: Option<u32>, marker: u32) -> Result<(), Error> {
        let mut accesses = facts.memory.values().flatten().filter(|access| access.marker == marker);
        let fact = accesses.next().ok_or_else(|| invalid("selected source operation lost a memory effect"))?;
        let site = MemorySite { scope, marker };
        let effect = MemoryEffect { shape: fact.shape, max_per_visit: 1 };
        if accesses.next().is_some() || self.memory.insert(site, effect).is_some() {
            eprintln!("compact-stage: duplicate source memory marker {marker:#x} in scope {scope:?}");
            return Err(invalid("selected source operation duplicated a memory effect"));
        }
        Ok(())
    }

    pub(super) fn zero_collection(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        collection: u32,
        site: u32,
        scope: Option<u32>,
        row: RowFact,
        phase: Option<&PhaseInitialization>,
        dag: &mut WorkDag,
    ) -> Result<bool, Error> {
        let marker = production_marks::allocation(site)
            .ok_or_else(|| invalid("source collection marker outside production range"))?.bits();
        if !facts.production.calls.contains_key(&marker) {
            return Ok(false);
        }
        let width = row.kind.element_bytes().and_then(|width| u8::try_from(width).ok())
            .filter(|width| matches!(width, 1 | 2 | 4 | 8))
            .ok_or_else(|| invalid("selected collection has unsupported element width"))?;
        let (capacity, initialization) = if let Some(phase) = phase {
            let capacity = facts.production.allocation_counts.get(&marker).cloned()
                .ok_or_else(|| invalid("selected phase collection lacks its current count"))?;
            if scope != Some(phase.scope)
                || phase.elements.iter().copied().min() != Some(row.extent.minimum)
                || phase.elements.iter().copied().max() != dag.constant_value(row.extent.upper)
            {
                return Err(invalid("selected collection changed its source phase domain"));
            }
            let total = phase.elements.iter().try_fold(0_u64, |sum, &n| sum.checked_add(n))
                .and_then(|elements| elements.checked_mul(u64::from(width)))
                .ok_or_else(|| invalid("selected phase collection initialized size overflows"))?;
            (capacity, Initialization::Phase {
                scope: phase.scope,
                collection,
                phases: phase.elements.len() as u64,
                bytes: dag.constant(total),
            })
        } else {
            // The counted zero-row lowerer uses the same current range
            // count for allocation and publication. Selection also checks
            // that exact count when a source extent uses internal scalars
            // that cannot be expressed in terms of the public packet.
            let capacity = row.extent.exact.and_then(|extent| count_operand(dag, extent))
                .or_else(|| facts.production.allocation_counts.get(&marker).cloned())
                .ok_or_else(|| invalid("selected zero row lacks its current initialized count"))?;
            let stride = dag.constant(u64::from(width));
            let bytes = dag.binary(Op::Multiply, row.extent.upper, stride)
                .ok_or_else(|| invalid("selected collection initialized size overflows"))?;
            (capacity, Initialization::PerVisit(bytes))
        };
        let zero = dag.constant(0);
        self.allocation(facts, declarations, marker, scope, capacity, width, zero, Some(initialization))?;
        Ok(true)
    }

    pub(super) fn terminal(
        &mut self,
        facts: &FunctionFacts,
        entry: FuncId,
        terminal: &SelectedTerminal,
        dag: &mut WorkDag,
    ) -> Result<(), Error> {
        for (index, route) in terminal.routes().iter().enumerate() {
            let prefix = dag.row_length(route.prefix, CompactPortKind::U8)
                .ok_or_else(|| invalid("terminal append lacks the public prefix"))?;
            let copied_bytes = if let Some(port) = route.span {
                let length = dag.row_length(port, CompactPortKind::U8)
                    .ok_or_else(|| invalid("terminal append lacks the public payload"))?;
                let high = dag.constant(route.range.1);
                let bounded = dag.binary(Op::Minimum, length, high)
                    .ok_or_else(|| invalid("terminal payload bound is outside work arithmetic"))?;
                dag.binary(Op::Add, prefix, bounded)
                    .ok_or_else(|| invalid("terminal copy bound is outside work arithmetic"))?
            } else {
                prefix
            };
            let operation = Operation {
                scope: None, marker: Marks::new(index).call().bits(), helper: Helper::FinishByteAppends,
            };
            self.effects.insert(operation, Effect {
                width: 1, consume: false, max_per_visit: 1, copied_bytes, initialized_bytes: None,
            });
            self.terminal_writes.insert((entry, operation), route.packed);
        }
        for access in facts.memory.values().flatten() {
            let offset = (0..terminal.routes().len()).find_map(|route| {
                (0..12).find(|&lane| access.marker == Marks::new(route).load(lane).bits())
                    .map(|lane| (lane * 8) as i32)
            }).ok_or_else(|| invalid("unrecognized selected terminal memory effect"))?;
            self.memory(access, Operand::Parameter(1), offset, MemFlags::new(), None)?;
        }
        Ok(())
    }

    pub(super) fn empty_allocation(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        scope: Option<u32>,
        row: RowFact,
        dag: &WorkDag,
        zero: Expr,
        observed_request: bool,
    ) -> Result<(), Error> {
        let marker = production_marks::allocation(row.row.at)
            .ok_or_else(|| invalid("source allocation marker outside production range"))?
            .bits();
        let width = row.kind.element_bytes()
            .and_then(|width| u8::try_from(width).ok())
            .filter(|width| matches!(width, 1 | 2 | 4 | 8))
            .ok_or_else(|| invalid("empty source allocation has unsupported element width"))?;
        let bound = row.extent.reservation
            .ok_or_else(|| invalid("empty source allocation lacks a checked capacity request"))?;
        let capacity = if observed_request {
            // The allocation observer checked the exact capacity word
            // across compaction and selection at this call. A reservation
            // bound alone cannot identify the selected argument.
            facts.production.allocation_counts.get(&marker).cloned()
                .ok_or_else(|| invalid("empty allocation lost its selected capacity word"))?
        } else {
            count_operand(dag, bound)
                .ok_or_else(|| invalid("empty source allocation lacks an exact capacity operand"))?
        };
        if row.extent.minimum != 0 || row.extent.exact != Some(zero) {
            return Err(invalid("source allocation does not start with zero initialized elements"));
        }
        self.allocation(facts, declarations, marker, scope, capacity, width, zero, None)
    }

    fn allocation(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        marker: u32,
        scope: Option<u32>,
        capacity: Operand,
        width: u8,
        zero: Expr,
        initialized_bytes: Option<Initialization>,
    ) -> Result<(), Error> {
        let Some([(callee, args)]) = facts.production.calls.get(&marker).map(Vec::as_slice) else {
            return Err(invalid("source allocation lacks a unique selected helper"));
        };
        let helper = match declarations.get_function_decl(*callee).name.as_deref() {
            Some("mech_compact_allocate") => Helper::Allocate,
            Some("mech_compact_allocate_backing") => Helper::AllocateBacking,
            _ => return Err(invalid("source allocation changed its selected helper")),
        };
        if !allocation_layout(helper, args, &capacity, width, initialized_bytes.is_some(), &facts.production.stack_slots) {
            eprintln!(
                "compact-stage: selected {helper:?} at {marker:#x}, scope {scope:?}: expected capacity {capacity:?}, width {width}, initialized {}, selected operands {args:?}",
                initialized_bytes.is_some(),
            );
            return Err(invalid("selected allocation changed capacity, width, initialization or packet"));
        }
        let operation = Operation { scope, marker, helper };
        let effect = Effect { width, consume: false, max_per_visit: 1, copied_bytes: zero, initialized_bytes };
        if self.effects.insert(operation, effect).is_some() {
            return Err(invalid("duplicate selected production allocation"));
        }
        self.adopt_allocation(facts, helper, operation, capacity == Operand::Constant(0))
    }

    fn adopt_allocation(&mut self, facts: &FunctionFacts, helper: Helper, allocation: Operation, empty: bool) -> Result<(), Error> {
        let location = cranelift_codegen::ir::SourceLoc::new(allocation.marker);
        let mark = |role: AllocationOwner| role.location(location).map(|location| location.bits())
            .ok_or_else(|| invalid("allocated owner has no source identity"));
        let refs = mark(AllocationOwner::Refcount)?;
        let adopted = mark(AllocationOwner::Adopt)?;
        let read = |marker| facts.memory.values().flatten().find(|access| access.marker == marker);
        let load = read(refs);
        let Some(write) = read(adopted) else {
            return if empty && load.is_none() { Ok(()) } else { Err(invalid("selected allocation lacks its owner adoption")) };
        };
        if !facts.production.guarded_allocation_refs.contains(&adopted)
            || load.is_some() && !facts.production.guarded_allocation_refs.contains(&refs)
        {
            return Err(invalid("selected allocation owner adoption is not guarded"));
        }
        let owner = match helper {
            Helper::AllocateBacking => Operand::Result(allocation.marker, 1),
            Helper::Allocate => {
                let packet = mark(AllocationOwner::Packet)?;
                if !facts.production.allocation_owner_packets.contains(&packet) {
                    return Err(invalid("selected allocation did not produce the adopted owner packet lane"));
                }
                Operand::Read(packet)
            }
            _ => return Err(invalid("owner adoption requires an allocation helper")),
        };
        let updated = if let Some(load) = load {
            self.memory_in(allocation.scope, load, owner.clone(), 0, MemFlags::new(), None)?;
            Operand::add(Operand::Read(refs), Operand::Constant(1))
        } else {
            let previous = facts.production.prior_allocation_counts.get(&adopted).copied()
                .ok_or_else(|| invalid("selected adoption lost its first reference count"))?;
            let next = previous.checked_add(1).ok_or_else(|| invalid("selected allocation reference count overflows"))?;
            self.forwarded_owner_loads.push(refs);
            Operand::Constant(next as i64)
        };
        self.memory_in(allocation.scope, write, owner, 0, MemFlags::new(), Some(updated))
    }

    fn memory(
        &mut self,
        access: &MemoryFact,
        address: Operand,
        offset: i32,
        flags: MemFlags,
        value: Option<Operand>,
    ) -> Result<(), Error> {
        self.memory_in(None, access, address, offset, flags, value)
    }

    fn memory_in(
        &mut self,
        scope: Option<u32>,
        access: &MemoryFact,
        address: Operand,
        offset: i32,
        flags: MemFlags,
        value: Option<Operand>,
    ) -> Result<(), Error> {
        let opcode = if value.is_some() {
            Opcode::Store
        } else {
            Opcode::Load
        };
        if access.address.as_ref() != Some(&address)
            || access.stored != value
            || access.shape.opcode != opcode
            || access.shape.offset != offset
            || access.shape.value_type != types::I64
            || access.shape.bytes != 8
            || access.shape.flags != flags
        {
            eprintln!(
                "checked production memory marker {:08x}: selected {:?} {:?} {:?}; expected {:?} {:?} {:?} {offset} {flags:?}",
                access.marker, access.shape, access.address, access.stored, opcode, address, value,
            );
            return Err(invalid(
                "selected packet or owner access differs from the production row binding",
            ));
        }
        let site = MemorySite {
            scope,
            marker: access.marker,
        };
        let effect = MemoryEffect {
            shape: access.shape,
            max_per_visit: 1,
        };
        if self.memory.insert(site, effect).is_some() {
            return Err(invalid("duplicate selected production memory effect"));
        }
        Ok(())
    }

    fn require_memory(&self, role: Role, ordinals: std::ops::Range<usize>) -> Result<(), Error> {
        if !ordinals
            .into_iter()
            .all(|ordinal| self.memory.contains_key(&memory_site(role, ordinal)))
        {
            return Err(invalid(
                "selected production publication or packet is incomplete",
            ));
        }
        Ok(())
    }

    fn helper(
        &mut self,
        role: Role,
        ordinal: usize,
        helper: Helper,
        width: u8,
        bytes: Expr,
    ) -> Operation {
        let op = Operation {
            scope: None,
            marker: role.marker(ordinal),
            helper,
        };
        self.effects.insert(
            op,
            Effect {
                width,
                consume: false,
                max_per_visit: 1,
                copied_bytes: bytes,
                initialized_bytes: None,
            },
        );
        op
    }

    pub(super) fn adapter(
        &mut self,
        adapter: &FunctionFacts,
        root: FuncId,
        capacity_aware: bool,
    ) -> Result<(), Error> {
        use Operand::{Constant, LocalAddress, Parameter};
        let (callee, args) = call(adapter, Role::AdapterCall, 0)?;
        let [
            Some(Parameter(0)),
            Some(LocalAddress(packet, 0)),
            Some(Parameter(2)),
        ] = args
        else {
            return Err(invalid(
                "selected production adapter does not pass the checked packet",
            ));
        };
        if callee != root {
            return Err(invalid(
                "selected production adapter calls a different root",
            ));
        }
        for access in adapter.memory.values().flatten() {
            let offset = (0..2)
                .find_map(|port| {
                    let base = port as i32 * 24;
                    let capacity = BYTE_PAIR_CAPACITY_OFFSET as i32 + port as i32 * 8;
                    [base + 8, base + 16, capacity]
                        .into_iter()
                        .enumerate()
                        .find_map(|(field, offset)| {
                            (access.marker == Role::AdapterLoad.marker(port * 3 + field)
                                && (field < 2 || capacity_aware))
                                .then_some(offset)
                        })
                })
                .ok_or_else(|| invalid("unrecognized production adapter access"))?;
            self.memory(access, Parameter(1), offset, MemFlags::trusted(), None)?;
        }
        for port in 0..2 {
            let data = read(Role::AdapterLoad, port * 3);
            let length = read(Role::AdapterLoad, port * 3 + 1);
            let cap = if capacity_aware {
                read(Role::AdapterLoad, port * 3 + 2)
            } else {
                length.clone()
            };
            let lanes = [data, length.clone(), cap, Constant(1), length, Constant(0)];
            for (lane, value) in lanes.into_iter().enumerate() {
                let offset = ((port * 6 + lane) * 8) as i32;
                let mut writes = adapter
                    .production
                    .stack_writes
                    .iter()
                    .filter(|(slot, at, _, _)| slot == packet && *at == offset);
                if !matches!(writes.next(), Some((_, _, ty, Some(actual))) if *ty == types::I64 && *actual == value)
                    || writes.next().is_some()
                {
                    return Err(invalid("selected production adapter changed a loan lane"));
                }
            }
        }
        if adapter.production.stack_writes.len() != 12 {
            return Err(invalid(
                "selected production adapter has extra packet writes",
            ));
        }
        Ok(())
    }

    pub(super) fn loan_packet(&mut self, facts: &FunctionFacts) -> Result<(), Error> {
        for access in facts.memory.values().flatten() {
            if let Some(lane) = (0..12).find(|&lane| access.marker == Role::LoanLoad.marker(lane)) {
                self.memory(access, Operand::Parameter(1), (lane * 8) as i32, MemFlags::new(), None)?;
            }
        }
        Ok(())
    }

    pub(super) fn indexed_reads(
        &mut self, facts: &FunctionFacts, parents: &BTreeMap<u32, Option<u32>>,
    ) -> Result<(), Error> {
        for (&position, accesses) in &facts.memory {
            for access in accesses {
                self.indexed_access(facts, parents, position, access)?;
            }
        }
        Ok(())
    }

    fn indexed_access(
        &mut self, facts: &FunctionFacts, parents: &BTreeMap<u32, Option<u32>>,
        position: usize, access: &MemoryFact,
    ) -> Result<(), Error> {
        let scope = if let Some(read) = facts.production.indexed_reads.get(&access.marker) {
            // A final replacement can read the previous element after
            // leaving its loop. Charge the block that performs the read.
            let physical = facts.blocks.get(position)
                .ok_or_else(|| invalid("indexed read lost its selected block"))?.scope;
            let selected = effect_scope(facts, parents, read.scope, physical)?;
            if let Some(source) = read.scope && selected != read.scope {
                self.exit_reads.push((access.marker, source, selected));
            }
            selected
        } else if let Some(pack) = facts.production.packed_reads.get(&access.marker) {
            pack.scope
        } else if let Some(scope) = access.phase_scope {
            scope
        } else {
            return Ok(());
        };
        let site = MemorySite { scope, marker: access.marker };
        let effect = MemoryEffect { shape: access.shape, max_per_visit: 1 };
        if let Some(sources) = facts.production.fused_phase_stores.get(&access.marker) {
            if !access.shape.opcode.can_store() || access.shape.bytes != 4 {
                return Err(invalid("fused halfword write changed its selected geometry"));
            }
            for &marker in sources {
                let key = MemorySite { scope, marker };
                if self.fused_phase_stores.insert(key, 2).is_some_and(|width| width != 2) {
                    return Err(invalid("fused halfword write has inconsistent source geometry"));
                }
            }
        }
        if let Some(existing) = self.memory.get(&site) {
            if existing.shape != effect.shape || existing.max_per_visit != effect.max_per_visit {
                return Err(invalid("outlined variants changed an indexed read effect"));
            }
        } else {
            self.memory.insert(site, effect);
        }
        Ok(())
    }

    pub(super) fn publication_packet(
        &mut self,
        facts: &FunctionFacts,
        declarations: &ModuleDeclarations,
        zero: Expr,
    ) -> Result<(), Error> {
        verify_publication_packet(facts)?;
        if !facts.production.public_values_verified {
            return Err(invalid("selected output lacks its current row words"));
        }
        for access in facts.memory.values().flatten().filter(|access| {
            (0..6).any(|lane| access.marker == Role::Publish.marker(lane))
                || (0..2).any(|event| access.marker == Role::Retain.marker(event))
                || facts.production.public_retirement.is_some()
                    && (0..2).any(|event| access.marker == Role::Release.marker(event))
        }) {
            let site = MemorySite { scope: None, marker: access.marker };
            let effect = MemoryEffect { shape: access.shape, max_per_visit: 1 };
            if self.memory.insert(site, effect).is_some() {
                return Err(invalid("production publication duplicated a packet effect"));
            }
        }
        if let Some(retirement) = facts.production.public_retirement {
            let (helper, name) = match retirement {
                RetirementLoad::Selected => {
                    self.require_memory(Role::Release, 0..2)?;
                    (Helper::Free, "mech_compact_free")
                }
                RetirementLoad::Forwarded => {
                    self.require_memory(Role::Release, 1..2)?;
                    if self.memory.contains_key(&memory_site(Role::Release, 0)) {
                        return Err(invalid("forwarded publication retirement has an extra load"));
                    }
                    self.forwarded_owner_loads.push(Role::Release.marker(0));
                    (Helper::Free, "mech_compact_free")
                }
                RetirementLoad::Outlined(helper @ Helper::ReleaseOwner) => (helper, "mech_compact_release_owner"),
                RetirementLoad::Outlined(helper @ Helper::ReleaseNullable) => (helper, "mech_compact_release_nullable"),
                RetirementLoad::Outlined(_) => return Err(invalid("unsupported outlined publication release")),
            };
            let (callee, _) = call(facts, Role::Release, 2)?;
            if declarations.get_function_decl(callee).name.as_deref() != Some(name) {
                return Err(invalid("selected publication retirement calls another helper"));
            }
            self.helper(Role::Release, 2, helper, 0, zero);
        }
        Ok(())
    }
}

pub(super) fn bind(
    adapter: FuncId,
    root: FuncId,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    declarations: &ModuleDeclarations,
    source: &Join,
    capacity_aware: bool,
    zero: Expr,
) -> Result<Ledger, Error> {
    use Operand::{Constant, LocalAddress, LocalWord, Parameter, Result as SelectedResult};
    let get = |id| {
        definitions
            .get(&id)
            .ok_or_else(|| invalid("selected production function lacks facts"))?
            .as_ref()
            .map_err(Clone::clone)
    };
    let mut ledger = Ledger::default();
    ledger.adapter(get(adapter)?, root, capacity_aware)?;
    let f = get(root)?;
    let left = source.left;
    let right = source.right;
    ledger.loan_packet(f)?;
    let left_length = read(Role::LoanLoad, left.port * 6 + 1);
    let right_length = read(Role::LoanLoad, right.port * 6 + 1);
    let length = Operand::add(left_length.clone(), right_length.clone());
    let (allocate, acquire) = call(f, Role::Acquire, 0)?;
    let mut expected = vec![
        Parameter(0),
        length.clone(),
        Constant(1),
        Constant(1),
        Constant(0),
    ];
    let (helper, data, owner, capacity) =
        match declarations.get_function_decl(allocate).name.as_deref() {
            Some("mech_compact_allocate_backing") => (
                Helper::AllocateBacking,
                SelectedResult(Role::Acquire.marker(0), 0),
                SelectedResult(Role::Acquire.marker(0), 1),
                length.clone(),
            ),
            Some("mech_compact_allocate") => {
                let Some(Some(LocalAddress(slot, 0))) = acquire.get(5) else {
                    return Err(invalid(
                        "selected allocation result is not a private packet",
                    ));
                };
                if !view_packet(&f.production.stack_slots, *slot) {
                    return Err(invalid("selected production allocation packet lacks private backing"));
                }
                if f.production
                    .stack_writes
                    .iter()
                    .any(|(written, _, _, _)| written == slot)
                {
                    return Err(invalid("selected allocation result packet is overwritten"));
                }
                expected.push(LocalAddress(*slot, 0));
                (
                    Helper::Allocate,
                    LocalWord(*slot, 0),
                    LocalWord(*slot, 40),
                    LocalWord(*slot, 16),
                )
            }
            _ => {
                return Err(invalid(
                    "selected production acquisition uses another helper",
                ));
            }
        };
    if !equal_arguments(acquire, &expected) {
        return Err(invalid(
            "selected acquisition differs from the certified row capacity",
        ));
    }
    ledger.helper(Role::Acquire, 0, helper, 1, zero);

    for (ordinal, (loan, offset, elements)) in [
        (left, Constant(0), left_length.clone()),
        (right, left_length, right_length),
    ]
    .into_iter()
    .enumerate()
    {
        let (callee, _) = call(f, Role::Copy, ordinal)?;
        let helper = match declarations.get_function_decl(callee).name.as_deref() {
            Some("memmove") => Helper::Memmove,
            Some("memcpy") => Helper::Memcpy,
            _ => return Err(invalid("selected production copy uses another helper")),
        };
        let span = CopySpan {
            source: read(Role::LoanLoad, loan.port * 6),
            start: Constant(0),
            destination: data.clone(),
            offset,
            elements,
            width: 1,
        };
        let expected = span
            .operands()
            .ok_or_else(|| invalid("production span byte count overflow"))?;
        let op = ledger.helper(Role::Copy, ordinal, helper, 1, loan.fact.extent.upper);
        ledger.copies.insert((root, op), expected);
    }

    let lanes = [
        data,
        length.clone(),
        capacity,
        Constant(1),
        length,
        owner.clone(),
    ];
    let owner_load = |role| {
        f.memory
            .values()
            .flatten()
            .any(|access| access.marker == Role::marker(role, 0))
    };
    let retained = if owner_load(Role::Retain) {
        read(Role::Retain, 0)
    } else {
        ledger.forwarded_owner_loads.push(Role::Retain.marker(0));
        Operand::add(read(Role::Adopt, 0), Constant(1))
    };
    let retained_plus_one = if owner_load(Role::Retain) {
        Operand::add(retained.clone(), Constant(1))
    } else {
        Operand::add(read(Role::Adopt, 0), Constant(2))
    };
    let released = if owner_load(Role::Release) {
        Operand::add(read(Role::Release, 0), Constant(-1))
    } else {
        ledger.forwarded_owner_loads.push(Role::Release.marker(0));
        retained
    };
    for access in f.memory.values().flatten() {
        let matches =
            |role: Role, cap| (0..cap).find(|&ordinal| access.marker == role.marker(ordinal));
        let (address, offset, value) = if (0..12).any(|lane| access.marker == Role::LoanLoad.marker(lane)) {
            continue;
        } else if let Some(lane) = matches(Role::Publish, lanes.len()) {
            (Parameter(2), (lane * 8) as i32, Some(lanes[lane].clone()))
        } else if let Some(member) = matches(Role::Retain, 2) {
            let refs = (member == 1).then(|| retained_plus_one.clone());
            (owner.clone(), 0, refs)
        } else if let Some(member) = matches(Role::Adopt, 2) {
            let refs = (member == 1).then(|| Operand::add(read(Role::Adopt, 0), Constant(1)));
            (owner.clone(), 0, refs)
        } else if let Some(member) = matches(Role::Release, 2) {
            let refs = (member == 1).then(|| released.clone());
            (owner.clone(), 0, refs)
        } else {
            return Err(invalid("unrecognized selected production row effect"));
        };
        ledger.memory(access, address, offset, MemFlags::new(), value)?;
    }
    ledger.require_memory(Role::Publish, 0..lanes.len())?;
    ledger.require_memory(Role::Retain, 1..2)?;
    ledger.require_memory(Role::Adopt, 0..2)?;
    if f.production.calls.contains_key(&Role::Release.marker(2)) {
        ledger.require_memory(Role::Release, 1..2)?;
        let (callee, args) = call(f, Role::Release, 2)?;
        if declarations.get_function_decl(callee).name.as_deref() != Some("mech_compact_free")
            || !equal_arguments(args, &[Parameter(0), owner])
        {
            return Err(invalid(
                "selected release differs from the transferred owner",
            ));
        }
        ledger.helper(Role::Release, 2, Helper::Free, 0, zero);
    } else if ledger.memory.contains_key(&memory_site(Role::Release, 0))
        || ledger.memory.contains_key(&memory_site(Role::Release, 1))
    {
        return Err(invalid("selected production release has no cleanup edge"));
    }
    Ok(ledger)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_artifact::program::compact::checked_entry::resources::MemoryShape;

    #[test]
    fn terminal_effects_can_exit_to_an_ancestor_but_not_a_sibling_or_child() {
        let mut facts = FunctionFacts {
            cycles: Vec::new(),
            loop_headers: BTreeMap::new(),
            frame: 0,
            instructions: 0,
            blocks: Vec::new(),
            unmodeled_effect: None,
            memory: BTreeMap::new(),
            production: Default::default(),
        };
        facts.production.scope_origins.insert(10, 1);
        let parents = BTreeMap::from([(1, None), (2, Some(1)), (3, Some(1)), (4, Some(2))]);
        let scope = |source, physical| effect_scope(&facts, &parents, Some(source), Some(physical));
        assert_eq!(scope(2, 2).unwrap(), Some(2));
        assert_eq!(scope(2, 10).unwrap(), Some(1));
        assert_eq!(scope(4, 1).unwrap(), Some(1));
        assert!(scope(2, 3).is_err());
        assert!(scope(2, 4).is_err());
        assert!(scope(4, 9).is_err());
    }

    #[test]
    fn publication_packet_requires_every_exact_output_lane() {
        let memory = (0..6).map(|lane| MemoryFact {
            phase_scope: None,
            marker: Role::Publish.marker(lane),
            shape: MemoryShape {
                opcode: Opcode::Store,
                value_type: types::I64,
                bytes: 8,
                offset: (lane * 8) as i32,
                flags: MemFlags::new(),
            },
            address: Some(Operand::Parameter(2)),
            stored: Some(Operand::Constant(1)),
        }).collect();
        let facts = FunctionFacts {
            cycles: Vec::new(),
            loop_headers: BTreeMap::new(),
            frame: 0,
            instructions: 6,
            blocks: Vec::new(),
            unmodeled_effect: None,
            memory: BTreeMap::from([(0, memory)]),
            production: Default::default(),
        };
        assert!(verify_publication_packet(&facts).is_ok());
        let mut bad = facts.clone();
        bad.memory.get_mut(&0).unwrap()[5].address = Some(Operand::Parameter(1));
        assert!(verify_publication_packet(&bad).is_err());
        let mut bad = facts.clone();
        bad.memory.get_mut(&0).unwrap()[5].shape.offset = 32;
        assert!(verify_publication_packet(&bad).is_err());
        let mut bad = facts;
        let last = bad.memory.get_mut(&0).unwrap().pop().unwrap();
        assert!(verify_publication_packet(&bad).is_err());
        bad.memory.get_mut(&0).unwrap().extend([last.clone(), last]);
        assert!(verify_publication_packet(&bad).is_err());
    }

    #[test]
    fn empty_allocation_checks_capacity_and_initialization_independently() {
        use Operand::{Constant, LocalAddress, Parameter};
        let valid = [Parameter(0), Constant(17), Constant(8), Constant(8), Constant(0)].map(Some);
        let layout = |args: &[_]| {
            allocation_layout(Helper::AllocateBacking, args, &Constant(17), 8, false, &BTreeMap::new())
        };
        assert!(layout(&valid));
        for (index, wrong) in [Parameter(1), Constant(0), Constant(4), Constant(4), Constant(1)]
            .into_iter().enumerate()
        {
            let mut args = valid.clone();
            args[index] = Some(wrong);
            assert!(!layout(&args));
        }
        let slot = cranelift_codegen::ir::StackSlot::from_u32(0);
        let packet = [valid.to_vec(), vec![Some(LocalAddress(slot, 0))]].concat();
        for (shape, accepted) in [((48, 3), true), ((40, 3), false), ((48, 2), false)] {
            assert_eq!(
                allocation_layout(Helper::Allocate, &packet, &Constant(17), 8, false, &BTreeMap::from([(slot, shape)])),
                accepted,
            );
        }
        let mut zeroed = valid.clone();
        zeroed[4] = Some(Constant(1));
        assert!(allocation_layout(Helper::AllocateBacking, &zeroed, &Constant(17), 8, true, &BTreeMap::new()));
        assert!(!allocation_layout(Helper::AllocateBacking, &valid, &Constant(17), 8, true, &BTreeMap::new()));
    }

    #[test]
    fn dependent_initialization_uses_bounded_current_loan_length() {
        use Operand::{Constant, Parameter};
        let mut dag = WorkDag::default();
        let length = dag.row_length(1, CompactPortKind::U8).unwrap();
        let maximum = dag.constant(10);
        let factor = dag.constant(17);
        let clipped = dag.binary(Op::Minimum, length, maximum).unwrap();
        let extent = dag.binary(Op::Multiply, clipped, factor).unwrap();
        let capacity = count_operand(&dag, extent).unwrap();
        let expected = Operand::product(Constant(17), Operand::minimum(Constant(10), read(Role::LoanLoad, 7)));
        assert_eq!(capacity, expected);
        let mut args = [Parameter(0), expected, Constant(4), Constant(4), Constant(1)].map(Some);
        let satisfies = |args: &[_]| allocation_layout(Helper::AllocateBacking, args, &capacity, 4, true, &BTreeMap::new());
        assert!(satisfies(&args));
        for wrong in [Constant(170), read(Role::LoanLoad, 1), read(Role::LoanLoad, 8)] {
            args[1] = Some(wrong);
            assert!(!satisfies(&args));
        }
    }

    #[test]
    fn marked_word_access_cannot_substitute_its_owner_or_offset() {
        let mut effect = MemoryFact {
            phase_scope: None,
            marker: Role::Retain.marker(0),
            shape: MemoryShape {
                opcode: Opcode::Load,
                value_type: types::I64,
                bytes: 8,
                offset: 0,
                flags: MemFlags::new(),
            },
            address: Some(read(Role::LoanLoad, 5)),
            stored: None,
        };
        let check = |fact: &MemoryFact, address| {
            Ledger::default().memory(fact, address, 0, MemFlags::new(), None)
        };
        assert!(check(&effect, read(Role::LoanLoad, 5)).is_ok());
        assert!(check(&effect, read(Role::LoanLoad, 11)).is_err());
        effect.shape.offset = 8;
        assert!(check(&effect, read(Role::LoanLoad, 5)).is_err());
    }

    #[test]
    fn dynamic_copy_requires_both_data_rows_and_the_current_length() {
        let expected = [
            read(Role::Acquire, 0),
            read(Role::LoanLoad, 6),
            read(Role::LoanLoad, 7),
        ];
        let actual = expected.clone().map(Some);
        assert!(equal_arguments(&actual, &expected));
        for (ordinal, wrong) in [
            read(Role::LoanLoad, 0),
            read(Role::LoanLoad, 0),
            Operand::add(read(Role::LoanLoad, 7), Operand::Constant(1)),
        ]
        .into_iter()
        .enumerate()
        {
            let mut modified = actual.clone();
            modified[ordinal] = Some(wrong);
            assert!(!equal_arguments(&modified, &expected));
        }
    }

    #[test]
    fn selected_span_binds_each_scaled_index_and_count() {
        let span = CopySpan {
            source: read(Role::LoanLoad, 6),
            start: Operand::Constant(3),
            destination: Operand::Result(Role::Acquire.marker(0), 0),
            offset: Operand::Constant(2),
            elements: read(Role::LoanLoad, 7),
            width: 4,
        };
        let expected = span.operands().unwrap();
        let mut selected = expected.clone().map(Some);
        assert!(equal_arguments(&selected, &expected));
        selected[1] = Some(Operand::add(read(Role::LoanLoad, 6), Operand::Constant(3)));
        assert!(!equal_arguments(&selected, &expected));
        selected = expected.clone().map(Some);
        selected[2] = Some(read(Role::LoanLoad, 7));
        assert!(!equal_arguments(&selected, &expected));
    }
}
