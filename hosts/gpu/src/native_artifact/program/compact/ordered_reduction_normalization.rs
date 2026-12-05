//! Join a column-centering broadcast and a sole-use ordered variance chain.
use super::{
    Kernel, Operation, OwnerFlow, PreparedNativeProgram, Recipe, Reduction, check_shapes, tail,
};
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::{
    codegen::numeric_product_epilogues::CompactReductionTail,
    compact::layout::{ARRAY_OWNER, Layout, LayoutKind},
    prepare::{
        numeric_binary::Kind,
        numeric_maps::immutable_before,
        numeric_product_epilogues::{Candidate, Source},
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, Value, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeIterationTerminator as Terminator, NativeMatchTerminator as Term, NativeMatchValue,
    NativeProgramReadRole as Read, NativeScalarOp as Op,
};

pub(super) struct Normalization<'a> {
    pub(super) recipe: &'a Candidate,
    operators: Vec<Operation>,
    tail: tail::Tail,
    matrix_input: usize,
    operation: Operation,
    pub(super) output: NativeMatchValue,
    pub(super) divide: usize,
    pub(super) exit: usize,
    pub(super) retire: Vec<usize>,
}

impl<'a> Normalization<'a> {
    pub(super) fn derive(
        prepared: &PreparedNativeProgram,
        centered: &Reduction<'a>,
        variance: &Reduction<'a>,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        pointwise_reuses: &[Option<super::super::PointwiseReuse>],
        site_available: &impl Fn(usize) -> bool,
        continuation_available: &impl Fn(usize) -> bool,
    ) -> Option<Self> {
        let broadcast = centered.broadcast?;
        let center = centered.recipe;
        let recipe = variance.recipe;
        let tail = variance.tail.as_ref()?;
        let facts = prepared.plan().facts();
        if broadcast.axis != 0
            || broadcast.broadcast.operation != Op::F64Sub
            || variance.axis != 0
            || variance.sum != 1
            || center.parent.is_some()
            || recipe.parent.is_some()
            || facts.predecessors(recipe.entry).ok()? != [center.end]
        {
            return None;
        }

        let matrix_input = recipe
            .external
            .iter()
            .position(|&value| value == center.output)?;
        let matrix = Source::External(matrix_input);
        let square = &recipe.nodes[0];
        if square.kind != Kind::Elementwise(Op::F64Mul)
            || square.inputs != [matrix; 2]
            || recipe.nodes[1].operands() != [Source::Node(0)]
            || !recipe.nodes[2..].iter().all(|node| {
                node.operands().iter().all(|source| match *source {
                    Source::Node(at) => at >= variance.sum,
                    Source::External(at) => at != matrix_input,
                })
            })
            || !recipe.external.iter().enumerate().all(|(at, &value)| {
                at == matrix_input
                    || (recipe.scalars.iter().any(|&(i, _)| i == at)
                        && facts
                            .definition_sites(value.get())
                            .is_ok_and(|sites| sites.len() == 1)
                        && immutable_before(&facts, value, center.entry, None) == Ok(true))
            })
            || !tail.available_before(&facts, center.entry)
        {
            return None;
        }

        let divide = tail.exit;
        let Recipe::Numeric {
            operation,
            operands,
            output,
        } = actions.get(divide)?
        else {
            return None;
        };
        let Terminator::Scalar(Term::Jump(exit)) = prepared.plan().blocks()[divide].terminator()
        else {
            return None;
        };
        let input_owner = layout.slot(center.output.get()) + ARRAY_OWNER;
        let output_owner = layout.slot(output.get()) + ARRAY_OWNER;
        if operation.kernel != Kernel::Elementwise(Op::F64Div)
            || operands.as_ref() != [center.output, tail.output]
            || !pointwise_reuses[divide].is_some_and(|proof| {
                proof.operand == 0 && proof.storage() == (input_owner, output_owner, true)
            })
            || !matches!(layout.ty(output.get()).kind, LayoutKind::Array { .. })
            || layout.ty(output.get()).owners != [ARRAY_OWNER]
            || owners.live_at_entry(centered.entry(), output_owner)
            || !site_available(divide)
            || !continuation_available(exit as usize)
            || facts.predecessors(divide as u32).ok()? != [tail.store as u32]
            || facts.read_roles(tail.output).ok()? != [Read::Action(divide as u32)]
            || facts.read_roles(center.output).ok()?.iter().any(|role| {
                !matches!(*role, Read::Action(site) if site == square.site || site == divide as u32)
            })
        {
            return None;
        }

        Some(Self {
            recipe,
            operators: variance.operators.clone(),
            tail: tail.clone(),
            matrix_input,
            operation: *operation,
            output: *output,
            divide,
            exit: exit as usize,
            retire: owners.retire_bypass(centered.entry(), exit as usize, &[output_owner]),
        })
    }

    pub(super) fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "variance_entry": self.recipe.entry,
            "variance_operations": self.recipe.nodes.iter().map(|node| node.site).collect::<Vec<_>>(),
            "scale_store": self.tail.store,
            "normalize": self.divide,
            "output": self.output,
        })
    }

    pub(super) fn check_and_bind(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        matrix: [Value; 2],
        reduced: [Value; 2],
        rejected: Block,
    ) -> (Vec<(Value, bool)>, CompactReductionTail) {
        // The reduced rectangle is already one row. The scalar collection
        // sees exactly that many cells, including empty and odd column counts.
        check_shapes(b, &self.operators, 1, false, matrix, reduced, rejected);
        self.tail.operation.check_shape(b, reduced, rejected);
        self.operation.check_shape(b, matrix, rejected);
        let inputs = self
            .recipe
            .external
            .iter()
            .enumerate()
            .map(|(at, value)| {
                // The only matrix leaf is consumed directly as the squared term.
                if at == self.matrix_input {
                    (b.ins().iconst(types::I64, 0), false)
                } else {
                    (words.read(b, layout.slot(value.get())), true)
                }
            })
            .collect();
        (inputs, self.tail.bind(b, words, layout))
    }
}
