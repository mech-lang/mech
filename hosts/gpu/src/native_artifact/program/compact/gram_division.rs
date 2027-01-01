//! Normalize a sole-use symmetric Gram result before publishing either orientation.
use super::{
    ARRAY_OWNER, Arrays, Layout, LayoutKind, Operation, OwnerFlow, PreparedNativeProgram,
    ProductView, Recipe, View, Words, arrays, cell_count, numeric_product,
};
use crate::native_artifact::{
    NativeCompileError,
    compiler::f64_arithmetic,
    program::prepare::{
        numeric_binary::Kind,
        numeric_product_epilogues::{Candidate, Source, Step},
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{NativeMatchValue as Id, NativeScalarOp};
use std::collections::BTreeMap;

pub(in crate::native_artifact::program::compact) struct GramDivision<'a> {
    source: &'a Candidate,
    input: Id,
    divisor: Id,
    scalar: Option<(NativeScalarOp, [Id; 2])>,
    shapes: [Operation; 3],
    retire: Vec<usize>,
}

impl<'a> GramDivision<'a> {
    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &'a PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        views: &BTreeMap<usize, ProductView>,
        available: &impl Fn(usize) -> bool,
        can_resume: &impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        (0..actions.len())
            .filter_map(|entry| {
                let source = prepared.metadata().numeric_binary.transpose_epilogue(entry).filter(|proof| !proof.has_checks())?;
                if !can_resume(source.resume as usize)
                    || !source.steps.iter().all(|step| available(step.site() as usize))
                {
                    return None;
                }
                let [transpose, product, divide] = source.nodes.as_slice() else {
                    return None;
                };
                let Source::External(root) = transpose.inputs[0] else {
                    return None;
                };
                let [Source::Node(1), Source::External(divisor)] = divide.inputs else {
                    return None;
                };
                if product.inputs != [Source::Node(0), Source::External(root)]
                    || product.kind != Kind::Product
                    || divide.kind != Kind::Elementwise(NativeScalarOp::F64Div)
                    || divide.output != source.output
                    || views.get(&(transpose.site as usize)) != Some(&ProductView::BorrowedTranspose)
                    || views.get(&(product.site as usize))
                        != Some(&ProductView::SameSourceGram { diagonal_fill: None })
                {
                    return None;
                }
                let divisor = source.external[divisor];
                if !source.scalars.iter().any(|&(_, input)| input == divisor) {
                    return None;
                }
                let scalar = source.steps.iter().find_map(|step| match *step {
                    Step::ScalarOperand { op, inputs, output, .. } if output == divisor => {
                        Some((op, inputs))
                    }
                    _ => None,
                });
                let operation = |node: &crate::native_artifact::program::prepare::numeric_product_epilogues::Node| {
                    match actions.get(node.site as usize)? {
                        Recipe::Numeric { operation, output, .. } if *output == node.output => {
                            Some(*operation)
                        }
                        _ => None,
                    }
                };
                let shapes = [operation(transpose)?, operation(product)?, operation(divide)?];
                let ty = layout.ty(source.output.get());
                let owner = layout.slot(source.output.get()) + ARRAY_OWNER;
                let exit = source.resume as usize;
                if !matches!(ty.kind, LayoutKind::Array { .. }) || ty.owners != [ARRAY_OWNER]
                    || owners.live_at_entry(entry, owner)
                    || source.elided_values.iter().any(|&value| {
                        layout.ty(value).owners.iter().any(|&lane| {
                            owners.live_at_entry(exit, layout.slot(value) + lane)
                        })
                    })
                {
                    return None;
                }
                Some(Self {
                    source,
                    input: source.external[root],
                    divisor,
                    scalar,
                    shapes,
                    retire: owners.retire_bypass(entry, exit, &[owner]),
                })
            })
            .collect()
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.source.entry as usize
    }

    pub(in crate::native_artifact::program::compact) fn exit(&self) -> usize {
        self.source.resume as usize
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        serde_json::json!({"entry": self.entry(), "exit": self.exit()})
    }

    pub(in crate::native_artifact::program::compact) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        automatic: Value,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let checked = b.create_block();
        let ordinary = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        // A caller-funded heap must observe the original reservation sequence.
        b.ins().brif(automatic, checked, &[], ordinary, &[]);
        b.switch_to_block(checked);
        let input = View::read(b, words, layout, self.input, rejected)?;
        let columns = input.columns;
        self.shapes[0].check_shape(b, [columns, input.rows], rejected);
        for operation in &self.shapes[1..] {
            operation.check_shape(b, [columns, columns], rejected);
        }
        let count = cell_count(b, columns, columns, rejected);
        let read_scalar = |b: &mut FunctionBuilder<'_>, input: Id| {
            let bits = words.read(b, layout.slot(input.get()));
            b.ins().bitcast(types::F64, MemFlags::new(), bits)
        };
        let divisor = if let Some((op, [left, right])) = self.scalar {
            let left = read_scalar(b, left);
            let right = read_scalar(b, right);
            f64_arithmetic(b, op, left, right)
        } else {
            read_scalar(b, self.divisor)
        };
        arrays.source(self.source.nodes[1].site as usize);
        let element = layout.ty(self.source.output.get()).element()?;
        let mut result = arrays.allocate(b, count, element, false, rejected)?;
        let done = b.create_block();
        numeric_product::gram::emit_divided(
            b, input.data, result[0], count, columns, input.rows, divisor, done,
        );
        b.switch_to_block(done);
        arrays.work(b, arrays::work_events::CELLS, |_| count);
        result[1] = count;
        [result[3], result[4]] = [columns, columns];
        arrays.retain(b, result[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(self.source.output.get()), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}
