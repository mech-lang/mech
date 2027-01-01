//! Compact adapter for source-closed ordered sums and their pointwise consumers.
//! The same expression and sum emitter serves the resident compiler.
use super::{
    Arrays, Kernel, Layout, Operation, OwnerFlow, PreparedNativeProgram, ProductView, Recipe, View,
    Words, arrays, cell_count,
};
use crate::native_artifact::{
    NativeCompileError,
    compact_runtime::INVALID,
    compiler::guard,
    program::{
        codegen::numeric_product_epilogues::{
            CompactReductionVariance, emit_compact_reduction_broadcast, emit_compact_sum,
        },
        compact::layout::{ARRAY_OWNER, LayoutKind},
        prepare::{
            numeric_binary::Kind,
            numeric_product_epilogues::{Candidate, ReductionBroadcast, Source, Step},
        },
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::Module;
use std::collections::{BTreeMap, BTreeSet};
#[path = "ordered_reduction_normalization.rs"]
mod normalization;
#[path = "ordered_reduction_tail.rs"]
mod tail;

pub(in crate::native_artifact::program::compact) struct Reduction<'a> {
    recipe: &'a Candidate,
    operators: Vec<Operation>,
    axis: usize,
    sum: usize,
    broadcast: Option<ReductionBroadcast>,
    tail: Option<tail::Tail>,
    retire: Vec<usize>,
    normalization: Option<normalization::Normalization<'a>>,
}
impl<'a> Reduction<'a> {
    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &'a PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        pointwise_reuses: &[Option<super::MatrixReuse>],
        product_views: &BTreeMap<usize, ProductView>,
        site_available: impl Fn(usize) -> bool,
        continuation_available: impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let mut selected = Vec::new();
        let mut claimed = BTreeSet::new();
        for start in 0..actions.len() {
            let Some(recipe) = prepared.metadata().numeric_binary.epilogue(start) else {
                continue;
            };
            let resume = recipe.resume as usize;
            // The reduction owns its steps. A borrowed transpose remains
            // the emitted successor and consumes the published result.
            let can_resume = site_available(resume)
                || (product_views.get(&resume) == Some(&ProductView::BorrowedTranspose)
                    && continuation_available(resume));
            if !can_resume
                || !recipe.steps.iter().all(|step| {
                    let site = step.site() as usize;
                    !claimed.contains(&site) && site_available(site)
                })
            {
                continue;
            }
            if let Some(plan) = Self::derive(prepared, recipe, layout, owners, actions, |site| {
                !claimed.contains(&site) && site_available(site)
            }) {
                claimed.extend(recipe.steps.iter().map(|step| step.site() as usize));
                if let Some(tail) = &plan.tail {
                    claimed.extend(tail.sites.iter().map(|&site| site as usize));
                }
                selected.push(plan);
            }
        }
        for index in 0..selected.len() {
            let (leading, following) = selected.split_at_mut(index + 1);
            let first = &mut leading[index];
            let Some(second) = following.iter().find(|sum| sum.entry() == first.exit()) else {
                continue;
            };
            first.normalization = normalization::Normalization::derive(
                prepared,
                first,
                second,
                actions,
                layout,
                owners,
                pointwise_reuses,
                &site_available,
                &continuation_available,
            );
        }
        selected
    }

    fn derive(
        prepared: &PreparedNativeProgram,
        recipe: &'a Candidate,
        layout: &Layout,
        owners: &OwnerFlow,
        actions: &[Recipe],
        site_available: impl Fn(usize) -> bool,
    ) -> Option<Self> {
        let broadcast = recipe
            .reduction_broadcast()
            .filter(|route| route.input == route.broadcast.external);
        let (sum, axis) = broadcast
            .map(|route| (0, route.axis))
            .or_else(|| recipe.reduction())?;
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
        let tail = if broadcast.is_none() {
            tail::Tail::derive(prepared, recipe, actions).filter(|tail| {
                let value = tail.output.get();
                let ty = layout.ty(value);
                matches!(ty.kind, LayoutKind::Array { .. })
                    && ty.owners == [ARRAY_OWNER]
                    && !owners
                        .live_at_entry(recipe.entry as usize, layout.slot(value) + ARRAY_OWNER)
                    && !owners.live_at_entry(tail.exit, owner)
                    && site_available(tail.exit)
                    && tail.sites.iter().all(|&site| site_available(site as usize))
            })
        } else {
            None
        };
        let (exit, owner) = tail
            .as_ref()
            .map_or((recipe.resume as usize, owner), |tail| {
                (tail.exit, layout.slot(tail.output.get()) + ARRAY_OWNER)
            });
        let retire = owners.retire_bypass(recipe.entry as usize, exit, &[owner]);
        Some(Self {
            recipe,
            operators,
            axis,
            sum,
            broadcast,
            tail,
            retire,
            normalization: None,
        })
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.recipe.entry as usize
    }

    pub(in crate::native_artifact::program::compact) fn exit(&self) -> usize {
        if let Some(normalization) = &self.normalization {
            normalization.exit
        } else {
            self.tail
                .as_ref()
                .map_or(self.recipe.resume as usize, |tail| tail.exit)
        }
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
        if let Some(tail) = &self.tail {
            report["scalar_map_broadcast"] = serde_json::json!({
                "sites": tail.sites,
                "store": tail.store,
            });
        }
        if let Some(normalization) = &self.normalization {
            report["centered_variance"] = normalization.summary();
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
        check_shapes(
            b,
            &self.operators,
            self.sum,
            self.broadcast.is_some(),
            matrix,
            reduced,
            rejected,
        );
        let variance = self.normalization.as_ref().map(|normalization| {
            normalization.check_and_bind(b, words, layout, matrix, reduced, rejected)
        });
        let result = if let Some(normalization) = &self.normalization {
            normalization.output
        } else {
            self.tail
                .as_ref()
                .map_or(self.recipe.output, |tail| tail.output)
        }
        .get();
        let mut axes = if self.broadcast.is_some() {
            matrix
        } else {
            reduced
        };
        let count = cell_count(b, axes[0], axes[1], rejected);
        let store = if let Some(tail) = &self.tail {
            let fits = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, count, u32::MAX as i64);
            guard(b, fits, rejected, INVALID);
            axes = [one, count];
            tail.operation.check_shape(b, axes, rejected);
            tail.store
        } else {
            self.recipe.nodes.last().expect("proved result").site as usize
        };
        arrays.source(store);
        let mut result_view =
            arrays.allocate(b, count, layout.ty(result).element()?, false, rejected)?;
        let done = b.create_block();
        if let Some(broadcast) = self.broadcast {
            let scalar = broadcast
                .normalize
                .map(|operand| inputs[operand.external].0);
            let variance = variance
                .as_ref()
                .map(|(inputs, tail)| CompactReductionVariance {
                    recipe: self
                        .normalization
                        .as_ref()
                        .expect("proved normalization")
                        .recipe,
                    inputs,
                    tail: *tail,
                });
            emit_compact_reduction_broadcast(
                b,
                broadcast,
                inputs[broadcast.input].0,
                scalar,
                matrix,
                result_view[0],
                variance,
                done,
            );
        } else {
            let tail = self.tail.as_ref().map(|tail| tail.bind(b, words, layout));
            emit_compact_sum(
                b,
                self.recipe,
                &inputs,
                result_view[0],
                count,
                matrix[self.axis],
                self.axis,
                tail,
                done,
            );
        }
        b.switch_to_block(done);
        arrays.work(b, arrays::work_events::CELLS, |_| count);
        let retire = if let Some(normalization) = &self.normalization {
            arrays.source(normalization.divide);
            arrays.work(b, arrays::work_events::CELLS, |_| count);
            &normalization.retire
        } else {
            &self.retire
        };
        result_view[1] = count;
        [result_view[3], result_view[4]] = axes;
        arrays.retain(b, result_view[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(result), &result_view);
        arrays.retire(b, words, retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}

fn check_shapes(
    b: &mut FunctionBuilder<'_>,
    operators: &[Operation],
    sum: usize,
    broadcast: bool,
    matrix: [Value; 2],
    reduced: [Value; 2],
    rejected: Block,
) {
    for (step, operation) in operators.iter().enumerate() {
        let full = step < sum || (broadcast && step + 1 == operators.len());
        let axes = if full { matrix } else { reduced };
        if matches!(operation.kernel, Kernel::Elementwise(_)) {
            for axis in axes {
                let fits = b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThanOrEqual, axis, u32::MAX as i64);
                guard(b, fits, rejected, INVALID);
            }
        }
        operation.check_shape(b, axes, rejected);
    }
}
