//! Reuse an exclusively owned last-use input only after proving that the
//! complete traversal cannot fail. The ordinary path keeps source replay.
use super::emit::{end, start};
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Reuse {
    pub id: u32,
    pub window: bool,
    pub exponent: i64,
}

// Bound all nodes, even when cancellation would hide a large intermediate.
pub(super) fn limit(nodes: &[Node]) -> Option<i64> {
    use crate::native_artifact::program::prepare::numeric_maps::checks;
    checks::limit(|input| {
        let mut powers = Vec::<i64>::with_capacity(nodes.len());
        for &node in nodes {
            let e = match node {
                Node::Grid(_) | Node::Constant(_) | Node::Weight(..) => input,
                Node::Shift(x, ..) | Node::Check(x) => powers[x],
                Node::Binary(op, x, y) => checks::binary(op, powers[x], powers[y])?,
            };
            powers.push(e);
        }
        Some(())
    })
}

impl Reuse {
    pub fn derive(graph: &Graph, root: usize, dead: impl Fn(u32) -> bool) -> Option<Self> {
        let mut seen = BTreeSet::new();
        if !emit::visit(graph, (root, [0; 3]), &mut seen) {
            return None;
        }
        let (window, id) = graph
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(i, node)| {
                let &Node::Grid(id) = node else {
                    return None;
                };
                if !dead(id) {
                    return None;
                }
                let shifted = seen.iter().any(|&(src, d)| src == i && d != [0; 3]);
                Some((shifted, id))
            })
            .min_by_key(|&(shifted, _)| shifted)?;
        Some(Self {
            id,
            window,
            exponent: limit(&graph.nodes)?,
        })
    }

    pub fn admit<M: cranelift_module::Module>(
        self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
        words: &Words,
        layout: &Layout,
        nodes: &[Node],
        loaded: &BTreeMap<usize, Value>,
        views: &BTreeMap<u32, View>,
        count: Value,
        decline: Block,
    ) -> Result<([Value; 6], Value), NativeCompileError> {
        let t = &views[&self.id];
        let unique = arrays::declare_import(module, "mech_compact_exclusive_f64", 4, 1)?;
        let unique = module.declare_func_in_func(unique, b.func);
        let call = b.ins().call(unique, &[arrays.heap, t.owner, t.data, count]);
        let private = b.inst_results(call)[0];
        guard(b, private, decline, INVALID);
        for (&id, v) in views {
            if id != self.id {
                let disjoint = t.disjoint(b, v);
                guard(b, disjoint, decline, INVALID);
            }
        }
        let bound = check_bounds(
            b,
            nodes,
            loaded,
            count,
            self.exponent,
            Some((words, layout)),
            decline,
        );
        Ok((
            [t.data, t.len, t.capacity, t.rows, t.columns, t.owner],
            bound,
        ))
    }
}

// Certify the entire graph, including intermediates at cells a
// subsequent filter will discard. No computation may hide an error.
pub(super) fn check_bounds(
    b: &mut FunctionBuilder<'_>,
    nodes: &[Node],
    loaded: &BTreeMap<usize, Value>,
    count: Value,
    exponent: i64,
    source: Option<(&Words, &Layout)>,
    decline: Block,
) -> Value {
    // Unsigned absolute-value bits are monotone up to infinity, with
    // all NaNs above it. Both sign bits are stripped before comparison.
    let mask = b.ins().iconst(types::I64, i64::MAX);
    let mask = b.ins().splat(types::I64X2, mask);
    let cap = b.ins().iconst(types::I64, (1023 + exponent) << 52);
    let cap = b.ins().splat(types::I64X2, cap);
    let test = |b: &mut FunctionBuilder<'_>, bits| {
        let abs = b.ins().band(bits, mask);
        b.ins().icmp(IntCC::SignedGreaterThan, abs, cap)
    };
    let reject = |b: &mut FunctionBuilder<'_>, too_big| {
        let fail = b.ins().vany_true(too_big);
        let ok = b.ins().icmp_imm(IntCC::Equal, fail, 0);
        guard(b, ok, decline, INVALID);
    };
    // E >= 1 certifies |value| <= 2^E. The zero sentinel cannot pass
    // the unsigned (E - 1) < limit guard. A coarse bound which exceeds
    // the new limit always falls back to the ordinary whole-array test.
    let one = b.ins().iconst(types::I64, 1);
    let mut largest = one;
    let power = |b: &mut FunctionBuilder<'_>, bits| {
        let field = b.ins().ushr_imm(bits, 52);
        let e = b.ins().iadd_imm(field, -1022);
        b.ins().smax(e, one)
    };
    for (&i, &value) in loaded {
        let bound = if let Node::Grid(id) = nodes[i] {
            let fact = source.and_then(|(words, layout)| words.view_bound(layout.slot(id)));
            let join = fact.map(|var| {
                let proved = b.create_block();
                let scan = b.create_block();
                b.append_block_param(proved, types::I64);
                let e = b.use_var(var);
                let prior = b.ins().iadd_imm(e, -1);
                let fits = b.ins().icmp_imm(IntCC::UnsignedLessThan, prior, exponent);
                b.ins().brif(fits, proved, &[e.into()], scan, &[]);
                b.switch_to_block(scan);
                (proved, var)
            });
            // An even cube admits full groups of eight words. Accumulate
            // the largest exponent independently in each half of each
            // vector. No lane has exponent bits in both halves. Check
            // once per input array, before any write to a reused input.
            let e = b.ins().iconst(types::I64, 0x7ff0000000000000);
            let exponents = b.ins().splat(types::I64X2, e);
            let zero = b.ins().iconst(types::I64, 0);
            let none = b.ins().splat(types::I64X2, zero);
            let lanes = MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little);
            let none = b.ins().bitcast(types::I32X4, lanes, none);
            let body = b.create_block();
            let done = b.create_block();
            let k = b.append_block_param(body, types::I64);
            let prior = b.append_block_param(body, types::I32X4);
            b.ins().jump(body, &[zero.into(), none.into()]);
            b.switch_to_block(body);
            let bytes = b.ins().ishl_imm(k, 3);
            let ptr = b.ins().iadd(value, bytes);
            let fields = [0, 16, 32, 48].map(|offset| {
                let pair = b.ins().load(types::I64X2, MemFlags::new(), ptr, offset);
                let e = b.ins().band(pair, exponents);
                b.ins().bitcast(types::I32X4, lanes, e)
            });
            let a = b.ins().umax(fields[0], fields[1]);
            let c = b.ins().umax(fields[2], fields[3]);
            let largest = b.ins().umax(a, c);
            let high = b.ins().umax(largest, prior);
            let next = b.ins().iadd_imm(k, 8);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, count);
            b.ins()
                .brif(more, body, &[next.into(), high.into()], done, &[]);
            b.switch_to_block(done);
            let high = b.ins().bitcast(types::I64X2, lanes, high);
            // Ignore the mantissa, so conservatively decline equality.
            let any = b.ins().icmp(IntCC::SignedGreaterThanOrEqual, high, cap);
            reject(b, any);
            let lo = b.ins().extractlane(high, 0);
            let hi = b.ins().extractlane(high, 1);
            let peak = b.ins().umax(lo, hi);
            let e = power(b, peak);
            if let Some((join, var)) = join {
                b.ins().jump(join, &[e.into()]);
                b.switch_to_block(join);
                let e = b.block_params(join)[0];
                b.def_var(var, e);
                e
            } else {
                e
            }
        } else {
            let pair = b.ins().bitcast(types::I64X2, MemFlags::new(), value);
            let any = test(b, pair);
            reject(b, any);
            // Both lanes of each scalar were splatted from the same word.
            let abs = b.ins().band(pair, mask);
            let bits = b.ins().extractlane(abs, 0);
            power(b, bits)
        };
        largest = b.ins().umax(largest, bound);
    }
    largest
}

// For input magnitudes <= 2^E, describe a conservative upper exponent
// a*E + b. Addition needs one bit over the larger bound. Multiplication
// adds exponents. Unsupported operations keep the result unknown.
pub(super) fn growth(nodes: &[Node], root: usize) -> Option<(i64, i64)> {
    let mut bounds = Vec::<(i64, i64)>::new();
    for &node in nodes.get(..=root)? {
        let term = match node {
            Node::Grid(_) | Node::Constant(_) | Node::Weight(..) => (1, 0),
            Node::Shift(x, ..) | Node::Check(x) => bounds[x],
            Node::Binary(op, x, y) => {
                let (a, b) = bounds[x];
                let (c, d) = bounds[y];
                match op {
                    Op::F64Add | Op::F64Sub => (a.max(c), b.max(d) + 1),
                    Op::F64Mul => (a + c, b + d),
                    _ => return None,
                }
            }
        };
        // Every input bound is at least one. Beyond this point no
        // downstream limit can accept the estimate. Bound host arithmetic too.
        if term.0 + term.1 > 1023 {
            return None;
        }
        bounds.push(term);
    }
    bounds.get(root).copied()
}

impl Fusion {
    // Call only after the successful preflight and the last view assignment.
    // An overestimate above 1023 cannot authorize any subsequent operation.
    pub(super) fn certify(&self, b: &mut FunctionBuilder<'_>, words: &Words, input: Value) {
        if let Some(var) = words.view_bound(self.output)
            && let Some((a, c)) = growth(&self.graph.nodes, self.root)
        {
            let next = b.ins().imul_imm(input, a);
            let e = b.ins().iadd_imm(next, c);
            b.def_var(var, e);
        }
    }
}

// Every input plane is read only at offsets -1, 0 or 1. After computing
// z and z+1, all reads of z-1 and z have finished, except plane zero,
// which must survive the periodic seam. Keep output zero in slot 0, the
// current nonzero even output in 2 and alternate odd outputs in 1 and 3.
pub(super) struct Window {
    scratch: Vec<Value>,
    data: Value,
    stride: Value,
}
impl Window {
    pub fn new(
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
        layout: &Layout,
        id: u32,
        data: Value,
        plane: Value,
        decline: Block,
    ) -> Result<Self, NativeCompileError> {
        let cells = b.ins().ishl_imm(plane, 2);
        let scratch = arrays.allocate(b, cells, layout.ty(id).element()?, false, decline)?;
        let stride = b.ins().ishl_imm(plane, 3);
        Ok(Self {
            scratch,
            data,
            stride,
        })
    }
    fn slot(&self, b: &mut FunctionBuilder<'_>, z: Value) -> Value {
        let odd = b.ins().band_imm(z, 1);
        let remainder = b.ins().band_imm(z, 3);
        let two = b.ins().iconst(types::I64, 2);
        let even = b.ins().select(z, two, z);
        let index = b.ins().select(odd, remainder, even);
        let offset = b.ins().imul(index, self.stride);
        b.ins().iadd(self.scratch[0], offset)
    }
    pub fn destinations(&self, b: &mut FunctionBuilder<'_>, z: Value) -> [Value; 2] {
        let next = b.ins().iadd_imm(z, 1);
        [self.slot(b, z), self.slot(b, next)]
    }
    fn publish(&self, b: &mut FunctionBuilder<'_>, z: Value) {
        let source = self.slot(b, z);
        let offset = b.ins().imul(z, self.stride);
        let dest = b.ins().iadd(self.data, offset);
        let (body, i) = start(b);
        let ptr = b.ins().iadd(source, i);
        let value = b.ins().load(types::I64X2, MemFlags::new(), ptr, 0);
        let ptr = b.ins().iadd(dest, i);
        b.ins().store(MemFlags::new(), value, ptr, 0);
        end(b, body, i, 16, self.stride);
    }
    pub fn advance(&self, b: &mut FunctionBuilder<'_>, z: Value) {
        let commit = b.create_block();
        let next = b.create_block();
        b.ins().brif(z, commit, &[], next, &[]);
        b.switch_to_block(commit);
        let prev = b.ins().iadd_imm(z, -1);
        self.publish(b, prev);
        self.publish(b, z);
        b.ins().jump(next, &[]);
        b.switch_to_block(next);
    }
    pub fn finish(self, b: &mut FunctionBuilder<'_>, arrays: &Arrays, n: Value, error: Block) {
        let last = b.ins().iadd_imm(n, -1);
        let zero = b.ins().iconst(types::I64, 0);
        self.publish(b, last);
        self.publish(b, zero);
        arrays.free_private(b, self.scratch[ARRAY_OWNER], error);
    }
}

#[cfg(test)]
mod tests {
    use super::{Node::*, Op::*, *};
    #[test]
    fn bounds_cover_intermediate_results() {
        assert_eq!(limit(&[Grid(1), Binary(F64Add, 0, 0)]), Some(1022));
        assert_eq!(
            limit(&[Grid(1), Binary(F64Mul, 0, 0), Binary(F64Sub, 1, 1)]),
            Some(511)
        );
        assert_eq!(limit(&[Grid(1), Binary(F64Div, 0, 0)]), None);
        let mut nodes = vec![Grid(1), Binary(F64Add, 0, 0)];
        for i in 1..=10 {
            nodes.push(Binary(F64Mul, i, i));
        }
        assert_eq!(limit(&nodes), None);
    }
    #[test]
    fn certified_powers_bound_each_intermediate_without_reassociation() {
        let nodes = [
            Grid(0),
            Constant(1),
            Binary(F64Mul, 0, 1),
            Shift(0, 0, -1),
            Binary(F64Add, 3, 0),
            Check(4),
            Binary(F64Sub, 5, 2),
            Binary(F64Mul, 6, 6),
        ];
        // (E+1) and (2E) meet at a subtraction. The larger slope
        // and intercept can come from different paths.
        assert_eq!(growth(&nodes, 6), Some((2, 2)));
        assert_eq!(growth(&nodes, 7), Some((4, 4)));
        for e in [1, 2, 64, 254] {
            let mut exact = Vec::new();
            for (root, node) in nodes.iter().enumerate() {
                let power = match *node {
                    Grid(_) | Constant(_) => e,
                    Shift(x, ..) | Check(x) => exact[x],
                    Binary(op, x, y) => {
                        crate::native_artifact::program::prepare::numeric_maps::checks::binary(
                            op, exact[x], exact[y],
                        )
                        .unwrap()
                    }
                    _ => unreachable!(),
                };
                let (a, b) = growth(&nodes, root).unwrap();
                assert!(power <= a * e + b);
                exact.push(power);
            }
        }
        assert_eq!(growth(&[Grid(0), Binary(F64Div, 0, 0)], 1), None);
        let mut squared = vec![Grid(0)];
        for i in 0..10 {
            squared.push(Binary(F64Mul, i, i));
        }
        assert_eq!(growth(&squared, 10), None);
    }

    #[test]
    fn prefer_a_dead_pointwise_input_and_reject_live_inputs() {
        let g = Graph {
            nodes: vec![Grid(1), Grid(2), Shift(0, 2, 1), Binary(F64Sub, 1, 2)],
            ..Graph::default()
        };
        assert!(Reuse::derive(&g, 3, |_| false).is_none());
        let choice = Reuse::derive(&g, 3, |_| true).unwrap();
        assert_eq!(choice.id, 2);
        assert!(!choice.window);
        assert!(Reuse::derive(&g, 3, |id| id == 1).unwrap().window);
    }
}
