//! Current row words carried across value compaction and ordinary selection.
use super::{invalid, production_marks::Role, production_operands::Operand};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::{
    Context,
    ir::{self, ValueDef},
};

#[derive(Clone, Copy)]
enum Definition {
    Result(ir::Inst, usize),
    Parameter(ir::Block, usize),
}

impl Definition {
    fn capture(function: &ir::Function, value: ir::Value) -> Option<Self> {
        Some(
            match function
                .dfg
                .value_def(function.dfg.try_resolve_aliases(value)?)
            {
                ValueDef::Result(inst, lane) => Self::Result(inst, lane),
                ValueDef::Param(block, lane) => Self::Parameter(block, lane),
                _ => return None,
            },
        )
    }

    fn value(self, function: &ir::Function) -> Option<ir::Value> {
        match self {
            Self::Result(inst, lane) => function.dfg.inst_results(inst).get(lane).copied(),
            Self::Parameter(block, lane) => function.dfg.block_params(block).get(lane).copied(),
        }
    }
}

/// SSA compaction preserves instruction results and block parameter positions.
pub(in crate::native_artifact::program::compact) struct Words<const LEN: usize>([Definition; LEN]);

impl<const LEN: usize> Words<LEN> {
    pub fn before_compaction(function: &ir::Function, values: [ir::Value; LEN]) -> Option<Self> {
        let origins = values
            .into_iter()
            .map(|value| Definition::capture(function, value))
            .collect::<Option<Vec<_>>>()?
            .try_into()
            .ok()?;
        Some(Self(origins))
    }

    pub fn after_compaction(self, function: &ir::Function) -> Option<[ir::Value; LEN]> {
        self.0
            .into_iter()
            .map(|definition| definition.value(function))
            .collect::<Option<Vec<_>>>()?
            .try_into()
            .ok()
    }
}

pub(in crate::native_artifact::program::compact) struct Publication {
    stores: [(ir::Inst, usize); 6],
    retention: Option<Retention>,
    retirement: Option<Retirement>,
}

struct Retention {
    load: ir::Inst,
    store: ir::Inst,
    owner_uses: [usize; 2],
}

struct Retirement {
    load: ir::Inst,
    store: ir::Inst,
    free: ir::Inst,
    owner_uses: [usize; 3],
}

#[derive(Clone, Copy)]
pub(super) enum RetirementLoad {
    Selected,
    Forwarded,
    Outlined(super::resources::production::Helper),
}

impl Publication {
    pub fn observe(context: &mut Context, stores: [ir::Inst; 6], values: [ir::Value; 6]) -> Self {
        Self {
            stores: core::array::from_fn(|lane| {
                let store = stores[lane];
                (store, context.observe_operand(store, 0, values[lane]))
            }),
            retention: None,
            retirement: None,
        }
    }

    pub fn with_retention(
        mut self,
        context: &mut Context,
        [load, store]: [ir::Inst; 2],
        owner: ir::Value,
    ) -> Result<Self, NativeCompileError> {
        let f = &context.func;
        let expected = f.dfg.try_resolve_aliases(owner);
        if expected.is_none() || [(load, 0), (store, 1)].into_iter().any(|(inst, operand)| {
            f.dfg.inst_args(inst).get(operand).and_then(|&arg| f.dfg.try_resolve_aliases(arg))
                != expected
        }) {
            return Err(invalid("lowered publication retains another owner"));
        }
        self.retention = Some(Retention {
            load,
            store,
            owner_uses: [
                context.observe_operand(load, 0, owner),
                context.observe_operand(store, 1, owner),
            ],
        });
        Ok(self)
    }

    pub fn with_retirement(
        mut self,
        context: &mut Context,
        [load, store, free]: [ir::Inst; 3],
        owner: ir::Value,
    ) -> Result<Self, NativeCompileError> {
        let uses = [(load, 0), (store, 1), (free, 1)];
        let f = &context.func;
        let expected = f.dfg.try_resolve_aliases(owner);
        if expected.is_none()
            || uses.iter().any(|&(inst, operand)| {
                f.dfg.inst_args(inst).get(operand).and_then(|&arg| f.dfg.try_resolve_aliases(arg))
                    != expected
            })
        {
            return Err(invalid("lowered publication retires another owner"));
        }
        self.retirement = Some(Retirement {
            load,
            store,
            free,
            owner_uses: [
                context.observe_operand(load, 0, owner),
                context.observe_operand(store, 1, owner),
                context.observe_scoped_value(free, owner),
            ],
        });
        Ok(self)
    }

    pub(super) fn matches(&self, context: &Context, lane: usize, store: ir::Inst) -> bool {
        let (expected_store, observed) = self.stores[lane];
        let expected = context.observed_value(observed);
        let actual = context.func.dfg.inst_args(store).first()
            .and_then(|&value| context.func.dfg.try_resolve_aliases(value));
        // The compact output type is a one-row view. Selection may
        // rematerialize its static row count independently of the original SSA word.
        let row_count = lane == 3 && actual.is_some_and(|value| {
            Operand::selected(&context.func, value) == Some(Operand::Constant(1))
        });
        let matches = store == expected_store && (row_count || expected.is_some() && actual == expected);
        if !matches {
            eprintln!("compact-stage: selected publication lane {lane}: {store} {actual:?}, expected {expected_store} {expected:?}");
        }
        matches
    }

    pub(super) fn retained(&self, context: &Context) -> Option<[ir::Inst; 2]> {
        use super::resources::production_owner_operands::publication_guard;
        use ir::{InstructionData, MemFlags, Opcode, types};
        use std::collections::BTreeMap;

        let retention = self.retention.as_ref()?;
        let f = &context.func;
        let [load, store] = [retention.load, retention.store];
        let block = f.layout.inst_block(load)?;
        if f.layout.inst_block(store)? != block
            || f.srcloc(load) != Role::Retain.location(0)
            || f.srcloc(store) != Role::Retain.location(1)
        {
            return None;
        }
        let InstructionData::Load { opcode: Opcode::Load, flags: load_flags, arg, offset: read_offset } =
            f.dfg.insts[load]
        else {
            return None;
        };
        let InstructionData::Store { opcode: Opcode::Store, flags, args: [new_count, owner], offset } =
            f.dfg.insts[store]
        else {
            return None;
        };
        let owner = f.dfg.try_resolve_aliases(owner)?;
        if [load_flags, flags] != [MemFlags::new(); 2]
            || [read_offset, offset] != [0.into(); 2]
            || [load, store].into_iter().any(|inst| f.dfg.ctrl_typevar(inst) != types::I64)
            || f.dfg.try_resolve_aliases(arg)? != owner
            || retention.owner_uses.into_iter().any(|index| context.observed_value(index) != Some(owner))
        {
            return None;
        }
        let refs = f.dfg.first_result(load);
        let origin = Operand::Read(Role::Retain.marker(0));
        let roots = BTreeMap::from([(refs, origin.clone())]);
        if Operand::selected_with(f, new_count, &roots)? != Operand::add(origin, Operand::Constant(1)) {
            return None;
        }

        let mut next = f.layout.next_inst(load);
        while let Some(inst) = next {
            if inst == store {
                break;
            }
            let opcode = f.dfg.insts[inst].opcode();
            if opcode.is_call() || opcode.can_store() || opcode.can_trap() {
                return None;
            }
            next = f.layout.next_inst(inst);
        }
        if next != Some(store) {
            return None;
        }
        let guard = publication_guard(f, &context.cfg, block, owner, true)?;
        for (store, _) in self.stores {
            f.layout.inst_block(store)?;
            if !context.domtree.dominates(guard, store, &f.layout) {
                return None;
            }
        }
        Some([load, store])
    }

    pub(super) fn retirement(
        &self,
        context: &Context,
        retained: [ir::Inst; 2],
        declarations: Option<&cranelift_module::ModuleDeclarations>,
        frame_releases: &std::collections::BTreeMap<ir::Inst, super::super::release_stubs::BoundRelease>,
    ) -> Result<Option<RetirementLoad>, NativeCompileError> {
        let Some(witness) = &self.retirement else {
            return Ok(None);
        };
        let f = &context.func;
        if [witness.load, witness.store].into_iter().all(|inst| f.layout.inst_block(inst).is_none()) {
            use super::resources::production_owner_operands::{publication_guard, same_owner};
            let outlined = (|| {
                let owner = context.observed_value(witness.owner_uses[2])?;
                let block = f.layout.inst_block(witness.free)?;
                let current = |word| same_owner(f, owner, word);
                let guard = publication_guard(f, &context.cfg, block, owner, true)?;
                if self.stores.iter().any(|&(store, _)| {
                    !context.domtree.dominates(guard, store, &f.layout)
                        || context.domtree.dominates(store, witness.free, &f.layout)
                }) || !context.domtree.dominates(retained[1], witness.free, &f.layout) {
                    return None;
                }
                let helper = super::production_spans::bind_retirement(
                    context, [None; 2], witness.free,
                    core::array::from_fn(|lane| Role::Release.location(lane)),
                    declarations, frame_releases,
                    |heap| Operand::selected(f, heap) == Some(Operand::Parameter(0)), current,
                )?;
                Some(RetirementLoad::Outlined(helper))
            })();
            return outlined.map(Some)
                .ok_or_else(|| invalid("selected publication changed its outlined retirement"));
        }
        self.retirement_load(context, retained, witness).map(Some)
            .ok_or_else(|| invalid("selected publication lost its guarded current owner retirement"))
    }

    fn retirement_load(
        &self,
        context: &Context,
        [retain_load, retain_store]: [ir::Inst; 2],
        witness: &Retirement,
    ) -> Option<RetirementLoad> {
        use super::resources::production_owner_operands::{publication_guard, uninterrupted};
        use ir::{InstructionData, MemFlags, Opcode, types};
        use std::collections::BTreeMap;

        let f = &context.func;
        let Retirement { load, store, free, owner_uses } = *witness;
        let store_block = f.layout.inst_block(store)?;
        let free_block = f.layout.inst_block(free)?;
        let InstructionData::Store {
            opcode: Opcode::Store, flags, args: [count, owner], offset,
        } = f.dfg.insts[store] else {
            return None;
        };
        let owner = f.dfg.try_resolve_aliases(owner)?;
        let [heap, free_owner] = f.dfg.inst_args(free) else {
            return None;
        };
        if flags != MemFlags::new()
            || offset != 0.into()
            || f.dfg.ctrl_typevar(store) != types::I64
            || f.srcloc(store) != Role::Release.location(1)
            || f.dfg.insts[free].opcode() != Opcode::Call
            || f.srcloc(free) != Role::Release.location(2)
            || Operand::selected(f, *heap) != Some(Operand::Parameter(0))
            || f.dfg.try_resolve_aliases(*free_owner)? != owner
            || owner_uses[1..].iter().any(|&index| context.observed_value(index) != Some(owner))
        {
            return None;
        }

        let present = publication_guard(f, &context.cfg, store_block, owner, true)?;
        let zero = publication_guard(f, &context.cfg, free_block, count, false)?;
        if !context.domtree.dominates(store, zero, &f.layout)
            || self.stores.iter().any(|&(packet_store, _)| {
                !context.domtree.dominates(present, packet_store, &f.layout)
                    || context.domtree.dominates(packet_store, store, &f.layout)
                    || context.domtree.dominates(packet_store, free, &f.layout)
            })
        {
            return None;
        }

        if f.layout.inst_block(load).is_some() {
            let InstructionData::Load {
                opcode: Opcode::Load, flags, arg, offset,
            } = f.dfg.insts[load] else {
                return None;
            };
            let read = Operand::Read(Role::Release.marker(0));
            let roots = BTreeMap::from([(f.dfg.first_result(load), read.clone())]);
            if flags != MemFlags::new()
                || offset != 0.into()
                || f.dfg.ctrl_typevar(load) != types::I64
                || f.srcloc(load) != Role::Release.location(0)
                || f.dfg.try_resolve_aliases(arg)? != owner
                || context.observed_value(owner_uses[0]) != Some(owner)
                || !context.domtree.dominates(present, load, &f.layout)
                || !uninterrupted(f, &context.cfg, load, store)
                || Operand::selected_with(f, count, &roots)? != Operand::add(read, Operand::Constant(-1))
            {
                return None;
            }
            Some(RetirementLoad::Selected)
        } else {
            // Cranelift can forward the retiring load from the immediately
            // preceding retain store, and fold the increment and decrement.
            let retained_owner = f.dfg.try_resolve_aliases(f.dfg.inst_args(retain_store)[1])?;
            let old_count = f.dfg.first_result(retain_load);
            (retained_owner == owner
                && f.dfg.try_resolve_aliases(count)? == old_count
                && uninterrupted(f, &context.cfg, retain_store, store))
            .then_some(RetirementLoad::Forwarded)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, types};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn selected_publication_tracks_the_scoped_rewrite_and_refuses_another_operand() {
        use cranelift_codegen::settings::{Configurable, Flags};

        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        let mut context = Context::new();
        context.func.signature.call_conv = isa.default_call_conv();
        context.func.signature.params.extend([AbiParam::new(types::I64); 7]);
        let mut assist = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut context.func, &mut assist);
        let head = builder.create_block();
        builder.switch_to_block(head);
        builder.append_block_params_for_function_params(head);
        let params: [ir::Value; 7] = builder.block_params(head).try_into().unwrap();
        let copy = builder.ins().isub(params[0], params[0]);
        let aliased = builder.ins().iadd_imm(params[1], 0);
        let words = [copy, aliased, params[2], params[3], params[4], params[5]];
        let stores = core::array::from_fn(|lane| {
            builder.ins().store(MemFlags::new(), words[lane], params[6], 8 * lane as i32)
        });
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize();

        let publication = Publication::observe(&mut context, stores, words);
        let stale = context.observe_operand(stores[1], 0, params[2]);
        let ir::ValueDef::Result(identity, 0) = context.func.dfg.value_def(aliased) else {
            unreachable!("expected identity result")
        };
        context.func.dfg.detach_inst_results(identity);
        context.func.dfg.change_to_alias(aliased, params[1]);
        context.func.layout.remove_inst(identity);
        context.resolve_all_aliases();
        let mut context = context.clone_for_recompile();
        context.optimize(isa.as_ref(), &mut Default::default()).unwrap();

        assert_ne!(context.func.dfg.inst_args(stores[0])[0], copy);
        assert_eq!(context.observed_value(stale), None);
        for (lane, store) in stores.into_iter().enumerate() {
            assert!(publication.matches(&context, lane, store));
        }
        context.func.dfg.inst_args_mut(stores[0])[0] = params[3];
        assert!(!publication.matches(&context, 0, stores[0]));
    }

    #[test]
    fn public_owner_retention_checks_its_guard_count_and_address() {
        for mutation in 0..4 {
            let mut context = Context::new();
            context.func.signature.params.extend([AbiParam::new(types::I64); 7]);
            let mut assist = FunctionBuilderContext::new();
            let mut builder = FunctionBuilder::new(&mut context.func, &mut assist);
            let head = builder.create_block();
            let retain = builder.create_block();
            let publish = builder.create_block();
            builder.switch_to_block(head);
            builder.append_block_params_for_function_params(head);
            let values: [ir::Value; 7] = builder.block_params(head).try_into().unwrap();
            let owner = values[5];
            let condition = if mutation == 1 { values[0] } else { owner };
            builder.ins().brif(condition, retain, &[], publish, &[]);
            builder.switch_to_block(retain);
            let count = builder.ins().load(types::I64, MemFlags::new(), owner, 0);
            let ValueDef::Result(load, 0) = builder.func.dfg.value_def(count) else {
                unreachable!("retain load result")
            };
            let count = builder.ins().iadd_imm(count, if mutation == 2 { 2 } else { 1 });
            let store = builder.ins().store(MemFlags::new(), count, owner, 0);
            builder.func.set_srcloc(load, Role::Retain.location(0));
            builder.func.set_srcloc(store, Role::Retain.location(1));
            builder.ins().jump(publish, &[]);
            builder.switch_to_block(publish);
            let result = core::array::from_fn(|lane| {
                builder.ins().store(MemFlags::new(), values[lane], values[6], 8 * lane as i32)
            });
            builder.ins().return_(&[]);
            builder.seal_all_blocks();
            builder.finalize();

            let binding = Publication::observe(&mut context, result, values[..6].try_into().unwrap())
                .with_retention(&mut context, [load, store], owner).unwrap();
            if mutation == 3 {
                context.func.dfg.inst_args_mut(store)[1] = values[0];
            }
            context.flowgraph();
            assert_eq!(binding.retained(&context).is_some(), mutation == 0);
        }
    }

    #[test]
    fn public_retirement_requires_the_exact_guarded_decrement() {
        use cranelift_codegen::{
            cursor::{Cursor, FuncCursor},
            ir::{ExtFuncData, ExternalName, Signature},
            settings::{Configurable, Flags},
        };

        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        let mut context = Context::new();
        context.func.signature.call_conv = isa.default_call_conv();
        context.func.signature.params.extend([AbiParam::new(types::I64); 7]);
        let mut assist = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut assist);
        let entry = b.create_block();
        let retain = b.create_block();
        let retire = b.create_block();
        let free_block = b.create_block();
        let publish = b.create_block();
        let failure = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let packet: [ir::Value; 7] = b.block_params(entry).try_into().unwrap();
        let [heap, other, _, _, _, owner, output] = packet;
        let mut signature = Signature::new(isa.default_call_conv());
        signature.params.extend([AbiParam::new(types::I64); 2]);
        signature.returns.push(AbiParam::new(types::I64));
        let signature = b.import_signature(signature);
        let free = b.import_function(ExtFuncData {
            name: ExternalName::testcase("free"),
            signature,
            colocated: false,
            patchable: false,
        });
        b.ins().brif(owner, retain, &[], publish, &[]);
        b.switch_to_block(retain);
        let old = b.ins().load(types::I64, MemFlags::new(), owner, 0);
        let ValueDef::Result(retain_load, 0) = b.func.dfg.value_def(old) else {
            unreachable!("retain load result")
        };
        let increment = b.ins().iadd_imm(old, 1);
        let retain_store = b.ins().store(MemFlags::new(), increment, owner, 0);
        b.func.set_srcloc(retain_load, Role::Retain.location(0));
        b.func.set_srcloc(retain_store, Role::Retain.location(1));
        b.ins().jump(retire, &[]);
        b.switch_to_block(retire);
        let current = b.ins().load(types::I64, MemFlags::new(), owner, 0);
        let ValueDef::Result(load, 0) = b.func.dfg.value_def(current) else {
            unreachable!("retirement load result")
        };
        let decrement = b.ins().iadd_imm(current, -1);
        let store = b.ins().store(MemFlags::new(), decrement, owner, 0);
        b.func.set_srcloc(load, Role::Release.location(0));
        b.func.set_srcloc(store, Role::Release.location(1));
        b.ins().brif(decrement, publish, &[], free_block, &[]);
        b.switch_to_block(free_block);
        let free = b.ins().call(free, &[heap, owner]);
        let status = b.inst_results(free)[0];
        b.func.set_srcloc(free, Role::Release.location(2));
        b.ins().brif(status, failure, &[], publish, &[]);
        b.switch_to_block(failure);
        b.ins().return_(&[]);
        b.switch_to_block(publish);
        let stores = core::array::from_fn(|lane| {
            b.ins().store(MemFlags::new(), packet[lane], output, 8 * lane as i32)
        });
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        let binding = Publication::observe(&mut context, stores, packet[..6].try_into().unwrap())
            .with_retention(&mut context, [retain_load, retain_store], owner).unwrap()
            .with_retirement(&mut context, [load, store, free], owner).unwrap();
        context.flowgraph();
        context.compute_domtree();
        assert!(matches!(
            binding.retirement(&context, binding.retained(&context).unwrap(), None, &BTreeMap::new()).unwrap(),
            Some(RetirementLoad::Selected),
        ));

        context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
        let retained = binding.retained(&context).unwrap();
        assert!(matches!(binding.retirement(&context, retained, None, &BTreeMap::new()).unwrap(), Some(RetirementLoad::Forwarded)));

        for mutation in 0..4 {
            let mut selected = context.clone_for_recompile();
            if mutation == 0 {
                selected.func.dfg.inst_args_mut(free)[1] = other;
            }
            if mutation == 1 {
                selected.func.dfg.inst_args_mut(store)[0] = other;
            }
            if mutation == 2 {
                let mut cursor = FuncCursor::new(&mut selected.func).at_inst(store);
                cursor.ins().store(MemFlags::new(), other, owner, 0);
            }
            if mutation == 3 {
                let block = selected.func.layout.inst_block(free).unwrap();
                let zero = super::super::resources::production_owner_operands::publication_guard(
                    &selected.func, &context.cfg, block, old, false,
                ).unwrap();
                selected.func.dfg.inst_args_mut(zero)[0] = other;
            }
            selected.flowgraph();
            selected.compute_domtree();
            assert!(binding.retirement(&selected, retained, None, &BTreeMap::new()).is_err(), "mutation {mutation} was admitted");
        }
    }

    #[test]
    fn public_words_refuse_another_current_row_field() {
        let mut context = Context::new();
        context
            .func
            .signature
            .params
            .extend([AbiParam::new(types::I64); 7]);
        let mut assist = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut context.func, &mut assist);
        let head = builder.create_block();
        builder.switch_to_block(head);
        builder.append_block_params_for_function_params(head);
        let values = builder.block_params(head).to_vec();
        let stores = core::array::from_fn(|lane| {
            builder.ins().store(MemFlags::new(), values[lane], values[6], 8 * lane as i32)
        });
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize();
        let words =
            Words::before_compaction(&context.func, values[..6].try_into().unwrap()).unwrap();
        context.func.dfg.compact_values();
        let words = words.after_compaction(&context.func).unwrap();
        let binding = Publication::observe(&mut context, stores, words);
        let wrong = context.func.dfg.block_params(head)[6];
        for (lane, store) in stores.into_iter().enumerate() {
            assert!(binding.matches(&context, lane, store));
            context.func.dfg.inst_args_mut(store)[0] = wrong;
            assert!(!binding.matches(&context, lane, store));
        }
    }
}
