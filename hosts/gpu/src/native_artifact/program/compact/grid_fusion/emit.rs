//! Unroll two adjacent planes with a shared table of SSA values. A shifted
//! producer is identified by its original definition and all three offsets.
//! The folded coordinate is periodic on each axis, including at both seams.
use super::*;
use crate::native_artifact::abi::STATUS_ARITHMETIC;
use crate::native_artifact::compiler::f64_arithmetic;

type Offset = [i8; 3];
type Key = (usize, Offset);

fn visit(g: &Graph, key: Key, set: &mut BTreeSet<Key>) -> bool {
    if !set.insert(key) {
        return true;
    }
    if set.len() > 256 {
        return false;
    }
    let (i, mut d) = key;
    match g.nodes[i] {
        Node::Shift(src, k, delta) => {
            d[k] += delta;
            (-1..=1).contains(&d[k]) && visit(g, (src, d), set)
        }
        Node::Binary(_, a, b) => visit(g, (a, d), set) && visit(g, (b, d), set),
        Node::Check(src) => visit(g, (src, d), set),
        _ => true,
    }
}
pub(super) fn bounded(g: &Graph, root: usize) -> bool {
    let mut set = BTreeSet::new();
    // Every intermediate (including every finite guard) must still be
    // evaluated on the whole grid. Shifting is a bijection on this domain.
    visit(g, (root, [0; 3]), &mut set)
        && set.iter().map(|&(i, _)| i).collect::<BTreeSet<_>>().len() == g.nodes.len()
}

fn wrap(b: &mut FunctionBuilder<'_>, x: Value, delta: i8, n: Value) -> Value {
    if delta == 0 {
        return x;
    }
    let y = b.ins().iadd_imm(x, i64::from(delta));
    let over = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, y, n);
    let corrected = if delta < 0 {
        b.ins().iadd(y, n)
    } else {
        b.ins().isub(y, n)
    };
    b.ins().select(over, corrected, y)
}

struct Row<'a> {
    nodes: &'a [Node],
    values: BTreeMap<Key, Value>,
    loaded: &'a BTreeMap<usize, Value>,
    rows: &'a BTreeMap<[i8; 2], Value>,
    x: Value,
    n: Value,
    bad: Option<Value>,
    ops: usize,
}
impl Row<'_> {
    fn eval(&mut self, b: &mut FunctionBuilder<'_>, i: usize, mut d: Offset) -> Value {
        let key = (i, d);
        if let Some(v) = self.values.get(&key) {
            return *v;
        }
        let value = match self.nodes[i] {
            Node::Constant(_) | Node::Weight(..) => self.loaded[&i],
            Node::Grid(_) => {
                let row = self.rows[&[d[1], d[2]]];
                let base = b.ins().iadd(self.loaded[&i], row);
                if d[0] == 0 {
                    let bytes = b.ins().ishl_imm(self.x, 3);
                    let ptr = b.ins().iadd(base, bytes);
                    b.ins().load(types::F64X2, MemFlags::new(), ptr, 0)
                } else {
                    // The first and last pairs can straddle a row boundary.
                    let [l, r] = [d[0], d[0] + 1].map(|dx| {
                        let index = wrap(b, self.x, dx, self.n);
                        let bytes = b.ins().ishl_imm(index, 3);
                        let ptr = b.ins().iadd(base, bytes);
                        b.ins().load(types::F64, MemFlags::new(), ptr, 0)
                    });
                    let left = b.ins().splat(types::F64X2, l);
                    b.ins().insertlane(left, r, 1)
                }
            }
            Node::Shift(src, axis, delta) => {
                d[axis] += delta;
                self.eval(b, src, d)
            }
            Node::Binary(op, l, r) => {
                let left = self.eval(b, l, d);
                let right = self.eval(b, r, d);
                self.ops += 1;
                f64_arithmetic(b, op, left, right)
            }
            Node::Check(x) => {
                let value = self.eval(b, x, d);
                let bits = b.ins().bitcast(types::I64X2, MemFlags::new(), value);
                let mask = b.ins().iconst(types::I64, 0x7ff0000000000000);
                let mask = b.ins().splat(types::I64X2, mask);
                let exponent = b.ins().band(bits, mask);
                let fail = b.ins().icmp(IntCC::Equal, exponent, mask);
                self.bad = Some(match self.bad {
                    Some(v) => b.ins().bor(v, fail),
                    None => fail,
                });
                value
            }
        };
        self.values.insert(key, value);
        value
    }
}

fn start(b: &mut FunctionBuilder<'_>) -> (Block, Value) {
    let body = b.create_block();
    let zero = b.ins().iconst(types::I64, 0);
    b.append_block_param(body, types::I64);
    b.ins().jump(body, &[zero.into()]);
    b.switch_to_block(body);
    (body, b.block_params(body)[0])
}
fn end(b: &mut FunctionBuilder<'_>, body: Block, i: Value, step: i64, n: Value) {
    let done = b.create_block();
    let next = b.ins().iadd_imm(i, step);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, n);
    b.ins().brif(more, body, &[next.into()], done, &[]);
    b.switch_to_block(done);
}

impl Fusion {
    pub(in crate::native_artifact::program::compact) fn emit<M: cranelift_module::Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        layout: &Layout,
        words: &Words,
        arrays: &Arrays,
        first: Value,
        count: Value,
        result: &[Value],
        error: Block,
    ) -> Result<serde_json::Value, NativeCompileError> {
        let decline = b.create_block();
        b.append_block_param(decline, types::I64);
        b.set_cold_block(decline);
        let n = words.read(b, layout.slot(self.side));
        let one = b.ins().iconst(types::I64, 1);
        let odd = b.ins().band_imm(n, 1);
        for (cc, v, k) in [
            (IntCC::Equal, first, 0),
            (IntCC::Equal, odd, 0),
            (IntCC::UnsignedGreaterThanOrEqual, n, 4),
            (IntCC::UnsignedLessThanOrEqual, n, 1 << 18),
        ] {
            let valid = b.ins().icmp_imm(cc, v, k);
            guard(b, valid, decline, INVALID);
        }
        let plane = b.ins().imul(n, n);
        let cube = b.ins().imul(plane, n);
        let exact = b.ins().icmp(IntCC::Equal, cube, count);
        guard(b, exact, decline, INVALID);
        for op in &self.graph.shapes {
            op.check_shape(b, [one, count], decline);
        }
        let mut loaded = BTreeMap::new();
        for (i, node) in self.graph.nodes.iter().enumerate() {
            let lanes = |b: &mut FunctionBuilder<'_>, id| {
                let base = layout.slot(id);
                let lanes = std::array::from_fn(|j| words.read(b, base + j));
                View::from_lanes(b, lanes, decline)
            };
            let value = match *node {
                Node::Grid(id) => {
                    let v = lanes(b, id);
                    let row = b.ins().icmp(IntCC::Equal, v.rows, one);
                    let full = b.ins().icmp(IntCC::Equal, v.columns, count);
                    let ok = b.ins().band(row, full);
                    guard(b, ok, decline, INVALID);
                    v.data
                }
                Node::Weight(id, k) => {
                    let v = lanes(b, id);
                    let fits = b
                        .ins()
                        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, v.len, k as i64);
                    let row = b.ins().icmp(IntCC::Equal, v.rows, one);
                    let ok = b.ins().band(row, fits);
                    guard(b, ok, decline, INVALID);
                    let x = b
                        .ins()
                        .load(types::F64, MemFlags::new(), v.data, ((k - 1) * 8) as i32);
                    b.ins().splat(types::F64X2, x)
                }
                Node::Constant(id) => {
                    let v = words.read(b, layout.slot(id));
                    let x = b.ins().bitcast(types::F64, MemFlags::new(), v);
                    b.ins().splat(types::F64X2, x)
                }
                _ => continue,
            };
            loaded.insert(i, value);
        }
        let saved = if self.metal {
            self.offload(module, b, &loaded, n, result[0], decline, error)?;
            0
        } else {
            let (planes, z) = start(b);
            let (rows, y) = start(b);
            let mut offsets = BTreeMap::new();
            for dz in -1..=2 {
                let v = wrap(b, z, dz, n);
                let high = b.ins().imul(v, plane);
                for dy in -1..=1 {
                    let v = wrap(b, y, dy, n);
                    let low = b.ins().imul(v, n);
                    let index = b.ins().iadd(low, high);
                    offsets.insert([dy, dz], b.ins().ishl_imm(index, 3));
                }
            }
            let (pairs, x) = start(b);
            let mut row = Row {
                nodes: &self.graph.nodes,
                values: BTreeMap::new(),
                loaded: &loaded,
                rows: &offsets,
                x,
                n,
                bad: None,
                ops: 0,
            };
            let a = row.eval(b, self.root, [0, 0, 0]);
            let per_plane = row.ops;
            let c = row.eval(b, self.root, [0, 0, 1]);
            if let Some(fail) = row.bad {
                let fail = b.ins().vany_true(fail);
                let ok = b.ins().icmp_imm(IntCC::Equal, fail, 0);
                // Replay from the first map to recover source failure order.
                // Only private, unobserved buffer slots have been touched.
                guard(b, ok, decline, STATUS_ARITHMETIC);
            }
            let bytes = b.ins().ishl_imm(x, 3);
            let dest = b.ins().iadd(result[0], bytes);
            for (i, v) in [(0, a), (1, c)] {
                let ptr = b.ins().iadd(dest, offsets[&[0, i]]);
                b.ins().store(MemFlags::new(), v, ptr, 0);
            }
            end(b, pairs, x, 2, n);
            end(b, rows, y, 1, n);
            end(b, planes, z, 2, n);
            2 * per_plane - row.ops
        };
        let output = [result[0], count, result[2], one, count, result[5]];
        arrays.retain(b, output[ARRAY_OWNER]);
        arrays::write(words, b, self.output, &output);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(self.after, &[]);
        b.switch_to_block(decline);
        Ok(
            serde_json::json!({"metal":self.metal,"maps":self.graph.maps,"nodes":self.graph.nodes.len(),
            "checked_nodes":self.graph.nodes.iter().filter(|node|matches!(node,Node::Check(_))).count(),
            "saved_vector_ops":saved}),
        )
    }
}
