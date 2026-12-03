//! Compact adapter for source-closed ordered sums and their pointwise consumers.
//! The same expression and sum emitter serves the resident compiler.
use super::{
    Arrays, Kernel, Layout, Operation, OwnerFlow, PreparedNativeProgram, Recipe, View, Words,
    arrays, cell_count,
};
use crate::native_artifact::{
    NativeCompileError,
    compact_runtime::INVALID,
    compiler::guard,
    program::{
        codegen::numeric_product_epilogues::{emit_compact_reduction_broadcast, emit_compact_sum},
        compact::layout::{ARRAY_OWNER, LayoutKind},
        prepare::{
            numeric_binary::Kind,
            numeric_product_epilogues::{Candidate, ReductionBroadcast, Source, Step},
        },
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::Module;
use std::collections::BTreeSet;

pub(in crate::native_artifact::program::compact) struct Reduction<'a> {
    recipe: &'a Candidate,
    operators: Vec<Operation>,
    axis: usize,
    sum: usize,
    broadcast: Option<ReductionBroadcast>,
    retire: Vec<usize>,
}
impl<'a> Reduction<'a> {
    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &'a PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        site_available: impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let mut selected = Vec::new();
        let mut claimed = BTreeSet::new();
        for start in 0..actions.len() {
            let Some(recipe) = prepared.metadata().numeric_binary.epilogue(start) else {
                continue;
            };
            if !site_available(recipe.resume as usize)
                || !recipe.steps.iter().all(|step| {
                    let site = step.site() as usize;
                    !claimed.contains(&site) && site_available(site)
                })
            {
                continue;
            }
            if let Some(plan) = Self::derive(recipe, layout, owners, actions) {
                claimed.extend(recipe.steps.iter().map(|step| step.site() as usize));
                selected.push(plan);
            }
        }
        selected
    }

    fn derive(
        recipe: &'a Candidate,
        layout: &Layout,
        owners: &OwnerFlow,
        actions: &[Recipe],
    ) -> Option<Self> {
        let broadcast = recipe.reduction_broadcast()
            .filter(|route| route.input == route.broadcast.external);
        let (sum, axis) = broadcast.map(|route| (0, route.axis)).or_else(|| recipe.reduction())?;
        if recipe.nodes.len() < 2
            || recipe
                .steps
                .iter()
                .any(|step| matches!(step, Step::ScalarOperand { .. }))
        {
            return None;
        }
        let scalars = |at| recipe.scalars.iter().any(|&(i, _)| i == at);
        // Every pointwise producer needs a matrix at the current domain.
        // Matrix leaves share the producer shape. Completed sums use a
        // separate reduced shape and can only combine with scalar leaves.
        for (at, node) in recipe.nodes.iter().enumerate() {
            if at != sum
                && (!matches!(node.kind, Kind::Elementwise(_) | Kind::Unary(_))
                    || !node.operands().iter().any(|source| match *source {
                        Source::External(i) => !scalars(i),
                        Source::Node(_) => true,
                    }))
            {
                return None;
            }
        }
        if recipe.external.iter().enumerate().all(|(i, _)| scalars(i)) {
            return None;
        }
        let operators = recipe
            .nodes
            .iter()
            .map(|node| match actions.get(node.site as usize)? {
                Recipe::Numeric {
                    operation, output, ..
                } if *output == node.output => Some(*operation),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let ty = layout.ty(recipe.output.get());
        if !matches!(ty.kind, LayoutKind::Array { .. }) || ty.owners != [ARRAY_OWNER] {
            return None;
        }
        let owner = layout.slot(recipe.output.get()) + ARRAY_OWNER;
        if owners.live_at_entry(recipe.entry as usize, owner)
            || recipe.elided_values.iter().any(|&value| {
                layout.ty(value).owners.iter().any(|&lane| {
                    owners.live_at_entry(recipe.resume as usize, layout.slot(value) + lane)
                })
            })
        {
            return None;
        }
        let retire = owners.retire_bypass(recipe.entry as usize, recipe.resume as usize, &[owner]);
        Some(Self {
            recipe,
            operators,
            axis,
            sum,
            broadcast,
            retire,
        })
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.recipe.entry as usize
    }

    pub(in crate::native_artifact::program::compact) fn exit(&self) -> usize {
        self.recipe.resume as usize
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        let mut report = serde_json::json!({
            "entry": self.entry(),
            "exit": self.exit(),
            "axis": self.axis,
            "sum": self.recipe.nodes[self.sum].site,
            "operations": self.recipe.nodes.iter().map(|node| node.site).collect::<Vec<_>>(),
            "elided_values": self.recipe.elided_values,
        });
        if self.broadcast.is_some() {
            report["consumer_broadcast"] = true.into();
        }
        report
    }

    pub(in crate::native_artifact::program::compact) fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let inspect = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        let requires_source =
            arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
        let requires_source = module.declare_func_in_func(requires_source, b.func);
        let call = b.ins().call(requires_source, &[arrays.heap]);
        let bounded = b.inst_results(call)[0];
        b.ins().brif(bounded, ordinary, &[], inspect, &[]);
        b.switch_to_block(inspect);
        let mut geometry: Option<[cranelift_codegen::ir::Value; 2]> = None;
        let mut inputs = Vec::new();
        for (index, &source) in self.recipe.external.iter().enumerate() {
            if self.recipe.scalars.iter().any(|&(i, _)| i == index) {
                inputs.push((words.read(b, layout.slot(source.get())), true));
            } else {
                let view = View::read(b, words, layout, source, rejected)?;
                let axes = [view.rows, view.columns];
                if let Some(current) = geometry {
                    for (actual, expected) in axes.into_iter().zip(current) {
                        let same = b.ins().icmp(IntCC::Equal, actual, expected);
                        guard(b, same, rejected, INVALID);
                    }
                } else {
                    geometry = Some(axes);
                }
                inputs.push((view.data, false));
            }
        }
        let matrix = geometry.expect("proved matrix term");
        let one = b.ins().iconst(types::I64, 1);
        let mut reduced = matrix;
        reduced[self.axis] = one;
        for (step, op) in self.operators.iter().enumerate() {
            let full = step < self.sum
                || (self.broadcast.is_some() && step + 1 == self.operators.len());
            let axes = if full { matrix } else { reduced };
            if matches!(op.kernel, Kernel::Elementwise(_)) {
                for axis in axes {
                    let fits =
                        b.ins()
                            .icmp_imm(IntCC::UnsignedLessThanOrEqual, axis, u32::MAX as i64);
                    guard(b, fits, rejected, INVALID);
                }
            }
            op.check_shape(b, axes, rejected);
        }

        let result = self.recipe.output.get();
        let axes = if self.broadcast.is_some() { matrix } else { reduced };
        let count = cell_count(b, axes[0], axes[1], rejected);
        arrays.source(self.recipe.nodes.last().expect("proved result").site as usize);
        let mut result_view =
            arrays.allocate(b, count, layout.ty(result).element()?, false, rejected)?;
        let done = b.create_block();
        if let Some(broadcast) = self.broadcast {
            let scalar = broadcast.normalize.map(|operand| inputs[operand.external].0);
            emit_compact_reduction_broadcast(
                b, broadcast, inputs[broadcast.input].0, scalar, matrix, result_view[0], done,
            );
        } else {
            emit_compact_sum(
                b, self.recipe, &inputs, result_view[0], count, matrix[self.axis], self.axis, done,
            );
        }
        b.switch_to_block(done);
        arrays.work(b, arrays::work_events::CELLS, |_| count);
        result_view[1] = count;
        [result_view[3], result_view[4]] = axes;
        arrays.retain(b, result_view[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(result), &result_view);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}
