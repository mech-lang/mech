//! Fold reference-count loads only while the fresh backing's count is known.
//!
//! `Heap::allocate` initializes the first owner word to zero. Its checked,
//! nonempty result is the only seed; writable backing results may instead reuse
//! an owner and are not seeds. Unknown calls and potentially aliasing stores end the
//! proof. No ownership action, allocation, or failure edge is removed here.
use super::{inlining::module_callee, release_stubs::BoundAllocation};
use crate::native_artifact::program::codegen::cfg_cleanup::positive_word;
use cranelift_codegen::{
    Context, dominator_tree::DominatorTree, flowgraph::ControlFlowGraph,
    ir::{
        Block, Function, Inst, InstructionData as Data, MemFlags, Opcode, Value, ValueDef, condcodes::IntCC, types,
    },
};
use cranelift_module::{Linkage, Module, ModuleDeclarations};
use std::collections::{BTreeMap, BTreeSet};

fn allocation(declarations: &ModuleDeclarations, f: &Function, inst: Inst) -> bool {
    let Data::Call {
        opcode: Opcode::Call,
        func_ref,
        ..
    } = f.dfg.insts[inst]
    else {
        return false;
    };
    let Some(id) = module_callee(f, func_ref) else {
        return false;
    };
    let callee = declarations.get_function_decl(id);
    let signature = &f.dfg.signatures[f.dfg.ext_funcs[func_ref].signature];
    callee.linkage == Linkage::Import
        && callee.name.as_deref() == Some("mech_compact_allocate_backing")
        && &callee.signature == signature
        && signature.params.len() == 5
        && signature.returns.len() == 2
        && signature
            .params
            .iter()
            .chain(&signature.returns)
            .all(|p| p.value_type == types::I64)
}

fn positive_literal(f: &Function, value: Value) -> bool {
    let value = f.dfg.resolve_aliases(value);
    let ValueDef::Result(inst, 0) = f.dfg.value_def(value) else {
        return false;
    };
    f.dfg.value_type(value) == types::I64
        && matches!(f.dfg.insts[inst], Data::UnaryImm { opcode: Opcode::Iconst, imm } if imm.bits() != 0)
}

#[derive(Clone, Copy)]
struct Seed {
    allocation: Inst,
    success: Block,
}

fn selected_success(f: &Function, test: Value) -> (Value, bool) {
    let test = f.dfg.resolve_aliases(test);
    let ValueDef::Result(inst, 0) = f.dfg.value_def(test) else { return (test, true) };
    let zero = |value| {
        let ValueDef::Result(inst, 0) = f.dfg.value_def(f.dfg.resolve_aliases(value)) else { return false };
        matches!(f.dfg.insts[inst], Data::UnaryImm { opcode: Opcode::Iconst, imm } if imm.bits() == 0)
    };
    let (condition, result) = match f.dfg.insts[inst] {
        Data::IntCompareImm { cond, arg, imm, .. } if imm.bits() == 0 => (cond, arg),
        Data::IntCompare { cond, args: [arg, bound], .. } if zero(bound) => (cond, arg),
        Data::IntCompare { cond, args: [bound, arg], .. } if zero(bound) => (cond, arg),
        _ => return (test, true),
    };
    match condition {
        IntCC::Equal => (result, false),
        IntCC::NotEqual => (result, true),
        _ => (test, true),
    }
}

fn seeds(
    declarations: &ModuleDeclarations,
    f: &Function,
    cfg: &ControlFlowGraph,
    domtree: &DominatorTree,
    frame_allocations: Option<&BTreeMap<Inst, BoundAllocation>>,
) -> BTreeMap<Value, Seed> {
    let selected = frame_allocations.is_some();
    let positive = |value| positive_literal(f, value) || selected && positive_word(f, cfg, value);
    let mut seeds = BTreeMap::new();
    for block in f
        .layout
        .blocks()
        .filter(|&b| domtree.is_reachable(b))
    {
        let Some(branch) = f.layout.last_inst(block) else {
            continue;
        };
        let Data::Brif {
            arg,
            blocks: [yes, no],
            ..
        } = f.dfg.insts[branch]
        else {
            continue;
        };
        let (result, success_on_yes) = if selected { selected_success(f, arg) } else { (arg, true) };
        let [success, failure] = if success_on_yes { [yes, no] } else { [no, yes] };
        let success = success.block(&f.dfg.value_lists);
        if success == failure.block(&f.dfg.value_lists)
            || !cfg.pred_iter(success).map(|p| p.inst).eq([branch])
        {
            continue;
        }
        let ValueDef::Result(call, 0) = f.dfg.value_def(f.dfg.resolve_aliases(result)) else {
            continue;
        };
        let nonempty = if let Some(relay) = frame_allocations.and_then(|relays| relays.get(&call)) {
            relay.stride > 0 && positive(relay.capacity)
        } else if allocation(declarations, f, call) {
            matches!(f.dfg.inst_args(call), [_, capacity, stride, _, _] if positive(*capacity) && positive(*stride))
        } else {
            false
        };
        let [_, owner] = f.dfg.inst_results(call) else {
            continue;
        };
        if nonempty {
            seeds.insert(
                *owner,
                Seed {
                    allocation: call,
                    success,
                },
            );
        }
    }
    seeds
}

type Point = (Block, Option<Inst>);

struct Query<'a> {
    declarations: &'a ModuleDeclarations,
    f: &'a Function,
    cfg: &'a ControlFlowGraph,
    domtree: &'a DominatorTree,
    owner: Value,
    seed: Seed,
    remaining: usize,
    active: BTreeSet<Point>,
    memo: BTreeMap<Point, Option<u64>>,
}

impl Query<'_> {
    fn integer(&mut self, value: Value, depth: usize) -> Option<u64> {
        self.remaining = self.remaining.checked_sub(1)?;
        if depth == 16 {
            return None;
        }
        let f = self.f;
        let value = f.dfg.resolve_aliases(value);
        if f.dfg.value_type(value) != types::I64 {
            return None;
        }
        let ValueDef::Result(inst, 0) = f.dfg.value_def(value) else {
            return None;
        };
        match f.dfg.insts[inst] {
            Data::UnaryImm {
                opcode: Opcode::Iconst,
                imm,
            } => Some(imm.bits() as u64),
            Data::BinaryImm64 {
                opcode: Opcode::IaddImm,
                arg,
                imm,
            } => Some(
                self.integer(arg, depth + 1)?
                    .wrapping_add(imm.bits() as u64),
            ),
            _ => None,
        }
    }

    fn before(&mut self, point: Point, depth: usize) -> Option<u64> {
        if depth == 128 {
            return None;
        }
        if let Some(result) = self.memo.get(&point) {
            return *result;
        }
        if !self.active.insert(point) {
            return None;
        }
        let result = self.scan(point, depth);
        self.active.remove(&point);
        self.memo.insert(point, result);
        result
    }

    fn scan(&mut self, (block, mut cursor): Point, depth: usize) -> Option<u64> {
        while let Some(inst) = cursor {
            self.remaining = self.remaining.checked_sub(1)?;
            if inst == self.seed.allocation {
                return Some(0);
            }
            let f = self.f;
            let data = f.dfg.insts[inst];
            let opcode = data.opcode();
            if let Data::Store {
                opcode: Opcode::Store,
                flags,
                args: [value, address],
                offset,
            } = data
                && flags == MemFlags::new()
                && offset == 0.into()
                && f.dfg.resolve_aliases(address) == self.owner
            {
                return self.integer(value, 0);
            }
            if opcode.can_store() {
                // Even a syntactically different pointer can alias this word.
                // Stack stores also remain barriers in this first proof.
                return None;
            }
            if opcode.is_call() {
                // Another allocation can update the heap registry, but does
                // not mutate any live owner's reference count or free it.
                if !allocation(self.declarations, f, inst) {
                    return None;
                }
            } else if opcode.other_side_effects() && !opcode.is_branch() {
                return None;
            }
            cursor = f.layout.prev_inst(inst);
        }
        let predecessors = self.cfg
            .pred_iter(block)
            .filter(|p| self.domtree.is_reachable(p.block))
            .map(|p| (p.block, Some(p.inst)))
            .collect::<Vec<_>>();
        let mut known = None;
        for predecessor in predecessors {
            let value = self.before(predecessor, depth + 1)?;
            if known.is_some_and(|earlier| earlier != value) {
                return None;
            }
            known = Some(value);
        }
        known
    }
}

pub(super) struct SelectedCounts<'a> {
    declarations: &'a ModuleDeclarations,
    f: &'a Function,
    cfg: ControlFlowGraph,
    domtree: DominatorTree,
    seeds: BTreeMap<Value, Seed>,
}

impl<'a> SelectedCounts<'a> {
    pub fn new(
        declarations: &'a ModuleDeclarations, context: &'a Context,
        frame_allocations: &BTreeMap<Inst, BoundAllocation>,
    ) -> Self {
        // Summary replay can start from a retained function whose Context
        // came from a different selected alternative. Use this body's edges.
        let f = &context.func;
        let cfg = ControlFlowGraph::with_function(f);
        let domtree = DominatorTree::with_function(f, &cfg);
        let seeds = seeds(declarations, f, &cfg, &domtree, Some(frame_allocations));
        Self { declarations, f, cfg, domtree, seeds }
    }

    pub fn before(&self, inst: Inst, owner: Value) -> Option<u64> {
        let block = self.f.layout.inst_block(inst)?;
        let owner = self.f.dfg.try_resolve_aliases(owner)?;
        let seed = *self.seeds.get(&owner)?;
        if !self.domtree.block_dominates(seed.success, block) {
            return None;
        }
        Query {
            declarations: self.declarations,
            f: self.f,
            cfg: &self.cfg,
            domtree: &self.domtree,
            owner,
            seed,
            remaining: 4096,
            active: BTreeSet::new(),
            memo: BTreeMap::new(),
        }.before((block, self.f.layout.prev_inst(inst)), 0)
    }
}

pub(super) struct FoldedAdoption {
    allocation: Inst,
    allocation_args: [usize; 5],
    frame_args: Option<FrameArgs>,
    owner: usize,
    previous_count: u64,
}

struct FrameArgs {
    heap: usize,
    capacity: usize,
    literal_capacity: Option<u64>,
    geometry: [u64; 3],
}

impl FoldedAdoption {
    pub fn before(
        &self,
        declarations: &ModuleDeclarations,
        context: &Context,
        store: Inst,
        frame_allocations: &BTreeMap<Inst, BoundAllocation>,
    ) -> Option<u64> {
        let f = &context.func;
        let allocation_block = f.layout.inst_block(self.allocation)?;
        f.layout.inst_block(store)?;
        let relay = frame_allocations.get(&self.allocation);
        if (relay.is_none() && !allocation(declarations, f, self.allocation))
            || !context.domtree.dominates(self.allocation, store, &f.layout)
        {
            if context.want_disasm
                && let Data::Call { func_ref, .. } = f.dfg.insts[self.allocation]
                && let Some(callee) = module_callee(f, func_ref)
            {
                let name = &declarations.get_function_decl(callee).name;
                eprintln!("compact-stage: folded allocation via {name:?}: {}", f.dfg.display_inst(self.allocation));
            }
            return None;
        }
        let branch = f.layout.last_inst(allocation_block)?;
        let Data::Brif { arg, blocks, .. } = f.dfg.insts[branch] else {
            return None;
        };
        let (tested, nonzero_on_yes) = selected_success(f, arg);
        let [yes, no] = blocks.map(|destination| destination.block(&f.dfg.value_lists));
        let success = if nonzero_on_yes { yes } else { no };
        if yes == no
            || f.dfg.try_resolve_aliases(tested) != f.dfg.inst_results(self.allocation).first().copied()
            || !context.cfg.pred_iter(success).map(|incoming| incoming.inst).eq([branch])
            || !context.domtree.dominates(success, store, &f.layout)
        {
            return None;
        }
        let same_word = |expected, actual| {
            context.observed_value(expected).zip(f.dfg.try_resolve_aliases(actual))
                .is_some_and(|(expected, actual)| expected == actual)
        };
        let args_match = if let Some(relay) = relay {
            let expected = self.frame_args.as_ref()?;
            let capacity = super::allocation_stubs::constant(f, relay.capacity);
            let stride = relay.stride as u64;
            same_word(expected.heap, relay.heap)
                && (same_word(expected.capacity, relay.capacity)
                    || capacity.is_some() && capacity == expected.literal_capacity)
                && expected.geometry == [stride, stride, u64::from(relay.zeroed)]
        } else {
            self.allocation_args.into_iter().zip(f.dfg.inst_args(self.allocation))
                .all(|(expected, &actual)| same_word(expected, actual))
        };
        if !args_match {
            return None;
        }
        let Data::Store { opcode: Opcode::Store, args: [value, address], flags, offset } =
            f.dfg.insts[store]
        else {
            return None;
        };
        let ValueDef::Result(literal, 0) = f.dfg.value_def(f.dfg.try_resolve_aliases(value)?) else {
            return None;
        };
        let Data::UnaryImm { opcode: Opcode::Iconst, imm } = f.dfg.insts[literal] else {
            return None;
        };
        (offset == 0.into() && flags == MemFlags::new()
            && same_word(self.owner, address)
            && imm.bits() as u64 == self.previous_count.checked_add(1)?)
            .then_some(self.previous_count)
    }
}

fn bind_adoption(
    context: &mut Context,
    load: Inst,
    owner: Value,
    seed: Seed,
    previous_count: u64,
) -> Option<(Inst, FoldedAdoption)> {
    use super::checked_entry::production_marks::AllocationOwner;

    let f = &context.func;
    let mark = f.srcloc(seed.allocation);
    if AllocationOwner::Refcount.location(mark)? != f.srcloc(load) {
        return None;
    }
    let adopt = AllocationOwner::Adopt.location(mark)?;
    let mut candidate = f.layout.next_inst(load);
    let store = loop {
        let inst = candidate?;
        let opcode = f.dfg.insts[inst].opcode();
        if opcode.can_store() {
            break inst;
        }
        if opcode.is_call() || opcode.is_branch() || opcode.can_trap() {
            return None;
        }
        candidate = f.layout.next_inst(inst);
    };
    let Data::Store { opcode: Opcode::Store, args: [value, address], flags, offset } =
        f.dfg.insts[store]
    else {
        return None;
    };
    let ValueDef::Result(add, 0) = f.dfg.value_def(f.dfg.try_resolve_aliases(value)?) else {
        return None;
    };
    if f.srcloc(store) != adopt || f.dfg.try_resolve_aliases(address)? != owner
        || offset != 0.into() || flags != MemFlags::new()
        || !matches!(f.dfg.insts[add], Data::BinaryImm64 { opcode: Opcode::IaddImm, arg, imm }
            if imm.bits() == 1 && f.dfg.try_resolve_aliases(arg) == Some(f.dfg.first_result(load)))
    {
        return None;
    }
    let args: [Value; 5] = f.dfg.inst_args(seed.allocation).try_into().ok()?;
    let geometry = [args[2], args[3], args[4]].map(|word| super::allocation_stubs::constant(f, word));
    let literal_capacity = super::allocation_stubs::constant(f, args[1]);
    // The ordinary frame relay replaces five positions with just capacity.
    // Keep its original heap and literal words outside positional observers.
    let frame_args = if let [Some(stride), Some(alignment), Some(zeroed)] = geometry {
        Some(FrameArgs {
            heap: context.observe_value(args[0]),
            capacity: context.observe_value(args[1]),
            literal_capacity,
            geometry: [stride, alignment, zeroed],
        })
    } else {
        None
    };
    let allocation_args = core::array::from_fn(|operand| {
        context.observe_operand(seed.allocation, operand, args[operand])
    });
    let owner = context.observe_operand(store, 1, owner);
    Some((store, FoldedAdoption { allocation: seed.allocation, allocation_args, frame_args, owner, previous_count }))
}

pub(super) fn fold<M: Module>(
    module: &M,
    context: &mut Context,
    mut adoptions: Option<&mut BTreeMap<Inst, FoldedAdoption>>,
) -> (usize, usize) {
    context.flowgraph();
    let seeds = seeds(module.declarations(), &context.func, &context.cfg, &context.domtree, None);
    let f = &context.func;
    let loads = f
        .layout
        .blocks()
        .filter(|&b| context.domtree.is_reachable(b))
        .flat_map(|b| f.layout.block_insts(b).map(move |inst| (b, inst)))
        .filter_map(|(block, inst)| {
            let Data::Load {
                opcode: Opcode::Load,
                flags,
                arg,
                offset,
            } = f.dfg.insts[inst]
            else {
                return None;
            };
            let owner = f.dfg.resolve_aliases(arg);
            let seed = *seeds.get(&owner)?;
            (flags == MemFlags::new()
                && offset == 0.into()
                && f.dfg.value_type(f.dfg.first_result(inst)) == types::I64
                && context.domtree.block_dominates(seed.success, block))
            .then_some((block, inst, owner, seed))
        })
        .collect::<Vec<_>>();
    let mut folded = 0;
    for (block, inst, owner, seed) in loads {
        let mut query = Query {
            declarations: module.declarations(),
            f: &context.func,
            cfg: &context.cfg,
            domtree: &context.domtree,
            owner,
            seed,
            remaining: 4096,
            active: BTreeSet::new(),
            memo: BTreeMap::new(),
        };
        let point = (block, query.f.layout.prev_inst(inst));
        if let Some(count) = query.before(point, 0) {
            if let Some(adoptions) = &mut adoptions
                && let Some((store, proof)) = bind_adoption(context, inst, owner, seed, count)
            {
                adoptions.insert(store, proof);
            }
            context.func.dfg.insts[inst] = Data::UnaryImm {
                opcode: Opcode::Iconst,
                imm: (count as i64).into(),
            };
            folded += 1;
        }
    }
    (seeds.len(), folded)
}

#[cfg(all(
    test,
    target_family = "unix",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
#[path = "tests.rs"]
mod tests;
