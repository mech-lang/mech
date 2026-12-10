//! Bind the retained owner transfer of an append to the two current rows.

use super::super::{
    production_marks::span_owner,
    production_operands::Operand,
    production_values::Words,
    resources::{
        production::Helper,
        production_owner_operands::{guarded_by, owner_when_changed, publication_guard, uninterrupted},
    },
};
use crate::native_artifact::program::compact::{
    inlining::module_callee, release_stubs::BoundRelease,
};
use cranelift_codegen::{
    Context,
    ir::{self, InstructionData, MemFlags, Opcode, types},
};
use cranelift_module::{Linkage, ModuleDeclarations};
use std::collections::BTreeMap;

pub(in crate::native_artifact::program::compact) struct SpanOwners<W> {
    pub site: u32,
    pub words: W,
    pub retain: [ir::Inst; 2],
    pub retire: [ir::Inst; 3],
}

impl SpanOwners<[ir::Value; 2]> {
    pub(in crate::native_artifact::program::compact) fn before_compaction(self, f: &ir::Function) -> Option<SpanOwners<Words<2>>> {
        self.map(|words| Words::before_compaction(f, words))
    }
}

impl SpanOwners<Words<2>> {
    pub(in crate::native_artifact::program::compact) fn observe(self, context: &mut Context) -> Option<SpanOwners<[usize; 2]>> {
        for at in self.retain.into_iter().chain(self.retire) {
            context.observe_pruning(at);
        }
        let effect = self.retire[2];
        self.map(|words| {
            let words = words.after_compaction(&context.func)?;
            Some(words.map(|word| context.observe_scoped_value(effect, word)))
        })
    }
}

impl<W> SpanOwners<W> {
    fn map<T>(self, transform: impl FnOnce(W) -> Option<T>) -> Option<SpanOwners<T>> {
        Some(SpanOwners {
            site: self.site,
            words: transform(self.words)?,
            retain: self.retain,
            retire: self.retire,
        })
    }
}

impl SpanOwners<[usize; 2]> {
    pub(in crate::native_artifact::program::compact::checked_entry) fn eliminated(&self, context: &Context) -> bool {
        let instructions = self.retain.into_iter().chain(self.retire);
        if instructions.clone().any(|inst| context.func.layout.inst_block(inst).is_some()) {
            return false;
        }
        let [old, new] = self.words.map(|word| context.observed_value(word));
        (old.is_some() && old == new)
            || instructions.into_iter().all(|inst| context.was_pruned_unreachable(inst))
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn bind(
        &self,
        context: &Context,
        declarations: Option<&ModuleDeclarations>,
        frame_releases: &BTreeMap<ir::Inst, BoundRelease>,
    ) -> Option<(u32, Helper)> {
        let f = &context.func;
        let [Some(old), Some(new)] = self.words.map(|word| context.observed_value(word)) else {
            return None;
        };
        let [retain_load, retain_store] = self.retain;
        let [acquire_read, acquire_write, release_read, release_write, release_call] = span_owner(self.site)?;
        if [retain_load, retain_store].into_iter().zip([acquire_read, acquire_write])
            .any(|(inst, location)| f.layout.inst_block(inst).is_none() || f.srcloc(inst) != location)
        {
            return None;
        }

        let acquired = |value| owner_when_changed(f, value, new, old);
        let released = |value| owner_when_changed(f, value, old, new);
        check_count(context, self.retain, 1, acquired)?;
        let [load, store, call] = self.retire;
        let heap = |heap| Operand::selected(f, heap) == Some(Operand::Parameter(0));
        let helper = bind_retirement(
            context, [Some(load), Some(store)], call, [release_read, release_write, release_call],
            declarations, frame_releases, heap, released,
        )?;
        Some((self.site, helper))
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
            guarded_by(f, &context.cfg, block, true, released)?;
            Some(Helper::ReleaseOwner)
        }
        (Linkage::Import, Some("mech_compact_release_nullable")) => Some(Helper::ReleaseNullable),
        _ => None,
    }
}

fn check_count(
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
    guarded_by(f, &context.cfg, load_block, true, matches_owner)?;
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
            words: [context.observe_value(old), context.observe_value(new)],
            retain: [acquire_load, acquire_store],
            retire: [release_load, release_store, release_call],
        };
        assert_eq!(owners.bind(&context, None, &BTreeMap::new()), Some((17, Helper::Free)));
        let different = SpanOwners { words: [context.observe_value(stale), owners.words[1]], ..owners };
        assert!(different.bind(&context, None, &BTreeMap::new()).is_none());

        let original = SpanOwners { words: [context.observe_value(old), different.words[1]], ..different };
        context.func.dfg.replace(decrement).iadd_imm(refs, -2);
        assert!(original.bind(&context, None, &BTreeMap::new()).is_none());
    }
}
