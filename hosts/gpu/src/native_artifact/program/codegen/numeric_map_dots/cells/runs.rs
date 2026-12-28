//! Strip-mine flat range maps at changes of quotient, remainder and control.
//! At the start of a run each integer is a checked word plus a known stride
//! times the local offset. Shorten the run until every operation and chosen
//! edge holds throughout. Only then issue the independent F64 loads.
//!
//! General runs use a private result and can replay the source loop. A
//! complete periodic traversal may consume a separate last-use operand
//! after proving that no failure is possible during the traversal.
use super::{ResultMasks, require};
use crate::native_artifact::{
    NativeCompileError, compiler::primitive, program::prepare::numeric_maps::Region,
};
use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Terminator,
    NativeMatchAction as Scalar, NativeMatchTerminator as Term, NativeProgramArtifactPlan as Plan,
    NativeScalarKind as Kind, NativeScalarOp as Op,
};
use std::collections::BTreeMap;

mod expansion;
mod packed;
mod periodic;
mod repeated;
pub(in crate::native_artifact::program) use repeated::Repeated;
pub(in crate::native_artifact::program) use periodic::{PeriodicShape,bands};

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program) struct PeriodicStats {
    pub dimensions: u8,
    pub expressions: usize,
    pub saved_ops: usize,
    pub scratch_bytes: u32,
}

enum FloatStep {
    Read(u32),
    Forward(u32, u32),
    Binary(u32, Op, [u32; 2]),
}

pub(in crate::native_artifact::program) struct RangeRuns<'a> {
    plan: &'a Plan,
    region: &'a Region,
    checked: bool,
    stride: BTreeMap<u32, u8>,
    nodes: Vec<Node>,
}

// Merge index-only diamonds, including their phi copies. Where control
// changes the floating point expression, keep distinct continuations so
// inactive reads are never speculated. Bound splitting independently of
// the number of source paths.
struct Node {
    site: u32,
    floats: Vec<u32>,
    edges: Vec<usize>,
}

fn traces(plan: &Plan, region: &Region) -> Option<Vec<Node>> {
    let first = *region.body.first()?;
    let mut pending = BTreeMap::from([(first, BTreeMap::from([(Vec::new(), 0usize)]))]);
    // Bound both index CFG growth and duplication of the cell body
    // across selected paths before constructing any Cranelift blocks.
    const MAX_NODES: usize = 512;
    let mut float_budget = MAX_NODES;
    let mut nodes = vec![None];
    let latch = plan.iterations()[region.iteration as usize]
        .as_ref()
        .latch();
    for &site in &region.body {
        let block = &plan.blocks()[site as usize];
        let floating = match block.action() {
            Action::LibraryCall { .. } => true,
            Action::Scalar(Scalar::Copy { output, .. } | Scalar::Primitive { output, .. }) => {
                plan.values()[output.get() as usize].scalar_kind() == Some(Kind::F64)
            }
            _ => false,
        };
        for (mut floats, index) in pending.remove(&site)? {
            if floating {
                floats.push(site);
            }
            let mut edges = Vec::new();
            if matches!(block.action(), Action::CollectionPush { .. }) {
                float_budget = float_budget.checked_sub(floats.len())?;
                if block.terminator() != Terminator::Scalar(Term::Jump(latch)) {
                    return None;
                }
            } else {
                let successors = match block.terminator() {
                    Terminator::Scalar(Term::Jump(to)) => vec![to],
                    Terminator::Scalar(Term::Branch { yes, no, .. }) => vec![yes, no],
                    Terminator::Scalar(Term::LiteralBranch {
                        left,
                        right,
                        yes,
                        no,
                    }) if [left, right].iter().all(|v| {
                        plan.values()[v.get() as usize].scalar_kind() == Some(Kind::Bool)
                    }) =>
                    {
                        vec![yes, no]
                    }
                    Terminator::Scalar(Term::Reject | Term::IntegrityFailure) => vec![],
                    _ => return None,
                };
                for to in successors {
                    let target = pending
                        .entry(to)
                        .or_default()
                        .entry(floats.clone())
                        .or_insert_with(|| {
                            nodes.push(None);
                            nodes.len() - 1
                        });
                    edges.push(*target);
                }
            }
            if nodes.len() > MAX_NODES {
                return None;
            }
            nodes[index] = Some(Node {
                site,
                floats,
                edges,
            });
        }
    }
    nodes.into_iter().collect()
}

impl<'a> RangeRuns<'a> {
    pub(in crate::native_artifact::program) fn derive(
        plan: &'a Plan,
        region: &'a Region,
    ) -> Option<Self> {
        if !region.range
            || !region.nested.is_empty()
            || region.rectangle.is_some()
            || region.reduction.is_some()
            || region.output_width != 8
            || region.reads.is_empty()
            || region.reads.iter().any(|read| {
                read.indices.len() != 1
                    || plan.values()[read.output as usize].scalar_kind() != Some(Kind::F64)
            })
            || plan.values()[region.result as usize].scalar_kind() != Some(Kind::F64)
        {
            return None;
        }
        // Fixed stride-two indexing can instead visit the two residue
        // classes separately. All writes still use the original ordinal.
        let mut constants = BTreeMap::new();
        for c in plan.constants() {
            if let mech_core::ValueData::U64(n) = c.constant().data() {
                constants.insert(c.value().get(), *n);
            }
        }
        // A branch can write the same immutable phi at multiple sites.
        // A folded product must be the only definition of its value.
        let mut definitions = BTreeMap::new();
        for &site in &region.steps {
            if let Action::Scalar(Scalar::Copy { output, .. } | Scalar::Primitive { output, .. }) =
                plan.blocks()[site as usize].action()
            {
                *definitions.entry(output.get()).or_insert(0usize) += 1;
            }
        }
        let mut checked = false;
        let mut divided = false;
        let mut step = 1;
        for &site in &region.steps {
            if let Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) = plan.blocks()[site as usize].action()
                && let [a, d] = &operands[..]
            {
                if matches!(op, Op::U64Div | Op::U64Rem) {
                    divided = true;
                    if a.get() == region.element && constants.get(&d.get()) == Some(&2) {
                        step = 2;
                    }
                }
                if *op == Op::U64Mul
                    && definitions[&output.get()] == 1
                    && let (Some(a), Some(d)) = (constants.get(&a.get()), constants.get(&d.get()))
                    && let Some(n) = a.checked_mul(*d)
                {
                    constants.insert(output.get(), n);
                }
            }
        }
        if !divided && !(region.steps.len() == 1 && region.reads[0].indices == [region.element]) {
            return None;
        }
        let mut stride: BTreeMap<u32, u8> = region.captures.iter().map(|&v| (v, 0)).collect();
        stride.insert(region.element, step);
        for &site in &region.steps {
            let (out, delta) = match plan.blocks()[site as usize].action() {
                Action::LibraryCall { .. } => continue,
                Action::Scalar(Scalar::Copy { source, output }) => {
                    if plan.values()[output.get() as usize].scalar_kind() == Some(Kind::F64) {
                        continue;
                    }
                    (output.get(), *stride.get(&source.get())?)
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    use Op::*;
                    if *op == F64RequireFinite {
                        checked = true;
                        continue;
                    }
                    if matches!(op, F64Add | F64Sub | F64Mul | F64Div) {
                        continue;
                    }
                    let [a, d] = &operands[..] else { return None };
                    let (x, y) = (*stride.get(&a.get())?, *stride.get(&d.get())?);
                    let delta = match op {
                        U64Add => x + y,
                        U64Sub => x.checked_sub(y)?,
                        U64Mul if x == 0 && y == 0 => 0,
                        U64Mul if y == 0 => {
                            x.checked_mul(u8::try_from(*constants.get(&d.get())?).ok()?)?
                        }
                        U64Mul if x == 0 => {
                            y.checked_mul(u8::try_from(*constants.get(&a.get())?).ok()?)?
                        }
                        U64Div | U64Rem if y == 0 => {
                            // When the divisor divides x exactly, every lane
                            // has the same remainder. Otherwise stop at wrap.
                            if let Some(&k) = constants.get(&d.get())
                                && k > 0
                                && u64::from(x) % k == 0
                            {
                                if *op == U64Div {
                                    (u64::from(x) / k) as u8
                                } else {
                                    0
                                }
                            } else if *op == U64Div {
                                0
                            } else {
                                x
                            }
                        }
                        U64Eq | U64Ne | U64Lt | U64Le | U64Gt | U64Ge => 0,
                        _ => return None,
                    };
                    (output.get(), delta)
                }
                _ => return None,
            };
            // A phi may select different origins, but all incoming strides
            // must agree. This makes the inner addressing mode static.
            if delta > 2 || stride.insert(out, delta).is_some_and(|s| s != delta) {
                return None;
            }
        }
        let nodes = traces(plan, region)?;
        if checked {
            use crate::native_artifact::program::prepare::numeric_maps::checks;
            for node in &nodes {
                if matches!(plan.blocks()[node.site as usize].action(), Action::CollectionPush { .. })
                    && !checks::uncovered(plan, &node.floats, region.result).is_empty()
                {
                    return None;
                }
            }
        }
        Some(Self {
            plan,
            region,
            checked,
            stride,
            nodes,
        })
    }

    pub(in crate::native_artifact::program) const DIRECTORY_BYTES: u32 = 8 + repeated::LIMIT as u32;
    // Decoding is shared by the vector and scalar emitters and by
    // plane reuse. A finite check forwards its exact operand bits only
    // after derive has proved coverage on every observed trace. Borrowed
    // destinations additionally require the preflight magnitude proof.
    fn float_step(&self, site: u32) -> FloatStep {
        match self.plan.blocks()[site as usize].action() {
            Action::LibraryCall { output, .. } => FloatStep::Read(output.get()),
            Action::Scalar(Scalar::Copy { source, output }) => {
                FloatStep::Forward(output.get(), source.get())
            }
            Action::Scalar(Scalar::Primitive { op, output, operands }) => match (*op, &operands[..]) {
                (Op::F64RequireFinite, [x]) => FloatStep::Forward(output.get(), x.get()),
                (op, [x, y]) => FloatStep::Binary(output.get(), op, [x.get(), y.get()]),
                _ => unreachable!("proved FP64 trace"),
            },
            _ => unreachable!("proved FP64 trace"),
        }
    }

    // Use the identical sequence of source operations for vector evaluation
    // and for both lanes of an exceptional pair. Only the loads differ.
    fn evaluate(
        &self,
        b: &mut FunctionBuilder<'_>,
        mut values: BTreeMap<u32, Value>,
        list: &[u32],
        mut computed: impl FnMut(&mut FunctionBuilder<'_>, u32, Value),
        mut read: impl FnMut(&mut FunctionBuilder<'_>, u32) -> Value,
    ) -> Value {
        for &site in list {
            let (id, value) = match self.float_step(site) {
                FloatStep::Read(output) => (output, read(b, site)),
                FloatStep::Forward(output, source) => (output, values[&source]),
                FloatStep::Binary(output, op, [x, y]) => {
                    let value = crate::native_artifact::compiler::f64_arithmetic(
                        b, op, values[&x], values[&y],
                    );
                    if matches!(op, Op::F64Add | Op::F64Mul) {
                        b.func.preserve_value_placement(value);
                    }
                    (output, value)
                }
            };
            computed(b, id, value);
            values.insert(id, value);
        }
        values[&self.region.result]
    }

    pub(in crate::native_artifact::program) fn repeated_input(&self) -> Option<(u32, usize)> {
        let mut ports = self
            .region
            .matrices
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                self.plan
                    .inputs()
                    .iter()
                    .any(|p| p.value().get() == m.value)
            })
            .peekable();
        ports.peek()?;
        let grid = periodic::Periodic::derive(self)?;
        ports.find_map(|(index, m)| grid.only_center(self, index).then_some((m.value, index)))
    }

    pub(in crate::native_artifact::program) fn has_checks(&self) -> bool {
        self.checked
    }
    pub(in crate::native_artifact::program) fn window_inputs(
        &self,
        moving: u32,
    ) -> Option<(u32, Vec<Option<i32>>)> {
        periodic::Periodic::derive(self)?.window_inputs(self, moving)
    }
    pub(in crate::native_artifact::program) fn periodic_shape(&self) -> Option<PeriodicShape> {
        periodic::Periodic::derive(self).map(|grid| grid.shape)
    }
    // The window caller validates all bindings, extents and destinations
    // for every stage before the first call. A stage cannot decline midway.
    pub(in crate::native_artifact::program) fn emit_window(
        &self,
        b: &mut FunctionBuilder<'_>,
        first: Value,
        count: Value,
        output: Value,
        matrices: &[[Value; 4]],
        captures: &BTreeMap<u32, Value>,
        combine: Option<(Value, Op, bool)>,
        directory: Option<(usize, Value)>,
        window: [Value; 4],
        miss: Block,
    ) -> PeriodicStats {
        let grid = periodic::Periodic::derive(self).expect("proved periodic window");
        let (expressions, saved_ops) = grid
            .emit(
                self,
                b,
                first,
                count,
                output,
                matrices,
                captures,
                combine,
                combine.is_some(),
                directory,
                Some(window),
                miss,
                miss,
            )
            .expect("rolling periodic window");
        PeriodicStats {
            dimensions: 3,
            expressions,
            saved_ops,
            scratch_bytes: periodic::SCRATCH_BYTES,
        }
    }
    pub(in crate::native_artifact::program) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        first: Value,
        count: Value,
        output: Value,
        matrices: &[[Value; 4]],
        captures: &BTreeMap<u32, Value>,
        combine: Option<(Value, Op, bool)>,
        reusable: bool,
        directory: Option<(usize, Value)>,
        miss: Block,
    ) -> Result<(Option<PeriodicStats>, bool), NativeCompileError> {
        for (matrix, &view) in self.region.matrices.iter().zip(matrices) {
            let (_, rows, columns) =
                crate::native_artifact::program::codegen::numeric_map::guard_matrix_view(
                    b,
                    self.plan.values()[matrix.value as usize]
                        .definition()
                        .body(),
                    matrix.width,
                    view,
                    miss,
                );
            let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
            let col = b.ins().icmp_imm(IntCC::Equal, columns, 1);
            let vector = b.ins().bor(row, col);
            require(b, vector, miss);
        }
        let expanded = (!reusable)
            .then(|| expansion::Expansion::derive(self))
            .flatten()
            .map(|expansion| {
                let done = b.create_block();
                let fallback = b.create_block();
                expansion.emit(
                    self,
                    b,
                    first,
                    count,
                    output,
                    matrices[0],
                    captures,
                    combine,
                    miss,
                    fallback,
                );
                b.ins().jump(done, &[]);
                b.switch_to_block(fallback);
                done
            });
        // Keep the ordinary checked run loop for odd extents, partial
        // traversals and other shapes the same source can receive.
        let periodic = periodic::Periodic::derive(self).map(|grid| {
            let fallback = b.create_block();
            let done = b.create_block();
            let (expressions, saved_ops) = grid
                .emit(
                    self, b, first, count, output, matrices, captures, combine, reusable,
                    directory, None, fallback, miss,
                )
                .unwrap_or_default();
            b.ins().jump(done, &[]);
            b.switch_to_block(fallback);
            (
                done,
                PeriodicStats {
                    dimensions: grid.shape.dimensions,
                    expressions,
                    saved_ops,
                    scratch_bytes: if expressions > 0 {
                        periodic::SCRATCH_BYTES
                    } else {
                        0
                    },
                },
            )
        });
        // Generic runs may decline after making progress. They must
        // never write into a borrowed final-use operand.
        if reusable {
            let private = b.ins().icmp(IntCC::NotEqual, output, combine.unwrap().0);
            require(b, private, miss);
        }
        let zero = b.ins().iconst(types::I64, 0);
        let last = b.ins().iadd_imm(count, -1);
        let end = b.ins().iadd(first, last);
        let fits = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, end, first);
        require(b, fits, miss);
        let words: BTreeMap<_, _> = self
            .stride
            .keys()
            .map(|&id| (id, b.declare_var(types::I64)))
            .collect();
        for (&id, &value) in captures {
            b.def_var(words[&id], value);
        }
        let streams: BTreeMap<_, _> = self
            .region
            .reads
            .iter()
            .map(|r| (r.site, b.declare_var(types::I64)))
            .collect();
        let masks = ResultMasks::new(b);
        let limit = b.declare_var(types::I64);
        let step = self.stride[&self.region.element];
        let head = b.create_block();
        let at = b.append_block_param(head, types::I64);
        let exit = b.create_block();
        let error = b.create_block();
        b.append_block_param(error, types::I64);
        b.set_cold_block(error);
        let blocks: Vec<_> = self.nodes.iter().map(|_| b.create_block()).collect();
        b.ins().jump(head, &[zero.into()]);
        b.switch_to_block(head);
        let remaining = b.ins().isub(last, at);
        let bound = scale_down(b, remaining, step);
        b.def_var(limit, bound);
        let source = b.ins().iadd(first, at);
        b.def_var(words[&self.region.element], source);
        b.ins().jump(blocks[0], &[]);

        for (node, &block) in self.nodes.iter().zip(&blocks) {
            b.switch_to_block(block);
            let original = &self.plan.blocks()[node.site as usize];
            match original.action() {
                Action::LibraryCall { .. } => {
                    let read = self
                        .region
                        .reads
                        .iter()
                        .find(|r| r.site == node.site)
                        .expect("closed scalar read");
                    let [base, len, ..] = matrices[read.matrix];
                    let id = read.indices[0];
                    let index = b.use_var(words[&id]);
                    let ordinal = b.ins().iadd_imm(index, -1);
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, ordinal, len);
                    require(b, valid, miss);
                    let slope = self.stride[&id];
                    if slope != 0 {
                        let available = b.ins().isub(len, index);
                        clip(b, limit, available, slope);
                    }
                    let displacement = b.ins().ishl_imm(ordinal, 3);
                    let address = b.ins().iadd(base, displacement);
                    b.def_var(streams[&node.site], address);
                }
                Action::Scalar(Scalar::Copy { source, output })
                    if words.contains_key(&output.get()) =>
                {
                    let value = b.use_var(words[&source.get()]);
                    b.def_var(words[&output.get()], value);
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) if words.contains_key(&output.get()) => {
                    let a = operands[0].get();
                    let d = operands[1].get();
                    let args = [a, d].map(|id| b.use_var(words[&id]));
                    let value = primitive(b, *op, &args, error);
                    let slopes = [a, d, output.get()].map(|id| self.stride[&id]);
                    constrain(b, limit, *op, args, slopes, value);
                    b.def_var(words[&output.get()], value);
                }
                Action::CollectionPush { .. } => {
                    let delta = b.use_var(limit);
                    let n = b.ins().iadd_imm(delta, 1);
                    let bytes = b.ins().ishl_imm(at, 3);
                    let dest = b.ins().iadd(output, bytes);
                    let peer = combine.map(|(ptr, op, left)| (b.ins().iadd(ptr, bytes), op, left));
                    self.inner(b, &node.floats, &streams, captures, masks, dest, n, peer)?;
                    let advance = b.ins().imul_imm(n, i64::from(step));
                    let next = b.ins().iadd(at, advance);
                    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, count);
                    let done = if step == 1 { exit } else { b.create_block() };
                    b.ins().brif(more, head, &[next.into()], done, &[]);
                    if step == 2 {
                        b.switch_to_block(done);
                        let parity = b.ins().band_imm(at, 1);
                        let even = b.ins().icmp_imm(IntCC::Equal, parity, 0);
                        let has_odd = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, count, 1);
                        let again = b.ins().band(even, has_odd);
                        let one = b.ins().iconst(types::I64, 1);
                        b.ins().brif(again, head, &[one.into()], exit, &[]);
                    }
                    continue;
                }
                _ => {}
            }
            let edge = |i: usize| blocks[node.edges[i]];
            match original.terminator() {
                Terminator::Scalar(Term::Jump(_)) => {
                    b.ins().jump(edge(0), &[]);
                }
                Terminator::Scalar(Term::Branch { condition, .. }) => {
                    let test = b.use_var(words[&condition.get()]);
                    b.ins().brif(test, edge(0), &[], edge(1), &[]);
                }
                Terminator::Scalar(Term::LiteralBranch { left, right, .. }) => {
                    let [l, r] = [left, right].map(|id| b.use_var(words[&id.get()]));
                    let test = b.ins().icmp(IntCC::Equal, l, r);
                    b.ins().brif(test, edge(0), &[], edge(1), &[]);
                }
                _ => {
                    b.ins().jump(miss, &[]);
                }
            }
        }
        b.switch_to_block(error);
        b.ins().jump(miss, &[]);
        b.switch_to_block(exit);
        masks.validate(b, miss);
        if let Some((done, _)) = periodic {
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
        }
        if let Some(done) = expanded {
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
        }
        Ok((periodic.map(|(_, stats)| stats), expanded.is_some()))
    }
}

// The bound is the inclusive last local lane, so even a singleton run
// requires no special arithmetic at u64::MAX.
fn scale_down(b: &mut FunctionBuilder<'_>, n: Value, step: u8) -> Value {
    if step == 1 { n } else { b.ins().ushr_imm(n, 1) }
}

fn clip(b: &mut FunctionBuilder<'_>, limit: Variable, room: Value, step: u8) {
    let room = scale_down(b, room, step);
    let last = b.use_var(limit);
    let shorter = b.ins().umin(last, room);
    b.def_var(limit, shorter);
}

fn constrain(
    b: &mut FunctionBuilder<'_>,
    limit: Variable,
    op: Op,
    [left, right]: [Value; 2],
    [x, y, z]: [u8; 3],
    value: Value,
) {
    use Op::*;
    match op {
        U64Add | U64Mul if z != 0 => {
            let room = b.ins().bnot(value);
            clip(b, limit, room, z);
        }
        // Nonnegative difference stride and checked first subtraction.
        U64Sub => {}
        U64Div | U64Rem if x > 0 && ((op == U64Div && z == 0) || (op == U64Rem && z != 0)) => {
            let remainder = if op == U64Rem {
                value
            } else {
                b.ins().urem(left, right)
            };
            let room = b.ins().isub(right, remainder);
            let room = b.ins().iadd_imm(room, -1);
            clip(b, limit, room, x);
        }
        U64Lt | U64Ge | U64Le | U64Gt | U64Eq | U64Ne if x != y => {
            let (a, d) = if x > y { (left, right) } else { (right, left) };
            let distance = b.ins().isub(d, a);
            let inclusive = matches!(op, U64Le | U64Gt) == (x > y) && !matches!(op, U64Eq | U64Ne);
            let room = if inclusive {
                distance
            } else {
                let before = b.ins().iadd_imm(distance, -1);
                if matches!(op, U64Eq | U64Ne) {
                    let zero = b.ins().iconst(types::I64, 0);
                    let equal = b.ins().icmp(IntCC::Equal, a, d);
                    b.ins().select(equal, zero, before)
                } else {
                    before
                }
            };
            // Already past the threshold, the predicate cannot flip again.
            let past = b.ins().icmp(IntCC::UnsignedGreaterThan, a, d);
            let unlimited = b.ins().iconst(types::I64, -1);
            let room = b.ins().select(past, unlimited, room);
            clip(b, limit, room, x.abs_diff(y));
        }
        _ => {}
    }
}
