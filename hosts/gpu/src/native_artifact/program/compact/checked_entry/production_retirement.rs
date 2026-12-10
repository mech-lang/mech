//! Bind ordinary last-use retirement to the exact owner selected by the emitter.
use super::{
    invalid,
    production_marks,
    production_operands::Operand,
    production_spans::bind_retirement,
    production_values::Words,
    resources::{production::Helper, production_owner_operands::same_owner},
};
use crate::native_artifact::{
    NativeCompileError,
    program::compact::release_stubs::BoundRelease,
};
use cranelift_codegen::{Context, ir::{self, InstBuilder, InstructionData, types}};
use cranelift_module::ModuleDeclarations;
use std::collections::BTreeMap;

pub(in crate::native_artifact::program::compact) struct Retirement<W> {
    pub id: u32,
    pub source: u32,
    pub scope: Option<u32>,
    pub word: W,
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

impl<W> Retirement<W> {
    fn instructions(&self) -> impl Iterator<Item = ir::Inst> {
        self.inline.into_iter().flatten().chain([self.call])
    }

    pub fn remains_in(&self, function: &ir::Function) -> bool {
        self.instructions().any(|inst| function.layout.inst_block(inst).is_some())
    }

    fn map<T>(self, bind: impl FnOnce(W) -> Option<T>) -> Option<Retirement<T>> {
        Some(Retirement {
            id: self.id,
            source: self.source,
            scope: self.scope,
            word: bind(self.word)?,
            inline: self.inline,
            call: self.call,
            guard: self.guard,
        })
    }
}

impl Retirement<ir::Value> {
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
            let null_at_lowering = Operand::selected(&context.func, owner) == Some(Operand::Constant(0));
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
    pub fn capture_for_outline(&self, context: &Context) -> Option<CapturedRetirement> {
        let f = &context.func;
        f.layout.inst_block(self.call)?;
        let &[heap, owner] = f.dfg.inst_args(self.call) else { return None };
        let expected = context.observed_value(self.word.owner)?;
        if Operand::selected(f, heap) != Some(Operand::Parameter(0))
            || !same_owner(f, expected, owner)
        {
            return None;
        }
        let mut retirement = Retirement {
            id: self.id,
            source: self.source,
            scope: self.scope,
            word: owner,
            inline: self.inline.map(|inst| inst.filter(|&inst| f.layout.inst_block(inst).is_some())),
            call: self.call,
            guard: self.guard,
        };
        retirement.guard = retirement.guard.filter(|&guard| f.layout.inst_block(guard).is_some());
        Some(CapturedRetirement { retirement, heap })
    }

    /// Late identity forwarding can leave the retiring arm syntactically
    /// present even for a statically unowned row. Recheck its original edge
    /// in the retained function before discarding that arm.
    pub fn prune_null_guard(&self, context: &mut Context) -> bool {
        let Some(guard) = self.guard else { return false };
        let Some(owner) = context.observed_value(self.word.owner) else {
            return false;
        };
        let f = &mut context.func;
        if !self.word.null_at_lowering || f.layout.inst_block(guard).is_none() {
            return false;
        }
        let InstructionData::Brif { arg, blocks: [_, skip], .. } = f.dfg.insts[guard] else {
            return false;
        };
        if f.dfg.value_type(arg) != types::I64
            || Operand::selected(f, arg) != Some(Operand::Constant(0))
            || Operand::selected(f, owner) != Some(Operand::Constant(0))
        {
            return false;
        }
        let target = skip.block(&f.dfg.value_lists);
        let args = skip.args(&f.dfg.value_lists).collect::<Vec<_>>();
        f.dfg.replace(guard).jump(target, &args);
        true
    }

    pub(super) fn bind(
        &self,
        context: &Context,
        declarations: Option<&ModuleDeclarations>,
        relays: &BTreeMap<ir::Inst, BoundRelease>,
    ) -> Option<Option<Helper>> {
        let f = &context.func;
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
        bind_retirement(
            context, self.inline, self.call, markers, declarations, relays, heap,
            |value| same_owner(f, owner, value),
        ).map(Some)
    }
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
        let heap = word(self.heap).ok_or_else(missing)?;
        let f = &context.func;
        let &[actual_heap, actual_owner] = f.dfg.inst_args(call) else { return Err(missing()) };
        let heap = f.dfg.try_resolve_aliases(heap).ok_or_else(missing)?;
        if f.dfg.try_resolve_aliases(actual_heap) != Some(heap)
            || !same_owner(f, owner, actual_owner)
        {
            return Err(missing());
        }
        for at in inline.into_iter().flatten().chain([call]) {
            context.observe_pruning(at);
        }
        Ok(Retirement {
            id: original.id,
            source: original.source,
            scope: original.scope,
            word: OwnerObservation {
                owner: context.observe_scoped_value(call, owner),
                captured_heap: Some(context.observe_scoped_value(call, heap)),
                null_at_lowering: false,
            },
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
                inline: [None; 2],
                call: exit,
                guard: Some(guard),
            };
            assert_eq!(retirement.prune_null_guard(&mut context), !change_guard);
            context.flowgraph();
            assert_eq!(context.domtree.is_reachable(retire), change_guard);
        }
    }
}
