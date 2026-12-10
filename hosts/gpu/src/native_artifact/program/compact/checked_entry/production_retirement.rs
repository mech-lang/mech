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
    pub instructions: [ir::Inst; 3],
    pub guard: ir::Inst,
}

impl<W> Retirement<W> {
    fn map<T>(self, bind: impl FnOnce(W) -> Option<T>) -> Option<Retirement<T>> {
        Some(Retirement {
            id: self.id,
            source: self.source,
            scope: self.scope,
            word: bind(self.word)?,
            instructions: self.instructions,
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
    pub fn observe(self, context: &mut Context) -> Result<Retirement<(usize, bool)>, NativeCompileError> {
        for at in self.instructions {
            context.observe_pruning(at);
        }
        let release = self.instructions[2];
        self.map(|words| {
            let [owner] = words.after_compaction(&context.func)?;
            let null = Operand::selected(&context.func, owner) == Some(Operand::Constant(0));
            Some((context.observe_scoped_value(release, owner), null))
        })
        .ok_or_else(|| invalid("last-use retirement lost its compacted owner word"))
    }
}

impl Retirement<(usize, bool)> {
    /// Late identity forwarding can leave the retiring arm syntactically
    /// present even for a statically unowned row. Recheck its original edge
    /// in the retained function before discarding that arm.
    pub fn prune_null_guard(&self, context: &mut Context) -> bool {
        let (owner, null_at_lowering) = self.word;
        let Some(owner) = context.observed_value(owner) else {
            return false;
        };
        let f = &mut context.func;
        if !null_at_lowering || f.layout.inst_block(self.guard).is_none() {
            return false;
        }
        let InstructionData::Brif { arg, blocks: [_, skip], .. } = f.dfg.insts[self.guard] else {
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
        f.dfg.replace(self.guard).jump(target, &args);
        true
    }

    pub(super) fn bind(
        &self,
        context: &Context,
        declarations: Option<&ModuleDeclarations>,
        relays: &BTreeMap<ir::Inst, BoundRelease>,
    ) -> Option<Option<Helper>> {
        let f = &context.func;
        let (observed, null_at_lowering) = self.word;
        let owner = context.observed_value(observed);
        if self.instructions.iter().all(|&inst| f.layout.inst_block(inst).is_none()) {
            let null = null_at_lowering || owner.is_some_and(|owner| {
                Operand::selected(f, owner) == Some(Operand::Constant(0))
            });
            let unreachable = self.instructions.iter().all(|&inst| context.was_pruned_unreachable(inst));
            return (null || unreachable).then_some(None);
        }
        let owner = owner?;
        let markers = production_marks::retirement(self.id)?;
        bind_retirement(context, self.instructions, markers, declarations, relays, |value| {
            same_owner(f, owner, value)
        }).map(Some)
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

            let word = (context.observe_value(zero), true);
            let retirement = Retirement {
                id: 0,
                source: 0,
                scope: None,
                word,
                instructions: [exit; 3],
                guard,
            };
            assert_eq!(retirement.prune_null_guard(&mut context), !change_guard);
            context.flowgraph();
            assert_eq!(context.domtree.is_reachable(retire), change_guard);
        }
    }
}
