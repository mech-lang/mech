//! Bind ordinary last-use retirement to the exact owner selected by the emitter.
use super::{
    invalid,
    production_marks,
    production_operands::Operand,
    production_spans::bind_retirement,
    production_values::Words,
    resources::production::Helper,
};
use crate::native_artifact::{
    NativeCompileError,
    program::compact::release_stubs::BoundRelease,
};
use cranelift_codegen::{Context, ir};
use cranelift_module::ModuleDeclarations;
use std::collections::BTreeMap;

pub(in crate::native_artifact::program::compact) struct Retirement<W> {
    pub id: u32,
    pub source: u32,
    pub scope: Option<u32>,
    pub word: W,
    pub instructions: [ir::Inst; 3],
}

impl<W> Retirement<W> {
    fn map<T>(self, bind: impl FnOnce(W) -> Option<T>) -> Option<Retirement<T>> {
        Some(Retirement {
            id: self.id,
            source: self.source,
            scope: self.scope,
            word: bind(self.word)?,
            instructions: self.instructions,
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
        self.map(|words| {
            let [owner] = words.after_compaction(&context.func)?;
            let null = Operand::selected(&context.func, owner) == Some(Operand::Constant(0));
            Some((context.observe_value(owner), null))
        })
        .ok_or_else(|| invalid("last-use retirement lost its compacted owner word"))
    }
}

impl Retirement<(usize, bool)> {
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
            f.dfg.try_resolve_aliases(value) == Some(owner)
        }).map(Some)
    }
}
