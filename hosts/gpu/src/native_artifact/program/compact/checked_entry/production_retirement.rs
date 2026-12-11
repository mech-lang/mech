//! Bind ordinary last-use retirement to the exact owner selected by the emitter.
use super::{
    invalid,
    production_marks,
    production_operands::Operand,
    production_spans::bind_retirement,
    production_values::Words,
    resources::{
        production::Helper,
        production_owner_operands::{guarded_by, publication_guard, reaching_count, same_owner},
    },
};
use crate::native_artifact::{
    NativeCompileError,
    program::compact::{inlining::module_callee, release_stubs::BoundRelease},
};
use cranelift_codegen::{Context, ir::{self, InstBuilder, InstructionData, MemFlags, Opcode, types}};
use cranelift_module::{Linkage, ModuleDeclarations};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct Retirement<W> {
    pub id: u32,
    pub source: u32,
    pub scope: Option<u32>,
    pub word: W,
    pub group: Vec<W>,
    pub inline: [Option<ir::Inst>; 2],
    pub call: ir::Inst,
    pub guard: Option<ir::Inst>,
}

pub(in crate::native_artifact::program::compact) struct OwnerObservation {
    owner: usize,
    captured_heap: Option<usize>,
    null_at_lowering: bool,
}

pub(in crate::native_artifact::program::compact) struct CapturedRetirement {
    retirement: Retirement<ir::Value>,
    heap: ir::Value,
}

#[derive(Clone, Copy)]
pub(super) struct SelectedRetirement {
    pub memory: [bool; 2],
    pub release: Option<Helper>,
}

impl<W> Retirement<W> {
    fn instructions(&self) -> impl Iterator<Item = ir::Inst> {
        self.inline.into_iter().flatten().chain([self.call])
    }

    pub fn remains_in(&self, function: &ir::Function) -> bool {
        self.instructions().any(|inst| function.layout.inst_block(inst).is_some())
    }

    fn map<T>(self, mut bind: impl FnMut(W) -> Option<T>) -> Option<Retirement<T>> {
        Some(Retirement {
            id: self.id,
            source: self.source,
            scope: self.scope,
            word: bind(self.word)?,
            group: self.group.into_iter().map(bind).collect::<Option<_>>()?,
            inline: self.inline,
            call: self.call,
            guard: self.guard,
        })
    }
}

impl Retirement<ir::Value> {
    pub fn group(
        f: &mut ir::Function,
        id: usize,
        (source, scope): (u32, Option<u32>),
        owners: &[ir::Value],
        call: ir::Inst,
        guard: ir::Inst,
    ) -> Result<Self, NativeCompileError> {
        let id = u32::try_from(id).map_err(|_| invalid("retirement identity overflows"))?;
        let markers = production_marks::retirement(id)
            .ok_or_else(|| invalid("retirement identity exceeds the production range"))?;
        let (&word, rest) = owners.split_first().ok_or_else(|| invalid("owner group is empty"))?;
        f.set_srcloc(call, markers[2]);
        Ok(Self { id, source, scope, word, group: rest.to_vec(), inline: [None; 2], call, guard: Some(guard) })
    }

    pub fn before_compaction(self, f: &ir::Function) -> Result<Retirement<Words<1>>, NativeCompileError> {
        self.map(|owner| Words::before_compaction(f, [owner]))
            .ok_or_else(|| invalid("last-use retirement lost its current owner word"))
    }
}

impl Retirement<Words<1>> {
    pub fn observe(self, context: &mut Context) -> Result<Retirement<OwnerObservation>, NativeCompileError> {
        for at in self.instructions() {
            context.observe_pruning(at);
        }
        let release = self.call;
        self.map(|words| {
            let [owner] = words.after_compaction(&context.func)?;
            let null_at_lowering = Operand::selected_in(&context.func, &context.cfg, owner, &BTreeMap::new())
                == Some(Operand::Constant(0));
            Some(OwnerObservation {
                owner: context.observe_scoped_value(release, owner),
                captured_heap: None,
                null_at_lowering,
            })
        })
        .ok_or_else(|| invalid("last-use retirement lost its compacted owner word"))
    }
}

impl Retirement<OwnerObservation> {
    /// The validated helper replaces both inline memory effects. Its call
    /// remains observed, including when a later CFG pass prunes the block.
    pub fn bind_shared(&mut self, replacements: &BTreeMap<ir::Inst, [ir::Inst; 2]>) -> Result<(), NativeCompileError> {
        if let Some(&pair) = replacements.get(&self.call) {
            if self.inline != pair.map(Some) || !self.group.is_empty() {
                return Err(invalid("shared owner release changed its exact reference-count operations"));
            }
            self.inline = [None; 2];
        }
        Ok(())
    }

    pub fn capture_for_outline(&self, context: &Context) -> Option<CapturedRetirement> {
        let f = &context.func;
        f.layout.inst_block(self.call)?;
        let (&heap, owners) = f.dfg.inst_args(self.call).split_first()?;
        let (&owner, group) = owners.split_first()?;
        let matches = if self.group.is_empty() {
            owners.len() == 1 && same_owner(f, context.observed_value(self.word.owner)?, owner)
        } else {
            self.matches_group(context, owners)
        };
        if Operand::selected(f, heap) != Some(Operand::Parameter(0)) || !matches {
            return None;
        }
        let mut retirement = Retirement {
            id: self.id,
            source: self.source,
            scope: self.scope,
            word: owner,
            group: group.to_vec(),
            inline: self.inline.map(|inst| inst.filter(|&inst| f.layout.inst_block(inst).is_some())),
            call: self.call,
            guard: self.guard,
        };
        retirement.guard = retirement.guard.filter(|&guard| f.layout.inst_block(guard).is_some());
        Some(CapturedRetirement { retirement, heap })
    }

    pub fn null_guard_owner(&self, context: &Context) -> Option<(ir::Inst, ir::Value)> {
        if !self.group.is_empty() {
            return None;
        }
        let guard = self.guard?;
        let owner = context.observed_value(self.word.owner)?;
        let f = &context.func;
        f.layout.inst_block(guard)?;
        let InstructionData::Brif { arg, .. } = f.dfg.insts[guard] else { return None };
        let arg = f.dfg.try_resolve_aliases(arg)?;
        let same_zero = Operand::selected(f, arg) == Some(Operand::Constant(0))
            && Operand::selected(f, owner) == Some(Operand::Constant(0));
        (f.dfg.value_type(arg) == types::I64 && (same_owner(f, owner, arg) || same_zero))
            .then_some((guard, arg))
    }

    /// Discard the source retirement arm only when every current incoming
    /// value, including any carried loop value, leaves its exact owner null.
    pub fn prune_null_guard(&self, context: &mut Context, empty: &BTreeSet<ir::Value>) -> bool {
        let Some((guard, owner)) = self.null_guard_owner(context) else { return false };
        if !empty.contains(&owner) {
            return false;
        }
        let f = &mut context.func;
        let InstructionData::Brif { blocks: [_, skip], .. } = f.dfg.insts[guard] else { return false };
        let target = skip.block(&f.dfg.value_lists);
        let args = skip.args(&f.dfg.value_lists).collect::<Vec<_>>();
        f.dfg.replace(guard).jump(target, &args);
        true
    }

    pub(super) fn describe(&self, context: &Context) -> String {
        let f = &context.func;
        let operations = self.instructions().chain(self.guard).map(|at| {
            match f.layout.inst_block(at) {
                Some(block) => format!("{at} in {block}: {}", f.dfg.display_inst(at)),
                None => format!("{at} absent, unreachable={}", context.was_pruned_unreachable(at)),
            }
        }).collect::<Vec<_>>();
        format!("current owner {:?}, {operations:?}", context.observed_value(self.word.owner))
    }

    fn matches_group(&self, context: &Context, actual: &[ir::Value]) -> bool {
        let f = &context.func;
        let is_null = |owner| Operand::selected(f, owner) == Some(Operand::Constant(0));
        let mut actual = actual.iter().copied().filter(|&owner| !is_null(owner));
        let expected = std::iter::once(&self.word).chain(&self.group);
        for owner in expected {
            let current = context.observed_value(owner.owner);
            if owner.null_at_lowering || current.is_some_and(is_null) {
                continue;
            }
            if !current.zip(actual.next()).is_some_and(|(expected, selected)| same_owner(f, expected, selected)) {
                return false;
            }
        }
        actual.next().is_none()
    }

    fn bind_group(
        &self,
        context: &Context,
        declarations: &ModuleDeclarations,
        relays: &BTreeMap<ir::Inst, BoundRelease>,
    ) -> Option<Option<SelectedRetirement>> {
        let f = &context.func;
        let Some(_) = f.layout.inst_block(self.call) else {
            return (context.was_pruned_unreachable(self.call) || self.matches_group(context, &[])).then_some(None);
        };
        let InstructionData::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[self.call]
        else {
            let empty = f.dfg.inst_results(self.call).first().is_some_and(|&value| {
                Operand::selected(f, value) == Some(Operand::Constant(0))
            });
            return (empty && self.matches_group(context, &[])).then_some(None);
        };
        if f.srcloc(self.call) != production_marks::retirement(self.id)?[2] {
            return None;
        }
        let (target, heap, owners) = if let Some(relay) = relays.get(&self.call) {
            (relay.provider, relay.heap, f.dfg.inst_args(self.call))
        } else {
            let (&heap, owners) = f.dfg.inst_args(self.call).split_first()?;
            (module_callee(f, func_ref)?, heap, owners)
        };
        let current_heap = if let Some(expected) = self.word.captured_heap {
            f.dfg.try_resolve_aliases(heap) == context.observed_value(expected)
        } else {
            Operand::selected(f, heap) == Some(Operand::Parameter(0))
        };
        let entry = declarations.get_function_decl(target);
        let release = match (entry.linkage, entry.name.as_deref(), owners.len()) {
            (Linkage::Import, Some("mech_compact_release_nullable"), 1) => Helper::ReleaseNullable,
            (Linkage::Import, Some("mech_compact_release_two"), 2) => Helper::ReleaseTwo,
            (Linkage::Import, Some("mech_compact_release_three"), 3) => Helper::ReleaseThree,
            (Linkage::Import, Some("mech_compact_release_four"), 4) => Helper::ReleaseFour,
            _ => return None,
        };
        (current_heap && self.matches_group(context, owners))
            .then_some(Some(SelectedRetirement { memory: [false; 2], release: Some(release) }))
    }

    pub(super) fn bind(
        &self,
        context: &Context,
        declarations: Option<&ModuleDeclarations>,
        relays: &BTreeMap<ir::Inst, BoundRelease>,
        count_before: impl Fn(ir::Inst, ir::Value) -> Option<u64>,
        present: impl Fn(ir::Inst, ir::Value) -> bool,
        bound_access: impl Fn(ir::Inst) -> bool,
    ) -> Option<Option<SelectedRetirement>> {
        let f = &context.func;
        if !self.group.is_empty() {
            return self.bind_group(context, declarations?, relays);
        }
        let owner = context.observed_value(self.word.owner);
        if !self.remains_in(f) {
            let null = self.word.null_at_lowering || owner.is_some_and(|owner| {
                Operand::selected(f, owner) == Some(Operand::Constant(0))
            });
            let unreachable = self.instructions().all(|inst| context.was_pruned_unreachable(inst));
            return (null || unreachable).then_some(None);
        }
        let owner = owner?;
        let heap = |value| match self.word.captured_heap {
            Some(expected) => context.observed_value(expected).is_some_and(|expected| {
                f.dfg.try_resolve_aliases(value) == Some(expected)
            }),
            None => Operand::selected(f, value) == Some(Operand::Parameter(0)),
        };
        let markers = production_marks::retirement(self.id)?;
        let current = |value| same_owner(f, owner, value);
        if let Some(release) = bind_retirement(
            context, self.inline, self.call, markers, declarations, relays, heap, current,
        ) {
            return Some(Some(SelectedRetirement { memory: [release == Helper::Free; 2], release: Some(release) }));
        }
        let [load, store] = self.inline.map(|at| at.filter(|&at| f.layout.inst_block(at).is_some()));
        if load.is_some() {
            return None;
        }
        let (access, prior) = if let Some(store) = store {
            let (count, expression) = forwarded_decrement(
                context, store, markers[1], owner, &count_before, &bound_access,
            )?;
            (Some(count), Some(expression))
        } else {
            (None, None)
        };
        let Some(block) = f.layout.inst_block(self.call) else {
            return matches!(prior, Some(Operand::Constant(nonzero)) if nonzero != 0)
                .then_some(Some(SelectedRetirement { memory: [false, true], release: None }));
        };
        if f.srcloc(self.call) != markers[2] {
            return None;
        }
        let InstructionData::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[self.call] else {
            return None;
        };
        let (target, actual_heap, actual_owner) = if let Some(relay) = relays.get(&self.call) {
            (relay.provider, relay.heap, relay.owner)
        } else {
            let &[actual_heap, actual_owner] = f.dfg.inst_args(self.call) else { return None };
            (module_callee(f, func_ref)?, actual_heap, actual_owner)
        };
        let declaration = declarations?.get_function_decl(target);
        if declaration.linkage != Linkage::Import || !heap(actual_heap) || !current(actual_owner) {
            return None;
        }
        let release = match (store, access, declaration.name.as_deref()) {
            (Some(store), Some(count), Some("mech_compact_free")) => {
                let after_zero = publication_guard(f, &context.cfg, block, count, false)
                    .is_some_and(|branch| context.domtree.dominates(store, branch, &f.layout));
                if !after_zero && !(prior == Some(Operand::Constant(0))
                    && context.domtree.dominates(store, self.call, &f.layout))
                {
                    return None;
                }
                Helper::Free
            }
            (None, None, Some("mech_compact_release_owner")) => {
                // The nullable arm was already simplified, so corroborate
                // that the current owner is live at the actual shared call.
                let remaining = present(self.call, actual_owner)
                    || reaching_count(f, &context.cfg, self.call, actual_owner)
                        .is_some_and(|(at, _)| bound_access(at));
                if !remaining {
                    return None;
                }
                Helper::ReleaseOwner
            }
            _ => return None,
        };
        Some(Some(SelectedRetirement { memory: [false, store.is_some()], release: Some(release) }))
    }
}

fn forwarded_decrement(
    context: &Context,
    store: ir::Inst,
    marker: ir::SourceLoc,
    owner: ir::Value,
    count_before: impl Fn(ir::Inst, ir::Value) -> Option<u64>,
    bound_access: impl Fn(ir::Inst) -> bool,
) -> Option<(ir::Value, Operand)> {
    let f = &context.func;
    let block = f.layout.inst_block(store)?;
    let InstructionData::Store { opcode: Opcode::Store, flags, args: [count, pointer], offset } =
        f.dfg.insts[store] else { return None };
    if flags != MemFlags::new() || offset != 0.into() || f.dfg.ctrl_typevar(store) != types::I64
        || f.srcloc(store) != marker || !same_owner(f, owner, pointer)
    {
        return None;
    }
    let mut roots = BTreeMap::new();
    let previous = if let Some(previous) = count_before(store, pointer) {
        Operand::Constant(i64::try_from(previous).ok()?)
    } else {
        let (access, prior) = reaching_count(f, &context.cfg, store, pointer)?;
        if !bound_access(access) {
            guarded_by(f, &context.cfg, block, true, |tested| same_owner(f, owner, tested))?;
        }
        let prior = f.dfg.try_resolve_aliases(prior)?;
        let expression = Operand::selected(f, prior).unwrap_or(Operand::CurrentWord(prior));
        roots.insert(prior, expression.clone());
        expression
    };
    let expected = Operand::add(previous, Operand::Constant(-1));
    let selected = Operand::selected_with(f, count, &roots)?;
    (selected == expected || super::production_reads::linear_address(selected)
        == super::production_reads::linear_address(expected.clone())).then_some((count, expected))
}

impl CapturedRetirement {
    pub fn original_call(&self) -> ir::Inst {
        self.retirement.call
    }

    pub fn transfer(
        &self,
        context: &mut Context,
        instruction: impl Fn(ir::Inst) -> Option<ir::Inst>,
        word: impl Fn(ir::Value) -> Option<ir::Value>,
    ) -> Result<Retirement<OwnerObservation>, NativeCompileError> {
        let missing = || invalid("outlined retirement lost its exact current owner or heap");
        let original = &self.retirement;
        let call = instruction(original.call).ok_or_else(missing)?;
        let map = |source: Option<ir::Inst>| match source {
            Some(source) => instruction(source).map(Some).ok_or_else(missing),
            None => Ok(None),
        };
        let inline = [map(original.inline[0])?, map(original.inline[1])?];
        let owner = word(original.word).ok_or_else(missing)?;
        let group = original.group.iter().copied().map(|owner| word(owner).ok_or_else(missing))
            .collect::<Result<Vec<_>, _>>()?;
        let heap = word(self.heap).ok_or_else(missing)?;
        let f = &context.func;
        let (&actual_heap, owners) = f.dfg.inst_args(call).split_first().ok_or_else(missing)?;
        let heap = f.dfg.try_resolve_aliases(heap).ok_or_else(missing)?;
        if f.dfg.try_resolve_aliases(actual_heap) != Some(heap)
            || owners.len() != group.len() + 1
            || !std::iter::once(owner).chain(group.iter().copied()).zip(owners)
                .all(|(expected, &actual)| same_owner(f, expected, actual))
        {
            return Err(missing());
        }
        for at in inline.into_iter().flatten().chain([call]) {
            context.observe_pruning(at);
        }
        let heap = context.observe_scoped_value(call, heap);
        let mut observe = |owner| OwnerObservation {
            owner: context.observe_scoped_value(call, owner),
            captured_heap: Some(heap),
            null_at_lowering: Operand::selected(&context.func, owner) == Some(Operand::Constant(0)),
        };
        Ok(Retirement {
            id: original.id,
            source: original.source,
            scope: original.scope,
            word: observe(owner),
            group: group.into_iter().map(observe).collect(),
            inline,
            call,
            guard: original.guard.and_then(instruction),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn pruned_shared_retirement_requires_its_exact_fusion_and_unreachable_call() {
        let mut context = Context::new();
        context.func.signature.params.push(AbiParam::new(types::I64));
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let [entry, retire, done] = core::array::from_fn(|_| b.create_block());
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let owner = b.block_params(entry)[0];
        let guard = b.ins().brif(owner, retire, &[], done, &[]);
        b.switch_to_block(retire);
        let value = b.ins().load(types::I64, MemFlags::new(), owner, 0);
        let ir::ValueDef::Result(load, 0) = b.func.dfg.value_def(value) else { unreachable!() };
        let store = b.ins().store(MemFlags::new(), value, owner, 0);
        let release = b.ins().jump(done, &[]);
        b.switch_to_block(done);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let mut retirement = Retirement {
            id: 0, source: 0, scope: None,
            word: OwnerObservation { owner: context.observe_value(owner), captured_heap: None, null_at_lowering: false },
            group: Vec::new(), inline: [Some(load), Some(store)], call: release, guard: Some(guard),
        };
        for at in retirement.instructions() {
            context.observe_pruning(at);
        }
        let absent = |proof: &Retirement<OwnerObservation>, context: &Context| {
            matches!(proof.bind(context, None, &BTreeMap::new(), |_, _| None, |_, _| false, |_| false), Some(None))
        };
        context.func.layout.remove_inst(store);
        context.func.layout.remove_inst(load);
        let mut omitted = context.clone_for_recompile();
        omitted.func.layout.remove_inst(release);
        context.func.dfg.replace(guard).jump(done, &[]);
        context.flowgraph();
        let flags = cranelift_codegen::settings::Flags::new(cranelift_codegen::settings::builder());
        context.eliminate_unreachable_code(&flags).unwrap();
        assert!(!absent(&retirement, &context));
        assert!(retirement.bind_shared(&BTreeMap::from([(release, [store, load])])).is_err());
        retirement.bind_shared(&BTreeMap::from([(release, [load, store])])).unwrap();
        assert!(absent(&retirement, &context));
        assert!(!absent(&retirement, &omitted));
    }

    #[test]
    fn grouped_retirement_preserves_owner_order_and_multiplicity() {
        let mut context = Context::new();
        context.func.signature.params.extend([AbiParam::new(types::I64); 3]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [first, last, wrong]: [_; 3] = b.block_params(entry).try_into().unwrap();
        let zero = b.ins().iconst(types::I64, 0);
        let exit = b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let mut observe = |value, null_at_lowering| OwnerObservation {
            owner: context.observe_value(value), captured_heap: None, null_at_lowering,
        };
        let anchor = Retirement {
            id: 0, source: 0, scope: None, word: observe(first, false),
            group: vec![observe(zero, true), observe(last, false), observe(first, false)],
            inline: [None; 2], call: exit, guard: None,
        };
        assert!(anchor.matches_group(&context, &[first, zero, last, first]));
        assert!(anchor.matches_group(&context, &[first, last, first]));
        for actual in [&[last, first, first][..], &[first, last], &[first, wrong, first]] {
            assert!(!anchor.matches_group(&context, actual));
        }
    }

    #[test]
    fn a_retirement_arm_is_empty_only_when_each_carried_owner_is_zero() {
        use crate::native_artifact::program::codegen::cfg_cleanup::zero_words;
        for live_carry in [false, true] {
            let mut context = Context::new();
            context.func.signature.params.extend([AbiParam::new(types::I64); 2]);
            let mut builder = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let [entry, loop_, retire, step, done] = core::array::from_fn(|_| b.create_block());
            let owner = b.append_block_param(loop_, types::I64);
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let [live, more]: [_; 2] = b.block_params(entry).try_into().unwrap();
            let zero = b.ins().iconst(types::I64, 0);
            b.ins().jump(loop_, &[zero.into()]);
            b.switch_to_block(loop_);
            let guard = b.ins().brif(owner, retire, &[], step, &[]);
            b.switch_to_block(retire);
            let release = b.ins().jump(step, &[]);
            b.switch_to_block(step);
            let carried = if live_carry { live } else { owner };
            b.ins().brif(more, loop_, &[carried.into()], done, &[]);
            b.switch_to_block(done);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();

            context.flowgraph();
            let empty = zero_words(&context, &BTreeSet::from([owner]));
            let retirement = Retirement {
                id: 0, source: 0, scope: None,
                word: OwnerObservation { owner: context.observe_value(owner), captured_heap: None, null_at_lowering: false },
                group: Vec::new(),
                inline: [None; 2], call: release, guard: Some(guard),
            };
            assert_eq!(retirement.prune_null_guard(&mut context, &empty), !live_carry);
            context.flowgraph();
            assert_eq!(context.domtree.is_reachable(retire), live_carry);
        }
    }

    #[test]
    fn forwarded_decrement_requires_the_same_guarded_owner_and_previous_count() {
        for (change_owner, change_count) in [(false, false), (true, false), (false, true)] {
            let mut context = Context::new();
            context.func.signature.params.extend([AbiParam::new(types::I64); 3]);
            let mut builder = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let [entry, update, done] = core::array::from_fn(|_| b.create_block());
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let [owner, other, count]: [_; 3] = b.block_params(entry).try_into().unwrap();
            b.ins().brif(owner, update, &[], done, &[]);
            b.switch_to_block(update);
            let increment = b.ins().iadd_imm(count, 1);
            let original = b.ins().store(MemFlags::new(), increment, owner, 0);
            let actual = if change_count { increment } else { count };
            let pointer = if change_owner { other } else { owner };
            let selected = b.ins().store(MemFlags::new(), actual, pointer, 0);
            let marker = production_marks::retirement(0).unwrap()[1];
            b.func.set_srcloc(selected, marker);
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            context.flowgraph();

            let proof = forwarded_decrement(&context, selected, marker, owner, |_, _| None, |at| at == original);
            assert_eq!(proof.is_some(), !change_owner && !change_count);
        }
    }

    #[test]
    fn only_a_proven_null_current_owner_loses_its_release_edge() {
        for change_guard in [false, true] {
            let mut context = Context::new();
            context.func.signature.params.push(AbiParam::new(types::I64));
            let mut builder = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let entry = b.create_block();
            let retire = b.create_block();
            let done = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let live = b.block_params(entry)[0];
            let zero = b.ins().iconst(types::I64, 0);
            let tested = if change_guard { live } else { zero };
            let guard = b.ins().brif(tested, retire, &[], done, &[]);
            b.switch_to_block(retire);
            let exit = b.ins().jump(done, &[]);
            b.switch_to_block(done);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();

            let word = OwnerObservation {
                owner: context.observe_value(zero),
                captured_heap: None,
                null_at_lowering: true,
            };
            let retirement = Retirement {
                id: 0,
                source: 0,
                scope: None,
                word,
                group: Vec::new(),
                inline: [None; 2],
                call: exit,
                guard: Some(guard),
            };
            assert_eq!(retirement.prune_null_guard(&mut context, &BTreeSet::from([zero])), !change_guard);
            context.flowgraph();
            assert_eq!(context.domtree.is_reachable(retire), change_guard);
        }
    }
}
