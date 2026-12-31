//! Fuse the sole immediate binary consumer of a private range result.
//! Inputs to the producer are immutable. An exclusive final-use operand
//! of its consumer can be overwritten only on a total periodic traversal.
//! Every decline leaves both source owners intact.
use super::super::layout::Type;
use super::*;
use crate::native_artifact::program::{
    codegen::{PeriodicShape, RangeRuns},
    prepare::numeric_maps::Region,
};
use mech_engine::{
    ComprehensionKind,
    native_artifact::{
        NativeIterationAction as Action, NativeIterationTerminator as Term,
        NativeMatchAction as Scalar, NativeMatchTerminator as Branch,
        NativeProgramReadRole as Read,
    },
};
use std::collections::BTreeMap;

#[path = "range_bounds.rs"]
mod bounds;
use bounds::Bound;

#[path = "range_expansion.rs"]
pub(in crate::native_artifact::program::compact) mod expansion;

#[path = "grid_fusion/mod.rs"]
pub(in crate::native_artifact::program::compact) mod grid_fusion;

#[path = "periodic_pipeline.rs"]
pub(in crate::native_artifact::program::compact) mod pipeline;

pub(in crate::native_artifact::program::compact) struct Tail {
    bound: Option<Bound>,
    scalar_inputs: Vec<u32>,
    operation: Operation,
    peer: Source,
    op: NativeScalarOp,
    map_first: bool,
    pub(in crate::native_artifact::program::compact) reuse: Option<PeriodicShape>,
    output: usize,
    after: Block,
    retire: Vec<usize>,
}

impl Tail {
    pub(in crate::native_artifact::program::compact) fn derive(
        prepared: &PreparedNativeProgram,
        region: &Region,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        reuses: &[Option<MatrixReuse>],
        available: impl Fn(usize) -> bool,
        resume: impl Fn(usize) -> Option<Block>,
    ) -> Option<Self> {
        let plan = prepared.plan();
        let collection = &plan.collections()[region.collection as usize];
        let source = collection.output();
        if !region.range
            || collection.kind() != ComprehensionKind::Matrix
            || !region
                .sites
                .iter()
                .all(|&s| plan.activation_boundary() != Some(s) && available(s as usize))
        {
            return None;
        }
        let jump = |at: u32| {
            if plan.activation_boundary() == Some(at) || !available(at as usize) {
                return None;
            }
            let Term::Scalar(Branch::Jump(next)) = plan.blocks()[at as usize].terminator() else {
                return None;
            };
            Some(next)
        };
        let finish = collection.finish();
        if jump(region.exit)? != finish
            || !matches!(
                plan.blocks()[region.exit as usize].action(),
                Action::Scalar(Scalar::None)
            )
        {
            return None;
        }
        let consumer = jump(finish)?;
        let exit = jump(consumer)? as usize;
        let Recipe::Numeric {
            operation,
            operands,
            output,
        } = &actions[consumer as usize]
        else {
            return None;
        };
        let Kernel::Elementwise(
            op @ (NativeScalarOp::F64Add | NativeScalarOp::F64Sub | NativeScalarOp::F64Mul),
        ) = operation.kernel
        else {
            return None;
        };
        let [left, right] = *operands.as_ref() else {
            return None;
        };
        let (peer, map_first) = if left == source {
            (right, true)
        } else if right == source {
            (left, false)
        } else {
            return None;
        };
        let facts = plan.facts();
        let entry = region.header as usize;
        let output_owner = layout.slot(output.get()) + ARRAY_OWNER;
        if peer == source
            || facts.read_roles(source).ok()? != [Read::Action(consumer)]
            || facts.predecessors(consumer).ok()? != [finish]
            || layout.ty(peer.get()).owners != [ARRAY_OWNER]
            || layout.ty(output.get()).owners != [ARRAY_OWNER]
            || !matches!(layout.ty(peer.get()).kind, LayoutKind::Array { .. })
            || !matches!(layout.ty(output.get()).kind, LayoutKind::Array { .. })
            || !owners.live_at_entry(entry, layout.slot(peer.get()) + ARRAY_OWNER)
            || owners.live_at_entry(entry, output_owner)
            || owners.live_at_entry(exit, layout.slot(source.get()) + ARRAY_OWNER)
        {
            return None;
        }
        let runs = RangeRuns::derive(plan, region)?;
        let reuse = reuses[consumer as usize]
            .filter(|r| r.operand == usize::from(map_first))
            .and_then(|_| runs.periodic_shape());
        let guarded = reuse.is_some() && runs.has_checks();
        let bound = guarded.then(|| Bound::derive(plan, &[(region, None)])).flatten();
        let reuse = reuse.filter(|_| !guarded || bound.is_some());
        let scalar_inputs = bound.iter().flat_map(|_| region.captures.iter().copied())
            .filter(|&id| plan.values()[id as usize].scalar_kind()
                == Some(mech_engine::native_artifact::NativeScalarKind::F64))
            .collect();
        Some(Self {
            reuse,
            bound,
            scalar_inputs,
            operation: *operation,
            peer,
            op,
            map_first,
            output: layout.slot(output.get()),
            after: resume(exit)?,
            retire: owners.retire_bypass(entry, exit, &[output_owner]),
        })
    }

    pub(in crate::native_artifact::program::compact) fn bind(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        element: &Type,
        views: &[[Value; 4]],
        captures: &BTreeMap<u32, Value>,
        first: Value,
        count: Value,
        decline: Block,
    ) -> Result<((Value, NativeScalarOp, bool), Vec<Value>), NativeCompileError> {
        let peer = View::read(b, words, layout, self.peer, decline)?;
        let one = b.ins().iconst(types::I64, 1);
        for (actual, expected) in [(peer.rows, one), (peer.columns, count)] {
            let matches = b.ins().icmp(IntCC::Equal, actual, expected);
            guard(b, matches, decline, INVALID);
        }
        self.operation.check_shape(b, [one, count], decline);
        let result = if let Some(shape) = self.reuse {
            let mut valid = shape.matches(b, captures, first, count);
            for &[base, len, rows, cols] in views {
                // checked_map_inputs already proved length <= capacity.
                View::validate(b, base, len, len, rows, cols, decline);
                let different = peer.disjoint_span(b, base, len);
                valid = b.ins().band(valid, different);
            }
            if let Some(bound) = self.bound {
                for &[data, len, ..] in views {
                    bound.matrix(b, data, len, decline);
                }
                for id in &self.scalar_inputs {
                    bound.scalar(b, captures[id], decline);
                }
            }
            let source = [
                peer.data,
                peer.len,
                peer.capacity,
                peer.rows,
                peer.columns,
                peer.owner,
            ];
            arrays.last_use_destination(b, &source, count, element, Some(valid), decline)?
        } else {
            arrays.allocate(b, count, element, false, decline)?
        };
        Ok(((peer.data, self.op, self.map_first), result))
    }

    pub(in crate::native_artifact::program::compact) fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        arrays: &Arrays,
        result: &[Value],
        error: Block,
    ) {
        arrays.work(b, arrays::work_events::CELLS, |_| result[1]);
        arrays.retain(b, result[ARRAY_OWNER]);
        arrays::write(words, b, self.output, result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(self.after, &[]);
    }
}
