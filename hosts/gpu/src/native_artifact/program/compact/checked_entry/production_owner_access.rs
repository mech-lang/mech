//! Exact owner inspections and retained references for production row transfers.
use super::{
    invalid, production_marks, production_operands::Operand,
    production_spans::check_count, production_values::Words,
    resources::production_owner_operands::{dominating_owner_guard, reaching_count, same_owner},
};
use crate::native_artifact::{
    NativeCompileError, program::compact::checked_traversals::OutlineProjection,
};
use cranelift_codegen::{
    Context,
    ir::{self, InstructionData, MemFlags, Opcode, ValueDef, condcodes::IntCC, types},
};

pub(in crate::native_artifact::program::compact) struct OwnerAccess<W> {
    id: u32,
    pub scope: Option<u32>,
    owner: W,
    effect: Effect,
}

#[derive(Clone, Copy)]
enum Effect {
    Unique { load: ir::Inst, branch: ir::Inst },
    Retain([ir::Inst; 2]),
}

impl Effect {
    fn at(self) -> ir::Inst {
        match self {
            Self::Unique { load, .. } | Self::Retain([load, _]) => load,
        }
    }

    fn instructions(self) -> [Option<ir::Inst>; 2] {
        match self {
            Self::Unique { load, .. } => [Some(load), None],
            Self::Retain(stores) => stores.map(Some),
        }
    }
}

pub(in crate::native_artifact::program::compact) struct CapturedOwnerAccess(OwnerAccess<ir::Value>);

impl CapturedOwnerAccess {
    pub fn instructions(&self) -> impl Iterator<Item = ir::Inst> + '_ {
        self.0.effect.instructions().into_iter().flatten()
    }

    pub fn transfer(&self, context: &mut Context, map: &OutlineProjection<'_>) -> Option<OwnerAccess<usize>> {
        let owner = (map.word)(self.0.owner)?;
        let effect = match self.0.effect {
            Effect::Unique { load, branch } => Effect::Unique {
                load: (map.instruction)(load)?,
                branch: (map.instruction)(branch)?,
            },
            Effect::Retain([load, store]) => Effect::Retain([(map.instruction)(load)?, (map.instruction)(store)?]),
        };
        let at = effect.at();
        let actual = *context.func.dfg.inst_args(at).first()?;
        let same = |value| context.func.dfg.try_resolve_aliases(value);
        if same(actual)? != same(owner)? {
            return None;
        }
        for at in effect.instructions().into_iter().flatten() {
            context.observe_pruning(at);
        }
        let owner = context.observe_operand(at, 0, owner);
        Some(OwnerAccess { id: self.0.id, scope: self.0.scope, owner, effect })
    }
}

impl OwnerAccess<ir::Value> {
    pub fn unique(
        f: &mut ir::Function, id: usize, scope: Option<u32>, owner: ir::Value,
        load: ir::Inst, branch: ir::Inst,
    ) -> Result<Self, NativeCompileError> {
        Self::record(f, id, scope, owner, Effect::Unique { load, branch })
    }

    pub fn retain(
        f: &mut ir::Function, id: usize, scope: Option<u32>, owner: ir::Value,
        stores: [ir::Inst; 2],
    ) -> Result<Self, NativeCompileError> {
        Self::record(f, id, scope, owner, Effect::Retain(stores))
    }

    fn record(
        f: &mut ir::Function, id: usize, scope: Option<u32>, owner: ir::Value, effect: Effect,
    ) -> Result<Self, NativeCompileError> {
        let id = u32::try_from(id).map_err(|_| invalid("phase owner identity overflows"))?;
        let markers = production_marks::owner_access(id)
            .ok_or_else(|| invalid("phase owner identity exceeds the production range"))?;
        for (at, mark) in effect.instructions().into_iter().zip(markers) {
            if let Some(at) = at {
                f.set_srcloc(at, mark);
            }
        }
        Ok(Self { id, scope, owner, effect })
    }

    pub fn before_compaction(self, f: &ir::Function) -> Result<OwnerAccess<Words<1>>, NativeCompileError> {
        let owner = Words::before_compaction(f, [self.owner])
            .ok_or_else(|| invalid("phase ownership lost its current owner"))?;
        Ok(OwnerAccess { id: self.id, scope: self.scope, owner, effect: self.effect })
    }
}

impl OwnerAccess<Words<1>> {
    pub fn observe(self, context: &mut Context) -> Result<OwnerAccess<usize>, NativeCompileError> {
        let [owner] = self.owner.after_compaction(&context.func)
            .ok_or_else(|| invalid("phase ownership lost its compacted owner"))?;
        for at in self.effect.instructions().into_iter().flatten() {
            context.observe_pruning(at);
        }
        let owner = context.observe_operand(self.effect.at(), 0, owner);
        Ok(OwnerAccess { id: self.id, scope: self.scope, owner, effect: self.effect })
    }
}

impl OwnerAccess<usize> {
    pub fn capture_outline(&self, context: &Context) -> Option<CapturedOwnerAccess> {
        let owner = context.observed_value(self.owner)?;
        let f = &context.func;
        if self.instructions().any(|at| f.layout.inst_block(at).is_none()) {
            return None;
        }
        let actual = *f.dfg.inst_args(self.effect.at()).first()?;
        if !same_owner(f, owner, actual) {
            return None;
        }
        Some(CapturedOwnerAccess(OwnerAccess { id: self.id, scope: self.scope, owner, effect: self.effect }))
    }

    pub fn instructions(&self) -> impl Iterator<Item = ir::Inst> + '_ {
        self.effect.instructions().into_iter().flatten()
    }

    pub(super) fn describe(&self, context: &Context) -> String {
        let f = &context.func;
        let describe = |at| match f.layout.inst_block(at) {
            Some(block) => format!("{at} in {block}: {}", f.dfg.display_inst(at)),
            None => format!("{at} absent, unreachable={}", context.was_pruned_unreachable(at)),
        };
        let instructions = self.effect.instructions().into_iter().flatten().map(describe).collect::<Vec<_>>();
        let branch = match self.effect {
            Effect::Unique { branch, .. } => Some(describe(branch)),
            Effect::Retain(_) => None,
        };
        format!("{} at scope {:?}, current owner {:?}, {instructions:?}, branch {branch:?}",
            self.id, self.scope, context.observed_value(self.owner))
    }


    pub(super) fn bind(
        &self,
        context: &Context,
        initial_count: impl Fn(ir::Inst, ir::Value) -> Option<u64>,
        nonnull_owner: impl Fn(ir::Inst, ir::Value) -> bool,
    ) -> Option<Vec<u32>> {
        let f = &context.func;
        let owner = context.observed_value(self.owner)?;
        let retained = self.effect.instructions();
        if retained.into_iter().flatten().all(|at| f.layout.inst_block(at).is_none()) {
            let unreachable = retained.into_iter().flatten().all(|at| context.was_pruned_unreachable(at));
            return (unreachable || Operand::selected(f, owner) == Some(Operand::Constant(0))).then(Vec::new);
        }
        let marks = production_marks::owner_access(self.id)?;
        if retained.into_iter().zip(marks).any(|(at, mark)| {
            at.is_some_and(|at| f.layout.inst_block(at).is_some() && f.srcloc(at) != mark)
        }) {
            return None;
        }
        let matches = |actual| same_owner(f, owner, actual);
        match self.effect {
            Effect::Unique { load, branch } => {
                let block = f.layout.inst_block(load)?;
                let InstructionData::Load { opcode: Opcode::Load, flags, arg, offset } = f.dfg.insts[load]
                else { return None };
                if flags != MemFlags::new() || offset != 0.into() || f.dfg.ctrl_typevar(load) != types::I64
                    || !matches(arg) || !context.domtree.dominates(load, branch, &f.layout)
                {
                    return None;
                }
                dominating_owner_guard(context, block, matches)?;
                let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[branch] else { return None };
                let yes = blocks[0].block(&f.dfg.value_lists);
                let no = blocks[1].block(&f.dfg.value_lists);
                let ValueDef::Result(compare, 0) = f.dfg.value_def(f.dfg.try_resolve_aliases(arg)?) else { return None };
                let result = f.dfg.first_result(load);
                let loaded = |word| f.dfg.try_resolve_aliases(word) == Some(result);
                let unit = |word| Operand::selected(f, word) == Some(Operand::Constant(1));
                let exact = match f.dfg.insts[compare] {
                    InstructionData::IntCompareImm { cond: IntCC::Equal, arg, imm, .. } => {
                        imm.bits() == 1 && loaded(arg)
                    }
                    InstructionData::IntCompare { cond: IntCC::Equal, args: [a, b], .. } => {
                        loaded(a) && unit(b) || loaded(b) && unit(a)
                    }
                    _ => false,
                };
                if yes == no || !exact {
                    return None;
                }
                Some(vec![marks[0].bits()])
            }
            Effect::Retain([load, store]) if f.layout.inst_block(load).is_none() => {
                let block = f.layout.inst_block(store)?;
                let InstructionData::Store {
                    opcode: Opcode::Store, flags, args: [new_count, pointer], offset,
                } = f.dfg.insts[store] else { return None };
                if flags != MemFlags::new() || offset != 0.into() || f.dfg.ctrl_typevar(store) != types::I64
                    || !matches(pointer)
                {
                    return None;
                }
                let mut roots = std::collections::BTreeMap::new();
                let previous = if let Some(count) = initial_count(store, pointer) {
                    Operand::Constant(i64::try_from(count).ok()?)
                } else {
                    if !nonnull_owner(store, pointer) {
                        dominating_owner_guard(context, block, matches)?;
                    }
                    let (_, count) = reaching_count(f, &context.cfg, store, pointer)?;
                    let count = f.dfg.try_resolve_aliases(count)?;
                    let value = Operand::selected(f, count).unwrap_or(Operand::CurrentWord(count));
                    roots.insert(count, value.clone());
                    value
                };
                let expected = Operand::add(previous, Operand::Constant(1));
                let actual = Operand::selected_with(f, new_count, &roots)?;
                (actual == expected || super::production_reads::linear_address(actual)
                    == super::production_reads::linear_address(expected)).then(|| vec![marks[1].bits()])
            }
            Effect::Retain(stores) => {
                check_count(context, stores, 1, matches)?;
                Some(marks.map(|mark| mark.bits()).into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn forwarded_retention_requires_the_current_owner_and_exact_increment() {
        for change in [0, 1, 2] {
            let mut context = Context::new();
            context.func.signature.params.extend([AbiParam::new(types::I64); 2]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let [entry, owned, done] = core::array::from_fn(|_| b.create_block());
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let &[owner, other] = b.block_params(entry) else { unreachable!() };
            b.ins().brif(owner, owned, &[], done, &[]);
            b.switch_to_block(owned);
            let old = b.ins().iconst(types::I64, 1);
            let prior = if change == 1 { other } else { owner };
            b.ins().store(MemFlags::new(), old, prior, 0);
            let value = b.ins().load(types::I64, MemFlags::new(), owner, 0);
            let ValueDef::Result(load, 0) = b.func.dfg.value_def(value) else { unreachable!() };
            let count = b.ins().iconst(types::I64, if change == 2 { 3 } else { 2 });
            let store = b.ins().store(MemFlags::new(), count, owner, 0);
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();

            let binding = OwnerAccess::retain(&mut context.func, 0, None, owner, [load, store])
                .unwrap().before_compaction(&context.func).unwrap();
            let binding = binding.observe(&mut context).unwrap();
            context.func.layout.remove_inst(load);
            context.flowgraph();
            assert_eq!(binding.bind(&context, |_, _| None, |_, _| false).is_some(), change == 0);
        }
    }
}
