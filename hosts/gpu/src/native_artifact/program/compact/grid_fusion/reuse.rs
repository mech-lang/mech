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

// If |x| <= 2^a and |y| <= 2^b then |x +/- y| <= 2^(max(a,b)+1)
// and |xy| <= 2^(a+b). Rounding to nearest cannot exceed a representable
// upper bound. Check every node, even if cancellation would hide its size.
pub(super) fn limit(nodes: &[Node]) -> Option<i64> {
    let fits = |input: i64| {
        let mut powers = Vec::<i64>::with_capacity(nodes.len());
        for &node in nodes {
            let e = match node {
                Node::Grid(_) | Node::Constant(_) | Node::Weight(..) => input,
                Node::Shift(x, ..) | Node::Check(x) => powers[x],
                Node::Binary(Op::F64Add | Op::F64Sub, x, y) => powers[x].max(powers[y]) + 1,
                Node::Binary(Op::F64Mul, x, y) => powers[x] + powers[y],
                _ => return false,
            };
            if e > 1023 {
                return false;
            }
            powers.push(e);
        }
        true
    };
    if !fits(0) {
        return None;
    }
    let (mut lo, mut hi) = (0, 1024);
    while hi - lo > 1 {
        let mid = (hi + lo) / 2;
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(lo)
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
        nodes: &[Node],
        loaded: &BTreeMap<usize, Value>,
        views: &BTreeMap<u32, View>,
        count: Value,
        decline: Block,
    ) -> Result<[Value; 6], NativeCompileError> {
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
        check_bounds(b, nodes, loaded, count, self.exponent, decline);
        Ok([t.data, t.len, t.capacity, t.rows, t.columns, t.owner])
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
    decline: Block,
) {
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
    for (&i, &value) in loaded {
        if matches!(nodes[i], Node::Grid(_)) {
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
        } else {
            let pair = b.ins().bitcast(types::I64X2, MemFlags::new(), value);
            let any = test(b, pair);
            reject(b, any);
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
