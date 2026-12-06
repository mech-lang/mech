//! Fuse the sole-use result of scaling an exact matrix into its binary consumer.
use super::{
    Arrays, Kernel, Layout, LayoutKind, Operation, OwnerFlow, PointwiseReuse,
    PreparedNativeProgram, Recipe, Source, View, Words, arrays,
};
use crate::native_artifact::{
    NativeCompileError, compact_runtime::INVALID, compiler::guard, program::codegen::numeric_binary,
};
use cranelift_codegen::ir::{Block, FuncRef, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeIterationTerminator as Terminator, NativeMatchTerminator as Term,
    NativeProgramReadRole as Read, NativeScalarOp as Op,
};

use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct ScaleAndCombine {
    pub entry: usize,
    consumer: usize,
    pub exit: usize,
    scale: Operation,
    operation: Operation,
    op: Op,
    scalar: Source,
    scaled_matrix: Source,
    peer: Source,
    output: Source,
    scalar_first: bool,
    scaled_first: bool,
    retire: Vec<usize>,
}

impl ScaleAndCombine {
    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        reuses: &[Option<PointwiseReuse>],
        available: &impl Fn(usize) -> bool,
        can_resume: &impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let plan = prepared.plan();
        let facts = plan.facts();
        let scalar = |value: Source| {
            matches!(
                &layout.ty(value.get()).kind,
                LayoutKind::Scalar {
                    bytes: 8,
                    float: true,
                    ..
                }
            )
        };
        let matrix =
            |value: Source| matches!(&layout.ty(value.get()).kind, LayoutKind::Array { .. });
        let planned: BTreeMap<_, _> = actions
            .iter()
            .enumerate()
            .filter_map(|(entry, action)| {
                let Recipe::Numeric {
                    operation: scale,
                    operands,
                    output: scaled,
                } = action
                else {
                    return None;
                };
                let [lhs, rhs] = *operands.as_ref() else {
                    return None;
                };
                let (factor, scaled_matrix, scalar_first) =
                    match (scalar(lhs), matrix(rhs), matrix(lhs), scalar(rhs)) {
                        (true, true, _, _) => (lhs, rhs, true),
                        (_, _, true, true) => (rhs, lhs, false),
                        _ => return None,
                    };
                let block = plan.blocks().get(entry)?;
                if scale.kernel != Kernel::Elementwise(Op::F64Mul)
                    || block.iteration().is_some()
                    || !available(entry)
                    || plan.activation_boundary() == Some(entry as u32)
                {
                    return None;
                }
                let Terminator::Scalar(Term::Jump(next)) = block.terminator() else {
                    return None;
                };
                let consumer = next as usize;
                let finish = plan.blocks().get(consumer)?;
                if finish.iteration().is_some()
                    || !available(consumer)
                    || plan.activation_boundary() == Some(next)
                    || facts.predecessors(next).ok()? != [entry as u32]
                    || facts.read_roles(*scaled).ok()? != [Read::Action(next)]
                {
                    return None;
                }
                let Recipe::Numeric {
                    operation,
                    operands,
                    output,
                } = actions.get(consumer)?
                else {
                    return None;
                };
                let Kernel::Elementwise(op @ (Op::F64Add | Op::F64Sub)) = operation.kernel else {
                    return None;
                };
                let (peer, scaled_first) = match *operands.as_ref() {
                    [lhs, rhs] if lhs == *scaled && rhs != *scaled => (rhs, true),
                    [lhs, rhs] if rhs == *scaled && lhs != *scaled => (lhs, false),
                    _ => return None,
                };
                let Terminator::Scalar(Term::Jump(exit)) = finish.terminator() else {
                    return None;
                };
                let exit = exit as usize;
                let reuse = reuses[consumer]?;
                if reuse.operand != usize::from(scaled_first)
                    || !matrix(peer)
                    || !matrix(*output)
                    || !can_resume(exit)
                    || owners.live_at_entry(entry, reuse.result_owner)
                    || owners.live_at_entry(exit, layout.slot(scaled.get()) + super::ARRAY_OWNER)
                {
                    return None;
                }
                let route = Self {
                    entry,
                    consumer,
                    exit,
                    scale: *scale,
                    operation: *operation,
                    op,
                    scalar: factor,
                    scaled_matrix,
                    peer,
                    output: *output,
                    scalar_first,
                    scaled_first,
                    retire: owners.retire_bypass(entry, exit, &[reuse.result_owner]),
                };
                Some((entry, route))
            })
            .collect();

        // Select connected chains of scaling and same-cell combination.
        // This amortizes the alternate checked routes across multiple
        // eliminated passes over a common accumulator.
        let mut connected = BTreeSet::new();
        for route in planned.values() {
            let Some(next) = planned.get(&route.exit) else {
                continue;
            };
            if next.peer == route.output
                && facts
                    .read_roles(route.output)
                    .ok()
                    .is_some_and(|reads| reads == [Read::Action(next.consumer as u32)])
            {
                connected.extend([route.entry, next.entry]);
            }
        }
        planned
            .into_values()
            .filter(|route| connected.contains(&route.entry))
            .collect()
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        serde_json::json!({ "entry": self.entry, "consumer": self.consumer, "exit": self.exit })
    }

    pub(in crate::native_artifact::program::compact) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        requires_source: FuncRef,
        unbounded: Option<Value>,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let inspect = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        let unbounded = unbounded.unwrap_or_else(|| {
            let mode = b.ins().call(requires_source, &[arrays.heap]);
            let bounded = b.inst_results(mode)[0];
            b.ins().icmp_imm(IntCC::Equal, bounded, 0)
        });
        b.ins().brif(unbounded, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        let matrix = View::read(b, words, layout, self.scaled_matrix, rejected)?;
        let peer = View::read(b, words, layout, self.peer, rejected)?;
        let axes = [matrix.rows, matrix.columns];
        for (extent, peer_axis) in axes.into_iter().zip([peer.rows, peer.columns]) {
            let exact = b.ins().icmp(IntCC::Equal, extent, peer_axis);
            let fits = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, extent, u32::MAX as i64);
            let valid = b.ins().band(exact, fits);
            guard(b, valid, rejected, INVALID);
        }
        self.scale.check_shape(b, axes, rejected);
        self.operation.check_shape(b, axes, rejected);
        let disjoint = peer.disjoint(b, &matrix);
        arrays.source(self.consumer);
        let mut result = arrays.pointwise_destination(
            b,
            &[
                peer.data,
                peer.len,
                peer.capacity,
                peer.rows,
                peer.columns,
                peer.owner,
            ],
            peer.len,
            layout.ty(self.output.get()).element()?,
            Some(disjoint),
            rejected,
        )?;
        let done = b.create_block();
        let factor_bits = words.read(b, layout.slot(self.scalar.get()));
        numeric_binary::emit_scaled_binary(
            b,
            self.op,
            [matrix.data, peer.data],
            factor_bits,
            self.scalar_first,
            self.scaled_first,
            result[0],
            peer.len,
            done,
        );
        b.switch_to_block(done);
        arrays.work(b, arrays::work_events::CELLS, |_| peer.len);
        result[1] = peer.len;
        [result[3], result[4]] = axes;
        arrays.retain(b, result[super::ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(self.output.get()), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry);
        Ok(())
    }
}
