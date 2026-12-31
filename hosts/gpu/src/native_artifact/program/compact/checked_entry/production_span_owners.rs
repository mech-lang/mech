//! Bind the retained owner transfer of an append to the two current rows.

use super::super::{
    production_marks::span_owner,
    production_operands::Operand,
    production_values::Words,
    resources::{
        production::Helper,
        production_owner_operands::{dominating_owner_guard, guarded_by, owner_when_changed, publication_guard, uninterrupted},
    },
};
use crate::native_artifact::program::compact::{
    checked_traversals::OutlineProjection, inlining::module_callee, release_stubs::BoundRelease,
};
use cranelift_codegen::{
    Context,
    ir::{self, InstructionData, MemFlags, Opcode, types},
};
use cranelift_module::{Linkage, ModuleDeclarations};
use std::collections::BTreeMap;

pub(in crate::native_artifact::program::compact) struct OwnerObservations {
    current: [Option<[usize; 2]>; 2],
    captured_heap: Option<usize>,
}

pub(in crate::native_artifact::program::compact) struct CapturedOwners {
    site: u32,
    retain: [Option<ir::Inst>; 2],
    retire: [Option<ir::Inst>; 3],
    current: [Option<[ir::Value; 2]>; 2],
    heap: Option<ir::Value>,
}

impl CapturedOwners {
    pub fn instructions(&self) -> impl Iterator<Item = ir::Inst> + '_ {
        self.retain.into_iter().chain(self.retire).flatten()
    }

    pub fn transfer(&self, context: &mut Context, map: &OutlineProjection<'_>) -> Option<SpanOwners<OwnerObservations>> {
        let project = |inst: Option<ir::Inst>| match inst {
            Some(at) => (map.instruction)(at).map(Some),
            None => Some(None),
        };
        let [Some(a), Some(b)] = self.retain.map(project) else { return None };
        let [Some(load), Some(store), Some(call)] = self.retire.map(project) else { return None };
        for at in [a, b, load, store, call].into_iter().flatten() {
            context.observe_pruning(at);
        }
        let mut current = [None; 2];
        for (target, (words, effect)) in current.iter_mut().zip(self.current.into_iter().zip([a, call])) {
            if let Some(words) = words {
                let [Some(old), Some(new)] = words.map(map.word) else { return None };
                let at = effect?;
                *target = Some([old, new].map(|word| context.observe_scoped_value(at, word)));
            }
        }
        let captured_heap = match self.heap {
            Some(heap) => {
                let local = (map.word)(heap)?;
                let at = call?;
                let actual = *context.func.dfg.inst_args(at).first()?;
                let f = &context.func;
                if f.dfg.try_resolve_aliases(actual)? != f.dfg.try_resolve_aliases(local)? {
                    return None;
                }
                Some(context.observe_operand(at, 0, local))
            }
            None => None,
        };
        Some(SpanOwners {
            site: self.site, retain: [a, b], retire: [load, store, call],
            words: OwnerObservations { current, captured_heap },
        })
    }
}


#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program::compact::checked_entry) struct OwnerTransfer {
    pub retain: bool,
    pub release: Option<Helper>,
}

pub(in crate::native_artifact::program::compact) struct SpanOwners<W> {
    pub site: u32,
    pub words: W,
    pub retain: [Option<ir::Inst>; 2],
    pub retire: [Option<ir::Inst>; 3],
}

impl SpanOwners<[ir::Value; 2]> {
    pub(in crate::native_artifact::program::compact) fn before_compaction(self, f: &ir::Function) -> Option<SpanOwners<Words<2>>> {
        self.map(|words| Words::before_compaction(f, words))
    }
}

impl SpanOwners<Words<2>> {
    pub(in crate::native_artifact::program::compact) fn observe(self, context: &mut Context) -> Option<SpanOwners<OwnerObservations>> {
        for at in self.instructions() {
            context.observe_pruning(at);
        }
        let effects = [self.retain[0]?, self.retire[2]?];
        self.map(|words| {
            let words = words.after_compaction(&context.func)?;
            let current = effects.map(|effect| Some(words.map(|word| context.observe_scoped_value(effect, word))));
            Some(OwnerObservations { current, captured_heap: None })
        })
    }
}

impl<W> SpanOwners<W> {
    pub fn instructions(&self) -> impl Iterator<Item = ir::Inst> + '_ {
        self.retain.into_iter().chain(self.retire).flatten()
    }

    fn map<T>(self, transform: impl FnOnce(W) -> Option<T>) -> Option<SpanOwners<T>> {
        Some(SpanOwners {
            site: self.site,
            words: transform(self.words)?,
            retain: self.retain,
            retire: self.retire,
        })
    }
}

impl SpanOwners<OwnerObservations> {
    fn present_words(&self, context: &Context) -> [[Option<ir::Value>; 2]; 2] {
        self.words.current.map(|pair| pair.map_or([None; 2], |pair| pair.map(|index| context.observed_value(index))))
    }

    fn omitted(context: &Context, effects: &[Option<ir::Inst>], pair: [Option<ir::Value>; 2], lane: usize) -> bool {
        let f = &context.func;
        effects.iter().flatten().all(|&inst| f.layout.inst_block(inst).is_none())
            && (effects.iter().flatten().all(|&inst| context.was_pruned_unreachable(inst))
                || pair[0].is_some() && pair[0] == pair[1]
                || pair[lane].and_then(|value| Operand::selected(f, value)) == Some(Operand::Constant(0)))
    }

    pub fn capture_outline(&self, context: &Context) -> Option<CapturedOwners> {
        let f = &context.func;
        let [acquire, release] = self.present_words(context);
        let words = |pair: [Option<ir::Value>; 2]| match pair {
            [Some(old), Some(new)] => Some([old, new]),
            _ => None,
        };
        let mut current = [None; 2];
        let retain = if Self::omitted(context, &self.retain, acquire, 1) {
            [None; 2]
        } else {
            current[0] = Some(words(acquire)?);
            let [Some(load), Some(store)] = self.retain else { return None };
            f.layout.inst_block(load)?;
            f.layout.inst_block(store)?;
            [Some(load), Some(store)]
        };
        let mut heap = None;
        let retire = if Self::omitted(context, &self.retire, release, 0) {
            [None; 3]
        } else {
            current[1] = Some(words(release)?);
            let call = self.retire[2]?;
            f.layout.inst_block(call)?;
            let &[selected_heap, _] = f.dfg.inst_args(call) else { return None };
            let selected_heap = f.dfg.try_resolve_aliases(selected_heap)?;
            if Operand::selected(f, selected_heap) != Some(Operand::Parameter(0)) {
                return None;
            }
            heap = Some(selected_heap);
            self.retire.map(|inst| inst.filter(|&at| f.layout.inst_block(at).is_some()))
        };
        Some(CapturedOwners { site: self.site, retain, retire, current, heap })
    }

    pub(in crate::native_artifact::program::compact) fn null_owner_guards(
        &self,
        context: &Context,
    ) -> impl Iterator<Item = ir::Inst> + '_ {
        use crate::native_artifact::program::codegen::cfg_cleanup::exact_integer;
        let f = &context.func;
        [self.retain[0], self.retire[0]].map(|load| {
            let load = load?;
            let block = f.layout.inst_block(load)?;
            let &[owner] = f.dfg.inst_args(load) else { return None };
            if exact_integer(f, owner) != Some(0) {
                return None;
            }
            guarded_by(f, &context.cfg, block, true, |word| exact_integer(f, word) == Some(0))
        }).into_iter().flatten()
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn describe(&self, context: &Context) -> String {
        let f = &context.func;
        let words = self.present_words(context);
        let operations = self.instructions().map(|inst| {
            match f.layout.inst_block(inst) {
                Some(block) => format!("{block}: {}", f.dfg.display_inst(inst)),
                None if context.was_pruned_unreachable(inst) => format!("{inst}: unreachable"),
                None => format!("{inst}: absent"),
            }
        }).collect::<Vec<_>>();
        format!("current owners {words:?}, retained operations {operations:?}")
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn bind(
        &self,
        context: &Context,
        declarations: Option<&ModuleDeclarations>,
        frame_releases: &BTreeMap<ir::Inst, BoundRelease>,
    ) -> Option<OwnerTransfer> {
        let f = &context.func;
        let [acquire, release] = self.present_words(context);
        let [acquire_read, acquire_write, release_read, release_write, release_call] = span_owner(self.site)?;
        let retain = !Self::omitted(context, &self.retain, acquire, 1);
        if retain {
            let [Some(old), Some(new)] = acquire else { return None };
            let [Some(load), Some(store)] = self.retain else { return None };
            if [load, store].into_iter().zip([acquire_read, acquire_write])
                .any(|(inst, location)| f.layout.inst_block(inst).is_none() || f.srcloc(inst) != location)
            {
                return None;
            }
            check_count(context, [load, store], 1, |word| owner_when_changed(f, word, new, old))?;
        }
        let release = if Self::omitted(context, &self.retire, release, 0) {
            None
        } else {
            let [Some(old), Some(new)] = release else { return None };
            let [load, store, call] = self.retire;
            let heap = |heap| match self.words.captured_heap {
                Some(index) => context.observed_value(index).is_some_and(|word| f.dfg.try_resolve_aliases(heap) == Some(word)),
                None => Operand::selected(f, heap) == Some(Operand::Parameter(0)),
            };
            let released = |word| owner_when_changed(f, word, old, new);
            Some(bind_retirement(
                context, [load, store], call?, [release_read, release_write, release_call],
                declarations, frame_releases, heap, released,
            )?)
        };
        Some(OwnerTransfer { retain, release })
    }
}

pub(in crate::native_artifact::program::compact::checked_entry) fn bind_retirement(
    context: &Context,
    inline: [Option<ir::Inst>; 2],
    call: ir::Inst,
    [read, write, release]: [ir::SourceLoc; 3],
    declarations: Option<&ModuleDeclarations>,
    frame_releases: &BTreeMap<ir::Inst, BoundRelease>,
    heap_matches: impl Fn(ir::Value) -> bool,
    released: impl Fn(ir::Value) -> bool,
) -> Option<Helper> {
    let f = &context.func;
    let block = f.layout.inst_block(call)?;
    if f.srcloc(call) != release {
        return None;
    }
    let InstructionData::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[call]
    else { return None };
    let inline = inline.map(|at| at.filter(|&at| f.layout.inst_block(at).is_some()));
    let (target, heap, owner) = if let Some(relay) = frame_releases.get(&call) {
        (relay.provider, relay.heap, relay.owner)
    } else {
        let &[heap, owner] = f.dfg.inst_args(call) else { return None };
        let callee = module_callee(f, func_ref);
        if let [Some(load), Some(store)] = inline {
            if !heap_matches(heap) || !released(owner)
                || f.srcloc(load) != read || f.srcloc(store) != write
            {
                return None;
            }
            let count = check_count(context, [load, store], -1, released)?;
            let zero = publication_guard(f, &context.cfg, block, count, false)?;
            return context.domtree.dominates(store, zero, &f.layout).then_some(Helper::Free);
        }
        (callee?, heap, owner)
    };
    if inline != [None; 2] || !heap_matches(heap) || !released(owner) {
        return None;
    }
    let provider = declarations?.get_function_decl(target);
    match (provider.linkage, provider.name.as_deref()) {
        (Linkage::Import, Some("mech_compact_release_owner")) => {
            // A private phase can check several owners before the shared
            // releases. Its non-null edge must dominate this exact call.
            dominating_owner_guard(context, block, released)?;
            Some(Helper::ReleaseOwner)
        }
        (Linkage::Import, Some("mech_compact_release_nullable")) => Some(Helper::ReleaseNullable),
        _ => None,
    }
}

pub(in crate::native_artifact::program::compact::checked_entry) fn check_count(
    context: &Context,
    [load, store]: [ir::Inst; 2],
    delta: i64,
    matches_owner: impl Fn(ir::Value) -> bool,
) -> Option<ir::Value> {
    let f = &context.func;
    let InstructionData::Load { opcode: Opcode::Load, flags: load_flags, arg, offset: read_at } =
        f.dfg.insts[load] else { return None };
    let InstructionData::Store {
        opcode: Opcode::Store, flags: store_flags, args: [count, owner], offset: write_at,
    } = f.dfg.insts[store] else { return None };
    if [load_flags, store_flags] != [MemFlags::new(); 2]
        || [read_at, write_at] != [0.into(); 2]
        || [load, store].into_iter().any(|inst| f.dfg.ctrl_typevar(inst) != types::I64)
        || !matches_owner(arg)
        || !matches_owner(owner)
        || !uninterrupted(f, &context.cfg, load, store)
    {
        return None;
    }
    let load_block = f.layout.inst_block(load)?;
    dominating_owner_guard(context, load_block, matches_owner)?;
    let origin = Operand::Read(f.srcloc(load).bits());
    let roots = BTreeMap::from([(f.dfg.first_result(load), origin.clone())]);
    (Operand::selected_with(f, count, &roots)? == Operand::add(origin, Operand::Constant(delta)))
        .then_some(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, ExtFuncData, ExternalName, InstBuilder, Signature, ValueDef, condcodes::IntCC};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn null_owner_pruning_requires_both_select_arms_to_be_zero() {
        let mut context = Context::new();
        let word = AbiParam::new(types::I64);
        context.func.signature.params.extend([word; 2]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let [entry, inspect, done] = core::array::from_fn(|_| b.create_block());
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [test, alternative]: [_; 2] = b.block_params(entry).try_into().unwrap();
        let first = b.ins().iconst(types::I64, 0);
        let second = b.ins().iconst(types::I64, 0);
        let owner = b.ins().select(test, first, second);
        let branch = b.ins().brif(owner, inspect, &[], done, &[]);
        b.switch_to_block(inspect);
        let data = b.ins().load(types::I64, MemFlags::new(), owner, 0);
        let ValueDef::Result(load, 0) = b.func.dfg.value_def(data) else { unreachable!() };
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        context.flowgraph();

        let owner_effects = SpanOwners {
            site: 0,
            words: OwnerObservations { current: [Some([context.observe_value(owner); 2]); 2], captured_heap: None },
            retain: [Some(load); 2],
            retire: [Some(load); 3],
        };
        assert_eq!(owner_effects.null_owner_guards(&context).collect::<Vec<_>>(), [branch; 2]);
        let ValueDef::Result(select, 0) = context.func.dfg.value_def(owner) else { unreachable!() };
        context.func.dfg.replace(select).select(test, first, alternative);
        assert!(owner_effects.null_owner_guards(&context).next().is_none());
    }

    #[test]
    fn shared_release_needs_a_dominating_guard_for_the_same_owner() {
        let mut context = Context::new();
        let word = AbiParam::new(types::I64);
        context.func.signature.params.extend([word; 3]);
        let mut signature = Signature::new(context.func.signature.call_conv);
        signature.params.extend([word; 2]);
        signature.returns.push(word);
        let mut declarations = ModuleDeclarations::default();
        let (provider, _) = declarations
            .declare_function("mech_compact_release_owner", Linkage::Import, &signature).unwrap();
        let name = context.func.declare_imported_user_function(ir::UserExternalName {
            namespace: 0, index: provider.as_u32(),
        });
        let signature = context.func.import_signature(signature);
        let callee = context.func.import_function(ExtFuncData {
            name: ExternalName::user(name), signature, colocated: false, patchable: false,
        });
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let [entry, check_other, release, done] = core::array::from_fn(|_| b.create_block());
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [heap, owner, other]: [_; 3] = b.block_params(entry).try_into().unwrap();
        let guard = b.ins().brif(owner, check_other, &[], done, &[]);
        b.switch_to_block(check_other);
        b.ins().brif(other, release, &[], done, &[]);
        b.switch_to_block(release);
        let call = b.ins().call(callee, &[heap, owner]);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let markers = super::super::super::production_marks::retirement(0).unwrap();
        context.func.set_srcloc(call, markers[2]);
        let bind = |context: &mut Context| {
            context.flowgraph();
            bind_retirement(
                context, [None; 2], call, markers, Some(&declarations), &BTreeMap::new(),
                |value| value == heap, |value| value == owner,
            )
        };
        assert_eq!(bind(&mut context), Some(Helper::ReleaseOwner));
        context.func.dfg.inst_args_mut(call)[1] = other;
        assert_eq!(bind(&mut context), None);
        context.func.dfg.inst_args_mut(call)[1] = owner;
        context.func.dfg.replace(guard).brif(other, check_other, &[], done, &[]);
        assert_eq!(bind(&mut context), None);
        context.func.dfg.replace(guard).brif(owner, check_other, &[], release, &[]);
        assert_eq!(bind(&mut context), None);
        context.func.dfg.replace(guard).brif(owner, done, &[], check_other, &[]);
        assert_eq!(bind(&mut context), None);
    }

    #[test]
    fn append_transfer_rejects_a_stale_owner_and_a_different_decrement() {
        let mut context = Context::new();
        let word = AbiParam::new(types::I64);
        context.func.signature.params.extend([word; 4]);
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
        let [entry, acquire, release_guard, release, free, done] =
            core::array::from_fn(|_| b.create_block());
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let &[heap, old, new, stale] = b.block_params(entry) else { unreachable!() };
        let same = b.ins().icmp(IntCC::Equal, old, new);
        let zero = b.ins().iconst(types::I64, 0);
        let acquire_owner = b.ins().select(same, zero, new);
        b.ins().brif(acquire_owner, acquire, &[], release_guard, &[]);
        b.switch_to_block(acquire);
        let count = b.ins().load(types::I64, MemFlags::new(), acquire_owner, 0);
        let ValueDef::Result(acquire_load, 0) = b.func.dfg.value_def(count) else { unreachable!() };
        let count = b.ins().iadd_imm(count, 1);
        let acquire_store = b.ins().store(MemFlags::new(), count, acquire_owner, 0);
        b.ins().jump(release_guard, &[]);

        b.switch_to_block(release_guard);
        let retire_owner = b.ins().select(same, zero, old);
        b.ins().brif(retire_owner, release, &[], done, &[]);
        b.switch_to_block(release);
        let refs = b.ins().load(types::I64, MemFlags::new(), retire_owner, 0);
        let ValueDef::Result(release_load, 0) = b.func.dfg.value_def(refs) else { unreachable!() };
        let count = b.ins().iadd_imm(refs, -1);
        let ValueDef::Result(decrement, 0) = b.func.dfg.value_def(count) else { unreachable!() };
        let release_store = b.ins().store(MemFlags::new(), count, retire_owner, 0);
        b.ins().brif(count, done, &[], free, &[]);

        b.switch_to_block(free);
        let mut signature = Signature::new(b.func.signature.call_conv);
        signature.params.extend([word; 2]);
        let signature = b.import_signature(signature);
        let callee = b.import_function(ExtFuncData {
            name: ExternalName::testcase("free"),
            signature,
            colocated: false,
            patchable: false,
        });
        let release_call = b.ins().call(callee, &[heap, retire_owner]);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        let [r0, r1, d0, d1, d2] = span_owner(17).unwrap();
        for (inst, marker) in [
            (acquire_load, r0), (acquire_store, r1), (release_load, d0),
            (release_store, d1), (release_call, d2),
        ] {
            context.func.set_srcloc(inst, marker);
        }
        context.flowgraph();
        let owners = SpanOwners {
            site: 17,
            words: OwnerObservations { current: [Some([context.observe_value(old), context.observe_value(new)]); 2], captured_heap: None },
            retain: [acquire_load, acquire_store].map(Some),
            retire: [release_load, release_store, release_call].map(Some),
        };
        assert_eq!(owners.bind(&context, None, &BTreeMap::new()), Some(OwnerTransfer { retain: true, release: Some(Helper::Free) }));
        let different = SpanOwners {
            words: OwnerObservations { current: [Some([context.observe_value(stale), owners.words.current[0].unwrap()[1]]); 2], captured_heap: None },
            ..owners
        };
        assert!(different.bind(&context, None, &BTreeMap::new()).is_none());

        let original = SpanOwners {
            words: OwnerObservations { current: [Some([context.observe_value(old), different.words.current[0].unwrap()[1]]); 2], captured_heap: None },
            ..different
        };
        context.func.dfg.replace(decrement).iadd_imm(refs, -2);
        assert!(original.bind(&context, None, &BTreeMap::new()).is_none());
    }
}
