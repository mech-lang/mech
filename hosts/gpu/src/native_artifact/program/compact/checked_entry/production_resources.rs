//! Selected work for the production contract. The source proof supplies visit
//! counts and operation extents. The retained control flow supplies costs.

use super::super::provenance::{PREFIX, SEED, SITE_MASK, SPAN};
use super::super::production_operands::Operand;
use super::super::production_marks::Role;
use super::{ContinuationBodies, Error, FixedLoop, FunctionFacts, MEMORY_MARK, MemoryShape, add, invalid};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op, WorkDag};
use cranelift_codegen::{ir, isa::CallConv};
use cranelift_module::{FuncId, FunctionDeclaration, Linkage, ModuleDeclarations};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Eq, PartialEq, serde::Serialize)]
pub(in crate::native_artifact::program::compact) enum Visits {
    PerActivation(Expr),
    WholeCall(Expr),
    PerAncestorActivation { scope: u32, visits: Expr },
    PerAncestorVisit { scope: u32, visits: Expr },
}

#[derive(Clone, Copy, Eq, PartialEq, serde::Serialize)]
pub(in crate::native_artifact::program::compact) struct Loop {
    pub parent: Option<u32>,
    pub visits: Visits,
}

/// A source activation edge bound to an outlined function's marked call.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::native_artifact::program::compact) struct ActivationEdge {
    pub caller: Option<u32>,
    pub marker: u32,
}

/// Source activation retained by an independently selected phase body.
/// A terminal descendant can be a physical peer of the phase's main loop.
pub(super) struct OutlineActivation {
    pub scope: u32,
    pub parent: Option<u32>,
    pub roots: BTreeSet<u32>,
    pub continues: bool,
}

impl OutlineActivation {
    fn includes_root(&self, root: u32, parent: Option<u32>) -> bool {
        self.roots.contains(&root)
            && (parent == self.parent || root != self.scope && parent == Some(self.scope))
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::native_artifact::program::compact) enum Helper {
    Allocate,
    AllocateBacking,
    Writable,
    WritableScalar,
    WritableScalarBacking,
    FinishByteAppends,
    Memcpy,
    Memmove,
    Free,
    ReleaseOwner,
    ReleaseNullable,
    ReleaseTwo,
    ReleaseThree,
    ReleaseFour,
}

impl Helper {
    fn import(name: &str) -> Option<(Self, usize, usize)> {
        Some(match name {
            "mech_compact_allocate" => (Self::Allocate, 6, 1),
            "mech_compact_allocate_backing" => (Self::AllocateBacking, 5, 2),
            "mech_compact_writable" => (Self::Writable, 7, 1),
            "mech_compact_writable_scalar" => (Self::WritableScalar, 8, 1),
            "mech_compact_writable_scalar_backing" => (Self::WritableScalarBacking, 7, 2),
            "mech_compact_finish_byte_appends" => (Self::FinishByteAppends, 7, 1),
            "memcpy" => (Self::Memcpy, 3, 1),
            "memmove" => (Self::Memmove, 3, 1),
            "mech_compact_free" => (Self::Free, 2, 1),
            "mech_compact_release_owner" => (Self::ReleaseOwner, 2, 1),
            "mech_compact_release_nullable" => (Self::ReleaseNullable, 2, 1),
            "mech_compact_release_two" => (Self::ReleaseTwo, 3, 1),
            "mech_compact_release_three" => (Self::ReleaseThree, 4, 1),
            "mech_compact_release_four" => (Self::ReleaseFour, 5, 1),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::native_artifact::program::compact) struct Operation {
    pub scope: Option<u32>,
    pub marker: u32,
    pub helper: Helper,
}

/// The selected body, the source operation in its call context, and its
/// exact destination, source address and initialized byte count.
pub(super) type CopyBindings = BTreeMap<(FuncId, Operation), [Operand; 3]>;
pub(super) type TerminalWrites = BTreeMap<(FuncId, Operation), u8>;

pub(in crate::native_artifact::program::compact) struct Effect {
    // These facts describe the actual selected allocation or owner operation,
    // not a default width or consume behavior inferred from the import's name.
    pub width: u8,
    pub consume: bool,
    pub max_per_visit: u64,
    pub copied_bytes: Expr,
    pub initialized_bytes: Option<Initialization>,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) enum Initialization {
    PerVisit(Expr),
    Phase {
        scope: u32,
        collection: u32,
        phases: u64,
        bytes: Expr,
    }
}

/// Only the lowering of the source event assigned this identity may use it.
#[cfg(test)]
pub(in crate::native_artifact::program::compact) fn memory_location(
    site: u32,
) -> Result<ir::SourceLoc, Error> {
    if site > SITE_MASK {
        return Err(invalid("production memory effect identity exceeds 29 bits"));
    }
    Ok(ir::SourceLoc::new(MEMORY_MARK | site))
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::native_artifact::program::compact) struct MemorySite {
    pub scope: Option<u32>,
    pub marker: u32,
}

pub(in crate::native_artifact::program::compact) struct MemoryEffect {
    pub shape: MemoryShape,
    pub max_per_visit: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum SelectedEffect {
    Helper(Operation),
    Memory(MemorySite),
}

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) struct SelectedWork {
    pub fixed: u64,
    pub dynamic: Expr,
    pub stack: u64,
    pub code: u64,
}

#[derive(Clone, Copy)]
struct Work {
    fixed: u64,
    dynamic: Expr,
}

fn binary(dag: &mut WorkDag, op: Op, left: Expr, right: Expr) -> Result<Expr, Error> {
    dag.binary(op, left, right)
        .ok_or_else(|| invalid("selected production work arithmetic overflow"))
}

impl Work {
    fn fixed(fixed: u64, dag: &mut WorkDag) -> Self {
        Self {
            fixed,
            dynamic: dag.constant(0),
        }
    }

    fn from_expr(dynamic: Expr, dag: &mut WorkDag) -> Self {
        match dag.constant_value(dynamic) {
            Some(fixed) => Self::fixed(fixed, dag),
            None => Self { fixed: 0, dynamic },
        }
    }

    fn sum(self, other: Self, dag: &mut WorkDag) -> Result<Self, Error> {
        Ok(Self {
            fixed: add(self.fixed, other.fixed)?,
            dynamic: binary(dag, Op::Add, self.dynamic, other.dynamic)?,
        })
    }

    fn with_remainder(self, lower: u64, dag: &mut WorkDag) -> Result<Expr, Error> {
        let remainder = dag.constant(self.fixed - lower);
        binary(dag, Op::Add, self.dynamic, remainder)
    }

    fn greatest(self, other: Self, dag: &mut WorkDag) -> Result<Self, Error> {
        if self.fixed == 0 && dag.constant_value(self.dynamic) == Some(0) {
            return Ok(other);
        }
        if other.fixed == 0 && dag.constant_value(other.dynamic) == Some(0) {
            return Ok(self);
        }
        let fixed = self.fixed.min(other.fixed);
        let a = self.with_remainder(fixed, dag)?;
        let b = other.with_remainder(fixed, dag)?;
        let dynamic = binary(dag, Op::Maximum, a, b)?;
        Self::fixed(fixed, dag).sum(Self::from_expr(dynamic, dag), dag)
    }

    fn scale(self, factor: Expr, dag: &mut WorkDag) -> Result<Self, Error> {
        if let Some(count) = dag.constant_value(factor) {
            let dynamic = binary(dag, Op::Multiply, self.dynamic, factor)?;
            let fixed = self
                .fixed
                .checked_mul(count)
                .ok_or_else(|| invalid("selected production work arithmetic overflow"))?;
            return Ok(Self { fixed, dynamic });
        }
        let total = self.with_remainder(0, dag)?;
        Ok(Self::from_expr(
            binary(dag, Op::Multiply, total, factor)?,
            dag,
        ))
    }
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum AncestorCharge {
    Visit,
    Activation,
}
type PhaseWork = BTreeMap<(u32, AncestorCharge, u32), Work>;

#[derive(Clone)]
struct Path {
    work: Work,
    whole_call: BTreeMap<u32, Work>,
    ancestor_work: PhaseWork,
    effects: BTreeMap<SelectedEffect, u64>,
    cyclic_invocations: u64,
    activations: BTreeMap<u32, u64>,
    continued_visits: BTreeMap<u32, Work>,
    tail_calls: BTreeMap<u32, u64>,
}

impl Path {
    fn empty(dag: &mut WorkDag) -> Self {
        Self {
            work: Work::fixed(0, dag),
            whole_call: BTreeMap::new(),
            ancestor_work: BTreeMap::new(),
            effects: BTreeMap::new(),
            cyclic_invocations: 0,
            activations: BTreeMap::new(),
            continued_visits: BTreeMap::new(),
            tail_calls: BTreeMap::new(),
        }
    }

    fn sum(&mut self, other: &Self, dag: &mut WorkDag) -> Result<(), Error> {
        self.work = self.work.sum(other.work, dag)?;
        self.include_aggregate_work(other, dag)?;
        self.include_continued_visits(other, dag, false)?;
        self.cyclic_invocations = add(self.cyclic_invocations, other.cyclic_invocations)?;
        for (&edge, &count) in &other.activations {
            let total = self.activations.entry(edge).or_default();
            *total = add(*total, count)?;
        }
        for (&op, &count) in &other.effects {
            let total = self.effects.entry(op).or_default();
            *total = add(*total, count)?;
        }
        Ok(())
    }

    fn greatest(&mut self, other: &Self, dag: &mut WorkDag) -> Result<(), Error> {
        self.work = self.work.greatest(other.work, dag)?;
        self.include_aggregate_work(other, dag)?;
        self.include_continued_visits(other, dag, true)?;
        self.cyclic_invocations = self.cyclic_invocations.max(other.cyclic_invocations);
        for (&edge, &count) in &other.activations {
            let total = self.activations.entry(edge).or_default();
            *total = (*total).max(count);
        }
        for (&op, &count) in &other.effects {
            let total = self.effects.entry(op).or_default();
            *total = (*total).max(count);
        }
        Ok(())
    }

    fn include_continued_visits(&mut self, other: &Self, dag: &mut WorkDag, alternative: bool) -> Result<(), Error> {
        for (&scope, &work) in &other.continued_visits {
            if let Some(cost) = self.continued_visits.get_mut(&scope) {
                *cost = if alternative { cost.greatest(work, dag)? } else { cost.sum(work, dag)? };
            } else {
                self.continued_visits.insert(scope, work);
            }
        }
        for (&scope, &count) in &other.tail_calls {
            let total = self.tail_calls.entry(scope).or_default();
            *total = if alternative { (*total).max(count) } else { add(*total, count)? };
        }
        Ok(())
    }

    fn charge_continued_visits(
        &mut self, parent: Option<u32>, loops: &BTreeMap<u32, Loop>, dag: &mut WorkDag,
    ) -> Result<(), Error> {
        let scopes = self.continued_visits.keys().copied().filter(|scope| loops[scope].parent == parent).collect::<Vec<_>>();
        for scope in scopes {
            let work = self.continued_visits.remove(&scope).expect("known continued visits");
            match loops[&scope].visits {
                Visits::PerActivation(visits) => self.work = self.work.sum(work.scale(visits, dag)?, dag)?,
                Visits::WholeCall(visits) if parent.is_none() => self.work = self.work.sum(work.scale(visits, dag)?, dag)?,
                Visits::WholeCall(visits) => {
                    if self.whole_call.insert(scope, work.scale(visits, dag)?).is_some() {
                        return Err(invalid("outlined continuation duplicated its whole-call budget"));
                    }
                }
                Visits::PerAncestorActivation { scope: ancestor, visits } => {
                    let charged = work.scale(visits, dag)?;
                    Self::insert_phase_charge(&mut self.ancestor_work, loops, scope, ancestor, AncestorCharge::Activation, charged)?;
                }
                Visits::PerAncestorVisit { scope: ancestor, visits } => {
                    let charged = work.scale(visits, dag)?;
                    Self::insert_phase_charge(&mut self.ancestor_work, loops, scope, ancestor, AncestorCharge::Visit, charged)?;
                }
            }
            self.tail_calls.remove(&scope);
        }
        Ok(())
    }

    fn include_aggregate_work(&mut self, other: &Self, dag: &mut WorkDag) -> Result<(), Error> {
        // Different branches may run on different parent visits. A bound
        // shared across all visits to one scope can be charged once. A
        // different source scope retains its own obligation. The same rule
        // applies to a phase budget shared across one ancestor activation.
        for (&scope, &budget) in &other.whole_call {
            if let Some(cost) = self.whole_call.get_mut(&scope) {
                *cost = cost.greatest(budget, dag)?;
            } else {
                self.whole_call.insert(scope, budget);
            }
        }
        for (&scope, &budget) in &other.ancestor_work {
            if let Some(cost) = self.ancestor_work.get_mut(&scope) {
                *cost = cost.greatest(budget, dag)?;
            } else {
                self.ancestor_work.insert(scope, budget);
            }
        }
        Ok(())
    }

    fn insert_phase_charge(
        charges: &mut PhaseWork,
        loops: &BTreeMap<u32, Loop>,
        scope: u32,
        ancestor: u32,
        point: AncestorCharge,
        charge: Work,
    ) -> Result<(), Error> {
        let parents = std::iter::successors(loops[&scope].parent, |id| loops.get(id)?.parent);
        if !parents.take(loops.len()).any(|id| id == ancestor) {
            return Err(invalid("selected phase charge lacks its source ancestor"));
        }
        if charges.insert((ancestor, point, scope), charge).is_some() {
            return Err(invalid("selected phase charge duplicates a source scope"));
        }
        Ok(())
    }

    fn charge_ancestor(&mut self, scope: u32, point: AncestorCharge, dag: &mut WorkDag) -> Result<(), Error> {
        let children: Vec<_> = self.ancestor_work.range((scope, point, 0)..=(scope, point, u32::MAX))
            .map(|(&key, _)| key).collect();
        for child in children {
            let charge = self.ancestor_work.remove(&child).expect("known phase charge");
            self.work = self.work.sum(charge, dag)?;
        }
        Ok(())
    }
}

#[derive(Clone)]
struct Activation {
    path: Path,
    stack: u64,
}

struct Graph<'a> {
    adapter: FuncId,
    definitions: &'a BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    continuations: &'a ContinuationBodies,
    declarations: BTreeMap<FuncId, &'a FunctionDeclaration>,
    loops: &'a BTreeMap<u32, Loop>,
    materialized_collections: &'a BTreeSet<u32>,
    outlines: &'a BTreeMap<ActivationEdge, OutlineActivation>,
    continued_scopes: BTreeSet<u32>,
    effects: &'a BTreeMap<Operation, Effect>,
    memory: &'a BTreeMap<MemorySite, MemoryEffect>,
    copies: &'a CopyBindings,
    terminal_writes: &'a TerminalWrites,
    dag: &'a mut WorkDag,
    cc: CallConv,
    active: BTreeSet<FuncId>,
    completed: BTreeMap<(FuncId, Option<u32>, u32), Activation>,
    cyclic: Option<FuncId>,
    selected_cycles: BTreeSet<u32>,
    selected_activations: BTreeSet<ActivationEdge>,
    selected_effects: BTreeSet<SelectedEffect>,
    used_matrix_words: BTreeSet<FuncId>,
    used_dot_products: BTreeSet<FuncId>,
    used_frame_relays: BTreeSet<FuncId>,
}

fn has_grouped_prefix(facts: &FunctionFacts, parent: u32, source: u32) -> bool {
    facts.cycles.iter().any(|cycle| {
        cycle.segment && cycle.parent == Some(parent) && facts.source_scope(cycle.id) == source
    })
}

impl Graph<'_> {
    fn scope_path(
        &mut self,
        facts: &FunctionFacts,
        costs: &[Path],
        children: &BTreeMap<usize, (Option<u32>, Path)>,
        scope: Option<u32>,
        paths: &mut Vec<Path>,
    ) -> Result<Path, Error> {
        paths.clear();
        for (position, block) in facts.blocks.iter().enumerate() {
            let mut path = Path::empty(self.dag);
            for &next in &block.successors {
                path.greatest(&paths[next], self.dag)?;
            }
            if block.scope == scope {
                path.sum(&costs[position], self.dag)?;
            }
            if let Some((parent, child)) = children.get(&position)
                && *parent == scope
            {
                path.sum(child, self.dag)?;
            }
            paths.push(path);
        }
        paths
            .pop()
            .ok_or_else(|| invalid("production function lacks selected entry"))
    }

    fn imported(
        &mut self,
        caller: FuncId,
        facts: &FunctionFacts,
        call: super::Call,
        decl: &FunctionDeclaration,
        scope: Option<u32>,
        marker: u32,
    ) -> Result<Path, Error> {
        let (helper, params, returns) = decl
            .name
            .as_deref()
            .and_then(Helper::import)
            .ok_or_else(|| {
                eprintln!("compact-stage: {caller} calls unmodeled import {:?} at {marker:#x} in {scope:?}", decl.name);
                invalid("unknown selected production import")
            })?;
        let op = Operation {
            scope,
            marker,
            helper,
        };
        let effect = self
            .effects
            .get(&op)
            .filter(|_| matches!(marker & !SITE_MASK, PREFIX | SEED | SPAN | MEMORY_MARK))
            .ok_or_else(|| {
                eprintln!("compact-stage: body {} has no source {helper:?} effect at {marker:#x} in scope {scope:?}", caller.as_u32());
                invalid("selected production helper lacks source effect")
            })?;
        let width = i64::from(effect.width);
        let consume = i64::from(effect.consume);
        let initialize = effect.initialized_bytes.is_some();
        let allocation = matches!(helper, Helper::Allocate | Helper::AllocateBacking);
        let packed_write = self.terminal_writes.get(&(caller, op)).copied();
        let layout = match helper {
            Helper::Allocate | Helper::AllocateBacking => {
                matches!(width, 1 | 2 | 4 | 8)
                    && call.allocation_width == Some(width)
                    && call.allocation_zeroed == Some(i64::from(initialize))
                    && !effect.consume
                    && self.dag.constant_value(effect.copied_bytes) == Some(0)
            }
            Helper::Writable => {
                matches!(width, 1 | 2 | 4 | 8)
                    && call.writable_width == Some(width)
                    && call.third_argument == Some(consume)
            }
            Helper::WritableScalar | Helper::WritableScalarBacking => {
                let layout = (width << 1) | consume;
                matches!(width, 1 | 2 | 4 | 8)
                    && match facts.production.register_backing {
                        Some(super::RegisterBacking::LayoutArgument) => helper == Helper::WritableScalarBacking,
                        _ => call.packed_layout == Some(layout),
                    }
            }
            Helper::FinishByteAppends => {
                width == 1 && !effect.consume && call.source == marker && matches!(packed_write, Some(1..=8))
            }
            Helper::Memcpy | Helper::Memmove => {
                !effect.consume
                    && matches!(width, 1 | 2 | 4 | 8)
                    && call.source == marker
                    && self.copies.get(&(caller, op)).is_some_and(|expected| {
                        matches!(facts.production.calls.get(&marker).map(Vec::as_slice),
                            Some([(callee, actual)]) if *callee == call.callee
                                && actual.len() == expected.len()
                                && actual.iter().zip(expected)
                                    .all(|(actual, expected)| actual.as_ref() == Some(expected)))
                    })
            }
            Helper::Free | Helper::ReleaseOwner | Helper::ReleaseNullable
            | Helper::ReleaseTwo | Helper::ReleaseThree | Helper::ReleaseFour => {
                width == 0
                    && !effect.consume
                    && self.dag.constant_value(effect.copied_bytes) == Some(0)
            }
        };
        let word = ir::AbiParam::new(ir::types::I64);
        let sig = &decl.signature;
        if !layout
            || initialize && !allocation
            || sig.call_conv != self.cc
            || sig.params.len() != params
            || sig.returns.len() != returns
            || !sig.params.iter().chain(&sig.returns).all(|p| *p == word)
        {
            return Err(invalid(
                "selected production helper ABI or layout differs from source effect",
            ));
        }

        let release_count = match helper {
            Helper::ReleaseTwo => 2,
            Helper::ReleaseThree => 3,
            Helper::ReleaseFour => 4,
            _ => 1,
        };
        let op = SelectedEffect::Helper(op);
        self.selected_effects.insert(op);
        let read_write = self.dag.constant(2);
        let copied = binary(self.dag, Op::Multiply, effect.copied_bytes, read_write)?;
        let mut work = Work::fixed(512 * release_count + u64::from(packed_write.unwrap_or(0)), self.dag)
            .sum(Work::from_expr(copied, self.dag), self.dag)?;
        let mut ancestor_work = BTreeMap::new();
        match effect.initialized_bytes {
            Some(Initialization::PerVisit(bytes)) => {
                work = work.sum(Work::from_expr(bytes, self.dag), self.dag)?;
            }
            Some(Initialization::Phase { scope: phase, collection, phases, bytes }) => {
                let visits = self.loops.get(&phase).map(|scope| scope.visits);
                if scope != Some(phase)
                    || !matches!(visits, Some(Visits::PerActivation(visits))
                        if self.dag.constant_value(visits) == Some(phases))
                {
                    return Err(invalid("selected collection does not execute in its certified phase"));
                }
                ancestor_work.insert((phase, AncestorCharge::Activation, collection), Work::from_expr(bytes, self.dag));
            }
            None => {}
        }
        Ok(Path {
            work,
            whole_call: BTreeMap::new(),
            ancestor_work,
            effects: BTreeMap::from([(op, 1)]),
            cyclic_invocations: 0,
            activations: BTreeMap::new(),
            continued_visits: BTreeMap::new(),
            tail_calls: BTreeMap::new(),
        })
    }

    fn check_effects(&self, path: &Path) -> Result<(), Error> {
        if path.tail_calls.values().any(|&count| count > 1) {
            return Err(invalid("outlined tail is selected more than once per source activation"));
        }
        if let Some((&scope, &count)) = path.activations.iter().find(|(_, count)| **count > 1) {
            eprintln!("compact-stage: source scope {scope} has {count} selected activations in one path");
            return Err(invalid("outlined production scope is invoked more than once per source activation"));
        }
        for (op, &count) in &path.effects {
            let max = match op {
                SelectedEffect::Helper(site) => self.effects[site].max_per_visit,
                SelectedEffect::Memory(site) => self.memory[site].max_per_visit,
            };
            if count > max {
                return Err(invalid("selected effect count exceeds source visits"));
            }
        }
        Ok(())
    }

    fn matrix_word(
        &mut self,
        call: super::Call,
        scope: Option<u32>,
        marker: u32,
        read: &super::PackedReadFact,
    ) -> Result<Activation, Error> {
        let site = MemorySite { scope, marker };
        if read.scope != scope || call.source != marker || read.matrix != Some(call.callee)
            || !self.memory.contains_key(&site)
        {
            return Err(invalid("selected matrix word has no matching packed read window"));
        }
        let helper = self.definitions.get(&call.callee)
            .ok_or_else(|| invalid("selected matrix word lacks its helper definition"))?
            .as_ref().map_err(Clone::clone)?;
        let [two, four, eight] = helper.production.matrix_word_work
            .ok_or_else(|| invalid("selected matrix word lacks its pair loop certificate"))?;
        let work = match read.width {
            2 => two,
            4 => four,
            8 => eight,
            _ => return Err(invalid("selected matrix word has invalid source width")),
        };
        if work.maximum_pair_visits != u64::from(read.width / 2) {
            return Err(invalid("selected matrix word width disagrees with its pair visits"));
        }
        self.used_matrix_words.insert(call.callee);
        let effect = SelectedEffect::Memory(site);
        self.selected_effects.insert(effect);
        let mut path = Path::empty(self.dag);
        path.work.fixed = work.instruction_bound;
        path.effects.insert(effect, 1);
        Ok(Activation { path, stack: helper.frame })
    }

    fn visit(
        &mut self,
        id: FuncId,
        scope: Option<u32>,
        inherited: u32,
    ) -> Result<Activation, Error> {
        if let Some(done) = self.completed.get(&(id, scope, inherited)) {
            return Ok(done.clone());
        }
        if !self.active.insert(id) {
            return Err(invalid("recursive selected production function"));
        }
        let f = self.continuations.get(&(id, inherited))
            .or_else(|| self.definitions.get(&id))
            .ok_or_else(|| {
                let name = self.declarations.get(&id).and_then(|decl| decl.name.as_deref());
                eprintln!("compact-stage: missing selected resource facts for {name:?} ({id}) in {scope:?} at {inherited:#x}");
                invalid("selected production function lacks resource facts")
            })?
            .as_ref()
            .map_err(|error| {
                let name = self.declarations.get(&id).and_then(|decl| decl.name.as_deref());
                eprintln!("compact-stage: selected production function {name:?} ({id}) refused: {error:?}");
                error.clone()
            })?;
        if f.production.dot_body_work.is_some() {
            return Err(invalid("selected dot product call lacks its checked source views"));
        }
        if f.production.matrix_word_work.is_some() {
            return Err(invalid("selected matrix word was called without its checked packed read"));
        }
        if let Some((site, opcode)) = f.unmodeled_effect {
            let name = self.declarations.get(&id).and_then(|decl| decl.name.as_deref());
            eprintln!("compact-stage: selected production function {name:?} ({id}) retains unmatched {opcode} at {site:#x}");
            return Err(invalid(
                "selected production function has an unmatched inline effect",
            ));
        }
        let edge = ActivationEdge { caller: scope, marker: inherited };
        let outline = if let Some(activation) = self.outlines.get(&edge) {
            let actual: BTreeSet<_> = f.cycles.iter().filter(|cycle| {
                cycle.parent.is_none() && !cycle.fixed_visits.is_some_and(FixedLoop::admission)
            })
                .map(|cycle| f.source_scope(cycle.id)).collect();
            if actual != activation.roots || !self.selected_activations.insert(edge)
                || self.loops.get(&activation.scope).is_none_or(|origin| origin.parent != activation.parent)
            {
                return Err(invalid("selected outlined loops differ from the source activation"));
            }
            Some(activation)
        } else {
            None
        };
        if f.production.phase_packet.is_some() && outline.is_none() {
            return Err(invalid("selected numeric packets lack a certified caller"));
        }
        // The optimizer recorded that these exact source backedges are
        // dead. Its remaining graph may still execute their acyclic work.
        for &scope in &f.production.pruned_loops {
            // The selected allocation already accounts for this collection's
            // source initialization. Its unreachable scalar fallback has no
            // remaining visit budget or effect to charge.
            if self.materialized_collections.contains(&scope) {
                continue;
            }
            if !self.loops.contains_key(&scope) {
                eprintln!("compact-stage: {id} pruned scope {scope} lacks a source visit certificate");
                return Err(invalid("pruned selected loop lacks a source visit certificate"));
            }
            self.selected_cycles.insert(scope);
        }
        if !f.cycles.is_empty() {
            if outline.is_none() {
                if scope.is_some() || inherited != u32::MAX || self.cyclic.is_some() {
                    return Err(invalid("selected loop function lacks a certified activation edge"));
                }
                self.cyclic = Some(id);
            }
            let mut physical_cycles = BTreeSet::new();
            for cycle in &f.cycles {
                let source = f.source_scope(cycle.id);
                let parent = cycle.parent.map(|parent| f.source_scope(parent)).or(scope);
                let admission = cycle.fixed_visits.is_some_and(FixedLoop::admission);
                if admission && (cycle.parent.is_some() || outline.is_none_or(|phase| phase.scope != source)) {
                    return Err(invalid("selected counter admission changed its source phase"));
                }
                let nested_segment = cycle.segment
                    && cycle.parent.is_some_and(|parent| f.source_scope(parent) == source);
                let within_group = matches!(cycle.fixed_visits, Some(FixedLoop::Variant(_))) && cycle.parent.is_some_and(|parent| {
                    f.source_scope(parent) == source
                        && f.cycles.iter().any(|outer| outer.id == parent && outer.fixed_visits.is_some())
                });
                if !physical_cycles.insert(cycle.id)
                    || self.loops.get(&source).is_none_or(|scope| {
                        let outlined_root = cycle.parent.is_none()
                            && outline.is_some_and(|activation| activation.includes_root(source, scope.parent));
                        !admission && !nested_segment && !within_group && !outlined_root && scope.parent != parent
                    })
                {
                    eprintln!("compact-stage: selected scope {source} in {id} has parent {parent:?}, source parent {:?}",
                        self.loops.get(&source).map(|scope| scope.parent));
                    return Err(invalid("selected production loops differ from source scope"));
                }
                if !admission {
                    self.selected_cycles.insert(source);
                }
            }
        }
        let mut stack = 0;
        let mut costs = Vec::with_capacity(f.blocks.len());
        for (position, block) in f.blocks.iter().enumerate() {
            let scope = block.scope.map(|physical| f.source_scope(physical)).or(scope);
            let mut path = Path::empty(self.dag);
            path.work.fixed = block.instructions;
            if let Some(accesses) = f.memory.get(&position) {
                for access in accesses {
                    let site = MemorySite {
                        scope,
                        marker: access.marker,
                    };
                    let expected = self.memory.get(&site).ok_or_else(|| {
                        if std::env::var_os("MECH_DIAGNOSTIC_ROUTE").is_some() {
                            let related = self.memory.keys().filter(|other| other.marker == site.marker)
                                .map(|other| other.scope).collect::<Vec<_>>();
                            eprintln!(
                                "compact-stage: body {id} at selected block {position} retains {:?} ({} bytes) at {:#x} in {scope:?}, certified scopes {related:?}",
                                access.shape.opcode, access.shape.bytes, site.marker,
                            );
                        }
                        invalid("selected production memory access lacks source effect")
                    })?;
                    if expected.shape != access.shape {
                        return Err(invalid(
                            "selected production memory shape differs from source effect",
                        ));
                    }
                    let op = SelectedEffect::Memory(site);
                    self.selected_effects.insert(op);
                    let count = path.effects.entry(op).or_default();
                    *count = add(*count, 1)?;
                }
            }
            for &call in &block.calls {
                let marker = match call.source & !SITE_MASK {
                    0 => inherited,
                    _ if id == self.adapter && call.source == Role::AdapterCall.marker(0) => {
                        // The public adapter's verified packet edge enters the
                        // source root without activating an outlined scope.
                        inherited
                    }
                    _ if call.source == super::super::production_terminal::fallback_location().bits()
                        && self.terminal_writes.keys().any(|(entry, _)| *entry == id) => inherited,
                    _ if call.source == u32::MAX => inherited,
                    _ => call.source,
                };
                let decl = self
                    .declarations
                    .get(&call.callee)
                    .copied()
                    .ok_or_else(|| invalid("selected production call lacks a declaration"))?;
                if f.production.fixed_replays.contains_key(&call.source) {
                    if !self.outlines.contains_key(&ActivationEdge { caller: scope, marker }) {
                        return Err(invalid("fixed phase replay has no certified source activation"));
                    }
                    path.work.fixed = add(path.work.fixed, crate::native_artifact::compact_runtime::CHECKED_FIXED_REPLAY_WORK)?;
                }
                if f.production.history_fills.contains_key(&call.source)
                    && !self.outlines.contains_key(&ActivationEdge { caller: scope, marker })
                {
                    return Err(invalid("sliding history fill has no source activation"));
                }
                if let Some(&(stub, instructions)) = f.production.frame_relays.get(&call.source) {
                    self.used_frame_relays.insert(stub);
                    path.work.fixed = add(path.work.fixed, instructions)?;
                }
                if self.definitions.get(&call.callee).and_then(|body| body.as_ref().ok())
                    .is_some_and(|body| body.production.capacity_packet)
                    && (!call.capacity_packet || decl.linkage != Linkage::Local)
                {
                    return Err(invalid("capacity helper lacks its exact private caller packet"));
                }
                if let Some(&source) = f.production.gap_sorts.get(&call.source) {
                    let word = ir::AbiParam::new(ir::types::I64);
                    let signature = &decl.signature;
                    if decl.linkage != Linkage::Import
                        || decl.name.as_deref() != Some("mech_compact_sort_gapped_u32")
                        || signature.call_conv != self.cc || signature.params != [word; 3]
                        || signature.returns != [word]
                        || block.scope.is_some()
                        || !outline.is_some_and(|activation| {
                            activation.scope == source && activation.parent == scope
                                && activation.roots.contains(&source)
                        })
                    {
                        return Err(invalid("selected gap sort changed its certified row activation or ABI"));
                    }
                    use crate::native_artifact::compact_runtime::{CHECKED_GAP_SORT_STACK, CHECKED_GAP_SORT_WORK};
                    path.work.fixed = add(path.work.fixed, CHECKED_GAP_SORT_WORK)?;
                    stack = stack.max(CHECKED_GAP_SORT_STACK);
                } else if let Some((index_marker, _, kernels, _)) = f.production.striped_index
                    && index_marker == call.source
                {
                    use crate::native_artifact::compact_runtime::PREPARED_CALL_STACK;
                    if scope.is_some() || decl.signature.call_conv != self.cc {
                        return Err(invalid("striped index call changed its activation"));
                    }
                    let mut callback_stack = 0;
                    for kernel in kernels {
                        let facts = self.definitions.get(&kernel)
                            .ok_or_else(|| invalid("striped index lacks its callback frame"))?
                            .as_ref().map_err(Clone::clone)?;
                        if facts.production.index_epoch_instructions.is_none() {
                            return Err(invalid("striped index callback lacks its checked frame"));
                        }
                        callback_stack = callback_stack.max(facts.frame);
                    }
                    // The calling thread executes at most one epoch callback
                    // at a time. Worker stacks have separate backing claims.
                    path.work.fixed = add(path.work.fixed, 256)?;
                    stack = stack.max(add(PREPARED_CALL_STACK, callback_stack)?);
                } else if let Some(&(_, kind)) = f.production.prepared_calls.get(&call.source) {
                    use super::super::super::prepared_matches::Use;
                    use crate::native_artifact::compact_runtime::{PREPARED_APPLY_WORK, PREPARED_CALL_STACK};
                    let (name, params, work) = match kind {
                        Use::Pin => ("mech_compact_pin_prepared_matches", 6, 512),
                        Use::Apply => ("mech_compact_apply_prepared_matches", 3, PREPARED_APPLY_WORK),
                        _ => return Err(invalid("prepared match call has a noncall access role")),
                    };
                    let word = ir::AbiParam::new(ir::types::I64);
                    if decl.linkage != Linkage::Import || decl.name.as_deref() != Some(name)
                        || decl.signature.call_conv != self.cc || decl.signature.params != vec![word; params]
                        || decl.signature.returns != [word]
                    {
                        return Err(invalid("prepared match call changed its checked import ABI"));
                    }
                    path.work.fixed = add(path.work.fixed, work)?;
                    stack = stack.max(PREPARED_CALL_STACK);
                } else if decl.linkage == Linkage::Import {
                    path.sum(&self.imported(id, f, call, decl, scope, marker)?, self.dag)?;
                } else {
                    let child = if let Some(read) = f.production.packed_reads.get(&call.source) {
                        self.matrix_word(call, scope, marker, read)?
                    } else if let Some(&(source, end)) = f.production.dot_calls.get(&call.source) {
                        let actual = self.loops.get(&source).ok_or_else(|| invalid("selected dot product has no source scope"))?;
                        if actual.parent != scope
                            || !matches!(actual.visits, Visits::PerActivation(visits)
                                if self.dag.constant_value(visits).is_some_and(|count| count > end))
                        {
                            return Err(invalid("selected dot product changed its source activation or visit bound"));
                        }
                        let body = self.definitions.get(&call.callee).ok_or_else(|| invalid("selected dot product lacks its issued body"))?
                            .as_ref().map_err(Clone::clone)?;
                        let work = body.production.dot_body_work.ok_or_else(|| invalid("selected dot product lacks its verified recurrence"))?;
                        self.used_dot_products.insert(call.callee);
                        let mut path = Path::empty(self.dag);
                        path.work.fixed = work.checked_mul(add(end, 2)?)
                            .ok_or_else(|| invalid("selected dot product work overflows"))?;
                        Activation { path, stack: body.frame }
                    } else {
                        self.visit(call.callee, scope, marker)?
                    };
                    stack = stack.max(child.stack);
                    path.sum(&child.path, self.dag)?;
                }
            }
            costs.push(path);
        }
        let mut paths = Vec::with_capacity(f.blocks.len());
        let mut children = BTreeMap::new();
        let mut cycles = f.cycles.iter().collect::<Vec<_>>();
        let segmented = cycles.iter().filter(|cycle| cycle.segment)
            .map(|cycle| f.source_scope(cycle.id)).collect::<BTreeSet<_>>();
        for &scope in &segmented {
            let has_tail = cycles.iter().any(|cycle| {
                !cycle.segment && cycle.fixed_visits.is_none() && f.source_scope(cycle.id) == scope
            });
            if !has_tail {
                eprintln!("compact-stage: grouped source scope {scope} in {id} has no retained tail");
                return Err(invalid("grouped loop lacks its selected tail"));
            }
        }
        // In the cut CFG, descendant headers precede their ancestors in
        // reverse topological order. Attach each charge at its actual entry
        // so the parent's alternatives still meet at a path maximum.
        cycles.sort_by_key(|cycle| f.loop_headers.get(&cycle.id).copied());
        for cycle in cycles {
            let position = *f.loop_headers.get(&cycle.id)
                .ok_or_else(|| invalid("selected production scope lacks its header"))?;
            if f.blocks.get(position).and_then(|block| block.scope) != Some(cycle.id) {
                return Err(invalid("selected production header belongs to another scope"));
            }
            let mut cost = self.scope_path(f, &costs, &children, Some(cycle.id), &mut paths)?;
            self.check_effects(&cost).inspect_err(|_| {
                if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                    let scopes = children.iter().map(|(position, (parent, path))| {
                        serde_json::json!([position, parent, path.activations, path.tail_calls])
                    }).collect::<Vec<_>>();
                    let blocks = f.blocks.iter().enumerate().map(|(position, block)| {
                        let calls = block.calls.iter().map(|call| (call.callee.as_u32(), call.source)).collect::<Vec<_>>();
                        serde_json::json!([position, block.scope, block.successors, calls, costs[position].activations])
                    }).collect::<Vec<_>>();
                    let report = serde_json::json!({
                        "body": id.as_u32(), "decl": self.declarations[&id].name,
                        "cycle": [cycle.id, f.source_scope(cycle.id)], "position": position,
                        "scope_origins": f.production.scope_origins, "children": scopes, "blocks": blocks,
                        "activations": cost.activations, "tail_calls": cost.tail_calls,
                    });
                    let file = std::path::PathBuf::from(dir).join(format!("phase-path-{}-{}.json", id.as_u32(), cycle.id));
                    let _ = std::fs::write(file, report.to_string());
                }
            })?;
            cost.effects.clear();
            cost.activations.clear();
            let scope_id = f.source_scope(cycle.id);
            if let Some(FixedLoop::Admission(visits)) = cycle.fixed_visits {
                let factor = self.dag.constant(visits);
                cost.work = cost.work.scale(factor, self.dag)?;
                children.insert(position, (cycle.parent, cost));
                continue;
            }
            cost.charge_continued_visits(Some(scope_id), self.loops, self.dag)?;
            let source = &self.loops[&scope_id];
            // A match block's shared parser visits are per block iteration.
            // Phase totals covering the entire ancestor activation are added
            // after its own iterations are charged.
            cost.charge_ancestor(scope_id, AncestorCharge::Visit, self.dag)?;
            let pending_here = cost.ancestor_work
                .range((scope_id, AncestorCharge::Activation, 0)..=(scope_id, AncestorCharge::Activation, u32::MAX))
                .next().is_some();
            if pending_here && !matches!(source.visits, Visits::PerActivation(_)) {
                return Err(invalid("selected phase parent lacks a local activation budget"));
            }
            let within_group = cycle.fixed_visits.is_some()
                && cycle.parent.is_some_and(|parent| f.source_scope(parent) == scope_id);
            let shares_visits = self.continued_scopes.contains(&scope_id) || segmented.contains(&scope_id);
            match source.visits {
                _ if shares_visits && cycle.fixed_visits.is_none() => {
                    if let Some(resumed) = cost.continued_visits.get_mut(&scope_id) {
                        let grouped_prefix = has_grouped_prefix(f, cycle.id, scope_id);
                        if cost.tail_calls.get(&scope_id) != Some(&1) && !grouped_prefix {
                            return Err(invalid("outlined continuation duplicated its source visit cost"));
                        }
                        // The guarded call can resume this exact loop.
                        // Its selected visits share the caller's source
                        // visit bound, including across a cold handoff.
                        *resumed = resumed.sum(cost.work, self.dag)?;
                    } else {
                        cost.continued_visits.insert(scope_id, cost.work);
                    }
                    cost.work = Work::fixed(0, self.dag);
                    cost.charge_ancestor(scope_id, AncestorCharge::Activation, self.dag)?;
                }
                Visits::PerActivation(visits) => {
                    if let Some(FixedLoop::Variant(fixed)) = cycle.fixed_visits {
                        if self.dag.constant_value(visits).is_none_or(|source| fixed > source) {
                            return Err(invalid("selected group exceeds its fixed source budget"));
                        }
                        let fixed = self.dag.constant(fixed);
                        cost.work = cost.work.scale(fixed, self.dag)?;
                    } else {
                        cost.work = cost.work.scale(visits, self.dag)?;
                    }
                    cost.charge_ancestor(scope_id, AncestorCharge::Activation, self.dag)?;
                }
                Visits::WholeCall(visits) if source.parent.is_none() => {
                    // Neither a real source parent nor a selected caller can
                    // repeat this root scope. Its actual entry still takes
                    // part in the function's branch maximum.
                    cost.work = cost.work.scale(visits, self.dag)?;
                }
                Visits::WholeCall(visits) => {
                    let charged = cost.work.scale(visits, self.dag)?;
                    if cost.whole_call.insert(scope_id, charged).is_some() {
                        return Err(invalid("production scope duplicates its whole-call budget"));
                    }
                    cost.work = Work::fixed(0, self.dag);
                }
                Visits::PerAncestorActivation { scope, visits } => {
                    let charge = cost.work.scale(visits, self.dag)?;
                    Path::insert_phase_charge(
                        &mut cost.ancestor_work, self.loops, scope_id, scope, AncestorCharge::Activation, charge,
                    )?;
                    cost.work = Work::fixed(0, self.dag);
                }
                Visits::PerAncestorVisit { scope, visits } => {
                    let charge = cost.work.scale(visits, self.dag)?;
                    Path::insert_phase_charge(
                        &mut cost.ancestor_work, self.loops, scope_id, scope, AncestorCharge::Visit, charge,
                    )?;
                    cost.work = Work::fixed(0, self.dag);
                }
            }
            // Mutually exclusive physical occurrences share one source
            // budget. A path entering two is a repeated activation.
            if cycle.fixed_visits.is_some() && !matches!(source.visits, Visits::PerActivation(_)) {
                return Err(invalid("selected fixed group lacks a local source budget"));
            }
            if !cycle.segment && !within_group {
                cost.activations.insert(scope_id, 1);
            }
            children.insert(position, (cycle.parent, cost));
        }
        let mut path = self.scope_path(f, &costs, &children, None, &mut paths)?;
        if let Some(activation) = outline {
            self.check_effects(&path)?;
            if activation.roots.iter().any(|scope| path.activations.get(scope) != Some(&1)) {
                return Err(invalid("outlined production scope lost its selected entry"));
            }
            if activation.continues {
                if path.activations.remove(&activation.scope) != Some(1)
                    || path.tail_calls.insert(activation.scope, 1).is_some()
                {
                    return Err(invalid("outlined tail changed its single continuation"));
                }
            }
        } else if !f.cycles.is_empty() {
            path.cyclic_invocations = 1;
        }
        let result = Activation {
            path,
            stack: add(f.frame, stack)?,
        };
        self.active.remove(&id);
        self.completed
            .insert((id, scope, inherited), result.clone());
        Ok(result)
    }
}

pub(super) fn compose(
    root: FuncId,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    continuations: &ContinuationBodies,
    declarations: &ModuleDeclarations,
    loops: &BTreeMap<u32, Loop>,
    materialized_collections: &BTreeSet<u32>,
    outlines: &BTreeMap<ActivationEdge, OutlineActivation>,
    effects: &BTreeMap<Operation, Effect>,
    memory: &BTreeMap<MemorySite, MemoryEffect>,
    copies: &CopyBindings,
    terminal_writes: &TerminalWrites,
    sizes: &BTreeMap<FuncId, u64>,
    call_conv: CallConv,
    dag: &mut WorkDag,
) -> Result<SelectedWork, Error> {
    let mut graph = Graph {
        adapter: root,
        definitions,
        continuations,
        declarations: declarations.get_functions().collect(),
        loops,
        materialized_collections,
        outlines,
        continued_scopes: outlines.values().filter(|activation| activation.continues)
            .map(|activation| activation.scope).collect(),
        effects,
        memory,
        copies,
        terminal_writes,
        dag,
        cc: call_conv,
        active: BTreeSet::new(),
        completed: BTreeMap::new(),
        cyclic: None,
        selected_cycles: BTreeSet::new(),
        selected_activations: BTreeSet::new(),
        selected_effects: BTreeSet::new(),
        used_matrix_words: BTreeSet::new(),
        used_dot_products: BTreeSet::new(),
        used_frame_relays: BTreeSet::new(),
    };
    let mut result = graph.visit(root, None, u32::MAX)?;
    graph.check_effects(&result.path)?;
    result.path.charge_continued_visits(None, loops, graph.dag)?;
    if !result.path.continued_visits.is_empty() || !result.path.tail_calls.is_empty() {
        return Err(invalid("outlined continuation work lost its source activation"));
    }
    if !result.path.ancestor_work.is_empty() {
        return Err(invalid("selected phase work did not reach its source activation"));
    }
    if result.path.cyclic_invocations != u64::from(graph.cyclic.is_some())
        || !graph.selected_cycles.iter().eq(loops.keys())
        || !graph.selected_activations.iter().copied().eq(outlines.keys().copied())
    {
        if std::env::var_os("MECH_DIAGNOSTIC_ROUTE").is_some() {
            let missing = loops.keys().filter(|scope| !graph.selected_cycles.contains(scope)).collect::<Vec<_>>();
            let uncalled = outlines.keys().filter(|edge| !graph.selected_activations.contains(edge)).collect::<Vec<_>>();
            eprintln!("compact-stage: selected loop coverage missing {missing:?}, uncalled {uncalled:?}, root executions {}",
                result.path.cyclic_invocations);
        }
        return Err(invalid(
            "selected loop function lacks a unique invocation per call",
        ));
    }
    let expected = effects
        .keys()
        .copied()
        .map(SelectedEffect::Helper)
        .chain(memory.keys().copied().map(SelectedEffect::Memory));
    if !graph.selected_effects.iter().copied().eq(expected.clone()) {
        if std::env::var_os("MECH_DIAGNOSTIC_ROUTE").is_some() {
            let required = expected.collect::<BTreeSet<_>>();
            for effect in required.symmetric_difference(&graph.selected_effects) {
                let marker = match effect {
                    SelectedEffect::Memory(site) => site.marker,
                    SelectedEffect::Helper(site) => site.marker,
                };
                eprintln!("compact-stage: unmatched effect {effect:?} at {marker:#x}, selected={}",
                    graph.selected_effects.contains(effect));
            }
        }
        return Err(invalid("selected production facts omit source effects"));
    }
    let mut code = 0;
    let bodies: BTreeSet<_> = graph.completed.keys().map(|&(id, _, _)| id)
        .chain(graph.used_matrix_words.iter().copied())
        .chain(graph.used_dot_products.iter().copied())
        .chain(graph.used_frame_relays.iter().copied()).collect();
    for id in bodies {
        code = add(
            code,
            sizes
                .get(&id)
                .copied()
                .ok_or_else(|| invalid("missing selected body size"))?,
        )?;
    }
    let work = result.path.whole_call.into_values()
        .try_fold(result.path.work, |sum, cost| sum.sum(cost, graph.dag))?;
    Ok(SelectedWork {
        fixed: work.fixed,
        dynamic: work.dynamic,
        stack: result.stack,
        code,
    })
}

#[cfg(test)]
#[path = "production_resource_tests.rs"]
mod tests;
