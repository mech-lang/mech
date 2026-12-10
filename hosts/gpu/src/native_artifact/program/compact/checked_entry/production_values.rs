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
}

struct Retention {
    load: ir::Inst,
    store: ir::Inst,
    owner_uses: [usize; 2],
}

impl Publication {
    pub fn observe(context: &mut Context, stores: [ir::Inst; 6], values: [ir::Value; 6]) -> Self {
        Self {
            stores: core::array::from_fn(|lane| {
                let store = stores[lane];
                (store, context.observe_operand(store, 0, values[lane]))
            }),
            retention: None,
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
        let guard = publication_guard(f, &context.cfg, block, owner)?;
        for (store, _) in self.stores {
            f.layout.inst_block(store)?;
            if !context.domtree.dominates(guard, store, &f.layout) {
                return None;
            }
        }
        Some([load, store])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
