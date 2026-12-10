//! Current row words carried across value compaction and ordinary selection.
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

pub(in crate::native_artifact::program::compact) struct Publication([usize; 6]);

impl Publication {
    pub fn observe(context: &mut Context, values: [ir::Value; 6]) -> Self {
        Self(values.map(|value| context.observe_value(value)))
    }

    pub(super) fn matches(&self, context: &Context, lane: usize, value: ir::Value) -> bool {
        self.0
            .get(lane)
            .and_then(|&index| context.observed_value(index))
            .is_some_and(|expected| context.func.dfg.try_resolve_aliases(value) == Some(expected))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, types};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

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
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize();
        let words =
            Words::before_compaction(&context.func, values[..6].try_into().unwrap()).unwrap();
        context.func.dfg.compact_values();
        let words = words.after_compaction(&context.func).unwrap();
        let binding = Publication::observe(&mut context, words);
        let wrong = context.func.dfg.block_params(head)[6];
        for (lane, word) in words.into_iter().enumerate() {
            assert!(binding.matches(&context, lane, word));
            assert!(!binding.matches(&context, lane, wrong));
        }
    }
}
