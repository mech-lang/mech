//! Tile three periodic maps when two buffers can alternate roles. Every
//! access to a changing input must be within one cell of the destination.
use super::*;
use crate::native_artifact::{
    compiler::offset,
    program::compact::collections::{Collections, linear_map_body},
};
use cranelift_codegen::ir::{StackSlot, StackSlotData, StackSlotKind};
use cranelift_module::Module;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeCollectionSource as Input,
    NativeControlLoop as Loop, NativeProgramArtifactPlan as Plan,
};

struct Stage<'a> {
    region: &'a Region,
    moving: u32,
    lengths: Vec<Option<i32>>,
}
pub(in crate::native_artifact::program::compact) struct Pipeline<'a> {
    stages: [Stage<'a>; 3],
    bound: Option<Bound>,
    side: u32,
    tail: Tail,
    output: usize,
    after: Block,
    retire: Vec<usize>,
}

impl<'a> Pipeline<'a> {
    pub(in crate::native_artifact::program::compact) fn derive(
        prepared: &'a PreparedNativeProgram,
        collections: &'a Collections,
        first: &'a Region,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        reuses: &[Option<MatrixReuse>],
        available: impl Fn(usize) -> bool + Copy,
        resume: impl Fn(usize) -> Option<Block> + Copy,
    ) -> Option<Self> {
        let plan = prepared.plan();
        if !first.range || first.matrices.is_empty() {
            return None;
        }
        let entry = first.header as usize;
        let jump = |site: u32| {
            if plan.activation_boundary() == Some(site) || !available(site as usize) {
                return None;
            }
            let Term::Scalar(Branch::Jump(next)) = plan.blocks()[site as usize].terminator() else {
                return None;
            };
            Some(next)
        };
        let finish = |r: &Region| {
            let c = &plan.collections()[r.collection as usize];
            if c.kind() != ComprehensionKind::Matrix
                || !r.range
                || !r
                    .sites
                    .iter()
                    .all(|&s| plan.activation_boundary() != Some(s) && available(s as usize))
                || jump(r.exit)? != c.finish()
                || !matches!(
                    plan.blocks()[r.exit as usize].action(),
                    Action::Scalar(Scalar::None)
                )
            {
                return None;
            }
            jump(c.finish())
        };
        let begin = finish(first)?;
        let facts = plan.facts();
        // The first cursor is already checked at its header. The next two
        // setups must build exactly the same 0..n³ range with private bounds.
        let following = |begin: u32| {
            let Action::CollectionBegin { collection } = *plan.blocks()[begin as usize].action()
            else {
                return None;
            };
            let mut site = jump(begin)?;
            if matches!(
                plan.blocks()[site as usize].action(),
                Action::Scalar(Scalar::None)
            ) {
                site = jump(site)?;
            }
            let mul = |site: u32| {
                let Action::Scalar(Scalar::Primitive {
                    op: NativeScalarOp::U64Mul,
                    operands,
                    output,
                }) = plan.blocks()[site as usize].action()
                else {
                    return None;
                };
                Some(([operands[0], operands[1]], *output))
            };
            let ([n, y], square) = mul(site)?;
            let site = jump(site)?;
            let ([a, z], cube) = mul(site)?;
            if n != y
                || a != square
                || z != n
                || facts.read_roles(square).ok()? != [Read::Action(site)]
            {
                return None;
            }
            let site = jump(site)?;
            let Action::PrepareU64Range { iteration } = *plan.blocks()[site as usize].action()
            else {
                return None;
            };
            let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else {
                return None;
            };
            let Input::U64Range(range) = generator.source() else {
                return None;
            };
            let [lo, hi] = *range.operands();
            if range.template().primitive() != Primitive::RangeExclusive
                || hi != cube
                || !plan.constants().iter().any(|c| {
                    c.value() == lo && matches!(c.constant().data(), mech_core::ValueData::U64(0))
                })
                || facts.read_roles(cube).ok()? != [Read::Action(site)]
            {
                return None;
            }
            let init = jump(site)?;
            if !matches!(*plan.blocks()[init as usize].action(), Action::Initialize { iteration: id } if id == iteration)
            {
                return None;
            }
            let header = jump(init)?;
            let r = collections.linear_region(prepared, header as usize, iteration)?;
            (r.collection == collection && r.iteration == iteration && r.header == header)
                .then_some((r, n.get()))
        };
        let (second, side) = following(begin)?;
        let consumer = finish(second)?;
        let mut tail = Tail::derive(
            prepared, second, actions, layout, owners, reuses, available, resume,
        )?;
        tail.reuse?;
        let Recipe::Numeric { output: next, .. } = &actions[consumer as usize] else {
            return None;
        };
        let after = jump(consumer)?;
        // A checked matrix edge forwards the entire pointwise result.
        // Consume it only if the unchecked value cannot escape and all
        // three stages are proved finite before the first window starts.
        let (setup, next, checked) = match &actions[after as usize] {
            Recipe::FiniteMatrix { source, output } => {
                if source != next
                    || facts.read_roles(*source).ok()? != [Read::Action(after)]
                    || facts.predecessors(after).ok()? != [consumer]
                    || layout.ty(output.get()).owners != [ARRAY_OWNER]
                    || !matches!(layout.ty(output.get()).kind, LayoutKind::Array { .. })
                {
                    return None;
                }
                tail.output = layout.slot(output.get());
                (jump(after)?, output, true)
            }
            _ => (after, next, false),
        };
        let (third, n) = following(setup)?;
        let exit = finish(third)? as usize;
        let temp = plan.collections()[first.collection as usize].output();
        let peer = tail.peer.get();
        if side != n
            || !first.captures.contains(&side)
            || !facts.read_roles(temp).ok()?.iter().all(
                |role| matches!(role, Read::Action(s) if second.reads.iter().any(|r| r.site == *s)),
            )
            || owners.live_at_entry(exit, layout.slot(peer) + ARRAY_OWNER)
            || owners.live_at_entry(exit, layout.slot(temp.get()) + ARRAY_OWNER)
            || owners.live_at_entry(exit, layout.slot(second.output) + ARRAY_OWNER)
        {
            return None;
        }
        // Captures are already immutable in each region. A later stage
        // must not read a scalar first defined by a bypassed setup.
        let ready = |id| {
            facts.definition_sites(id).is_ok_and(|defs| {
                defs.iter()
                    .filter_map(|d| d.site())
                    .all(|at| facts.strictly_dominates(at, first.header).unwrap_or(false))
            })
        };
        let stage = |r: &'a Region, moving: u32| {
            let (dim, lengths) = RangeRuns::derive(plan, r)?.window_inputs(moving)?;
            if dim != side || r.captures.iter().any(|&v| v != side && !ready(v)) {
                return None;
            }
            for m in &r.matrices {
                if m.value != moving
                    && ([peer, temp.get(), next.get(), second.output, third.output]
                        .contains(&m.value)
                        || !owners.live_at_entry(entry, layout.slot(m.value) + ARRAY_OWNER))
                {
                    return None;
                }
            }
            Some(Stage {
                region: r,
                moving,
                lengths,
            })
        };
        let stages = [
            stage(first, peer)?,
            stage(second, temp.get())?,
            stage(third, next.get())?,
        ];
        let checked = checked || stages.iter().any(|stage| {
            RangeRuns::derive(plan, stage.region).is_some_and(|runs| runs.has_checks())
        });
        let bound = if checked {
            Some(Bound::derive(plan, &[(first, None), (second, Some(tail.op)), (third, None)])?)
        } else {
            None
        };
        let output = layout.slot(third.output);
        let produced = [tail.output + ARRAY_OWNER, output + ARRAY_OWNER];
        if !owners.live_at_entry(entry, layout.slot(peer) + ARRAY_OWNER)
            || produced.iter().any(|&s| owners.live_at_entry(entry, s))
        {
            return None;
        }
        Some(Self {
            stages,
            bound,
            side,
            tail,
            output,
            after: resume(exit)?,
            retire: owners.retire_bypass(entry, exit, &produced),
        })
    }
}
impl Pipeline<'_> {
    pub(in crate::native_artifact::program::compact) fn emit<M: Module>(
        &self,
        module: &mut M,
        range_runs: &mut Vec<serde_json::Value>,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        layout: &Layout,
        words: &Words,
        arrays: &Arrays,
        directory: Option<(u32, StackSlot)>,
        first: Value,
        count: Value,
        result: &[Value],
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let straight = b.create_block();
        let decline = b.create_block();
        b.append_block_param(decline, types::I64);
        b.set_cold_block(decline);
        let failed = b.create_block();
        b.set_cold_block(failed);
        let n = words.read(b, layout.slot(self.side));
        let one = b.ins().iconst(types::I64, 1);
        for (cc, v, k) in [
            (IntCC::Equal, first, 0),
            (IntCC::UnsignedGreaterThanOrEqual, n, DEPTH),
            (IntCC::UnsignedLessThanOrEqual, n, 512),
        ] {
            let valid = b.ins().icmp_imm(cc, v, k);
            guard(b, valid, decline, INVALID);
        }
        let remainder = b.ins().band_imm(n, 1);
        let aligned = b.ins().icmp_imm(IntCC::Equal, remainder, 0);
        guard(b, aligned, decline, INVALID);
        let square = b.ins().imul(n, n);
        let cube = b.ins().imul(square, n);
        let exact = b.ins().icmp(IntCC::Equal, count, cube);
        guard(b, exact, decline, INVALID);

        let peer = View::read(b, words, layout, self.tail.peer, decline)?;
        for (v, w) in [
            (peer.rows, one),
            (peer.columns, count),
            (peer.capacity, count),
        ] {
            let same = b.ins().icmp(IntCC::Equal, v, w);
            guard(b, same, decline, INVALID);
        }
        self.tail.operation.check_shape(b, [one, count], decline);
        let owned = b.ins().icmp_imm(IntCC::NotEqual, peer.owner, 0);
        guard(b, owned, decline, INVALID);
        let refs = b.ins().load(types::I64, MemFlags::new(), peer.owner, 0);
        let exclusive = b.ins().icmp_imm(IntCC::Equal, refs, 1);
        guard(b, exclusive, decline, INVALID);
        let original = [peer.data, count, count, one, count, peer.owner];
        let temporary = [result[0], count, count, one, count, result[5]];

        if let Some(bound) = self.bound {
            bound.matrix(b, peer.data, count, decline);
        }
        let mut checked_inputs = std::collections::BTreeSet::new();
        let mut calls = Vec::new();
        for (i, stage) in self.stages.iter().enumerate() {
            let (source, dest) = if i == 1 {
                (temporary, original)
            } else {
                (original, temporary)
            };
            let region = stage.region;
            let mut packet = Vec::new();
            for (matrix, extent) in region.matrices.iter().zip(&stage.lengths) {
                if matrix.value == stage.moving {
                    packet.extend([source[0], count, one, count]);
                    continue;
                }
                let pos = layout.slot(matrix.value);
                let lanes = std::array::from_fn(|lane| words.read(b, pos + lane));
                let other = View::from_lanes(b, lanes, decline);
                let separate = peer.disjoint(b, &other);
                guard(b, separate, decline, INVALID);
                let row = b.ins().icmp_imm(IntCC::Equal, other.rows, 1);
                let column = b.ins().icmp_imm(IntCC::Equal, other.columns, 1);
                let vector = b.ins().bor(row, column);
                guard(b, vector, decline, INVALID);
                let required = extent.map_or(count, |k| b.ins().iconst(types::I64, i64::from(k)));
                let fits = b
                    .ins()
                    .icmp(IntCC::UnsignedGreaterThanOrEqual, other.len, required);
                guard(b, fits, decline, INVALID);
                if let Some(bound) = self.bound
                    && checked_inputs.insert(matrix.value)
                {
                    bound.matrix(b, other.data, other.len, decline);
                }
                packet.extend([other.data, other.len, other.rows, other.columns]);
            }
            // Retain the ordinary leaf's literal shape checks for all
            // matrices, including the two internal moving grids.
            for (matrix, view) in region.matrices.iter().zip(packet.chunks_exact(4)) {
                crate::native_artifact::program::codegen::numeric_map::guard_matrix_view(
                    b,
                    plan.values()[matrix.value as usize].definition().body(),
                    matrix.width,
                    view.try_into().unwrap(),
                    straight,
                );
            }
            for &id in &region.captures {
                let word = words.read(b, layout.slot(id));
                if let Some(bound) = self.bound
                    && plan.values()[id as usize].scalar_kind()
                        == Some(mech_engine::native_artifact::NativeScalarKind::F64)
                    && checked_inputs.insert(id)
                {
                    bound.scalar(b, word, decline);
                }
                packet.push(word);
            }
            let slot = b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                (packet.len() * 8) as u32,
                3,
            ));
            for (word, v) in packet.into_iter().enumerate() {
                b.ins().stack_store(v, slot, offset(word)?);
            }
            let packet = b.ins().stack_addr(types::I64, slot, 0);
            let combine = (i == 1).then_some((self.tail.op, self.tail.map_first));
            let repeated = directory.and_then(|(id, slot)| {
                let (port, index) = RangeRuns::derive(plan, region)?.repeated_input()?;
                (id == port && id != stage.moving).then_some((index, slot))
            });
            let body = linear_map_body::define(
                module,
                range_runs,
                plan,
                region,
                combine,
                i == 1,
                repeated.map(|r| r.0),
                true,
                false,
            )?;
            let body = module.declare_func_in_func(body, b.func);
            let mut args = vec![first, count, packet, dest[0]];
            if combine.is_some() {
                args.push(peer.data);
            }
            if let Some((_, slot)) = repeated {
                args.push(b.ins().stack_addr(types::I64, slot, 0));
            }
            calls.push(Call { body, args });
        }
        schedule(b, &calls, n, count, failed);
        for (base, view) in [(self.tail.output, original), (self.output, temporary)] {
            arrays.retain(b, view[5]);
            arrays::write(words, b, base, &view);
        }
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(self.after, &[]);

        // A leaf status after admission would indicate a compiler error.
        // Never replay the source against a partially updated input.
        b.switch_to_block(failed);
        arrays.free_private(b, result[5], error);
        let status = b.ins().iconst(types::I64, INVALID as i64);
        b.ins().jump(error, &[status.into()]);
        b.switch_to_block(decline);
        b.ins().jump(straight, &[]);
        b.switch_to_block(straight);
        Ok(())
    }
}
struct Call {
    body: cranelift_codegen::ir::FuncRef,
    args: Vec<Value>,
}

impl Call {
    fn run(&self, b: &mut FunctionBuilder<'_>, window: [Value; 4], failed: Block) {
        let mut args = self.args.clone();
        args.extend(window);
        let call = b.ins().call(self.body, &args);
        let status = b.inst_results(call)[0];
        let ok = b.create_block();
        b.ins().brif(status, failed, &[], ok, &[]);
        b.switch_to_block(ok);
    }
}

struct Axis {
    from: Value,
    to: Value,
    last: Value,
    step: Value,
    limit: Value,
}
impl Axis {
    fn new(b: &mut FunctionBuilder<'_>, from: Value, rows: i64, step: Value, limit: Value) -> Self {
        let span = b.ins().imul_imm(step, rows);
        let end = b.ins().iadd(from, span);
        let to = b.ins().umin(end, limit);
        let last = b.ins().icmp(IntCC::Equal, to, limit);
        Self {
            from,
            to,
            last,
            step,
            limit,
        }
    }
    fn interior(&self, b: &mut FunctionBuilder<'_>, lag: i64) -> [Value; 3] {
        let skip = b.ins().imul_imm(self.step, lag);
        let first = b.ins().icmp_imm(IntCC::Equal, self.from, 0);
        let lo = b.ins().isub(self.from, skip);
        let lo = b.ins().select(first, skip, lo);
        let hi = b.ins().isub(self.to, skip);
        let hi = b.ins().select(self.last, self.limit, hi);
        [lo, hi, skip]
    }
}

// Keep the two live grids near each other in cache. Limit the side to
// the range where even two rolling expressions fit at least four rows.
const ROWS: i64 = 8;
const DEPTH: i64 = 64;
// The third stage needs a nonempty first interior after skipping two
// lines at both ends of each dimension.
const _: () = assert!(ROWS > 4 && DEPTH > 4);

// Each downstream stage trails its producer by one row and one plane.
// At the periodic seam the low coordinates depend on the final tile,
// so finish them there. Each row is produced once. The same distance
// protects the reads of the old buffer before it is overwritten.
fn schedule(b: &mut FunctionBuilder<'_>, calls: &[Call], n: Value, count: Value, failed: Block) {
    let plane = b.ins().imul(n, n);
    let zero = b.ins().iconst(types::I64, 0);
    let planes = b.create_block();
    let z = b.append_block_param(planes, types::I64);
    let rows = b.create_block();
    let y = b.append_block_param(rows, types::I64);
    b.ins().jump(planes, &[zero.into()]);
    b.switch_to_block(planes);
    let z = Axis::new(b, z, DEPTH, plane, count);
    b.ins().jump(rows, &[zero.into()]);
    b.switch_to_block(rows);
    let y = Axis::new(b, y, ROWS, n, plane);
    calls[0].run(b, [y.from, y.to, z.from, z.to], failed);
    for (lag, call) in calls.iter().enumerate().skip(1) {
        let [y0, y1, dy] = y.interior(b, lag as i64);
        let [z0, z1, dz] = z.interior(b, lag as i64);
        call.run(b, [y0, y1, z0, z1], failed);
        for (condition, window) in [
            (y.last, [zero, dy, z0, z1]),
            (z.last, [y0, y1, zero, dz]),
            (b.ins().band(y.last, z.last), [zero, dy, zero, dz]),
        ] {
            let edge = b.create_block();
            let done = b.create_block();
            b.ins().brif(condition, edge, &[], done, &[]);
            b.switch_to_block(edge);
            call.run(b, window, failed);
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
        }
    }
    let next = b.create_block();
    let done = b.create_block();
    b.ins().brif(y.last, next, &[], rows, &[y.to.into()]);
    b.switch_to_block(next);
    b.ins().brif(z.last, done, &[], planes, &[z.to.into()]);
    b.switch_to_block(done);
}
