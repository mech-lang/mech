//! Evaluate the original graph at both parities of each coordinate.
//! Each SIMD lane belongs to a different input cell. Zip adjacent output
//! phases only after their arithmetic has executed in source order.
use super::*;

struct Projection<'a> {
    row: Row<'a>,
    phase: Offset,
    zero: Value,
    // None represents exact zero, positive unless all uses were
    // proved insensitive to its sign.
    ignore_fill_sign: bool,
    values: BTreeMap<Key, Option<Value>>,
}
impl Projection<'_> {
    fn eval(&mut self, b: &mut FunctionBuilder<'_>, i: usize, mut d: Offset) -> Option<Value> {
        let key = (i, d);
        if let Some(&value) = self.values.get(&key) {
            return value;
        }
        let value = match self.row.nodes[i] {
            Node::Grid(_) => {
                if d.map(|v| v.rem_euclid(2)) == self.phase {
                    // floor(-1/2) = -1 also at the periodic seam.
                    Some(self.row.eval(b, i, d.map(|v| v.div_euclid(2))))
                } else {
                    None
                }
            }
            Node::Constant(_) | Node::Weight(..) => Some(self.row.loaded[&i]),
            Node::Shift(src, axis, delta) => {
                d[axis] += delta;
                self.eval(b, src, d)
            }
            Node::Check(src) => self.eval(b, src, d),
            Node::Binary(op, l, r) => {
                let a = self.eval(b, l, d);
                let c = self.eval(b, r, d);
                let nonnegative =
                    |id: usize| matches!(self.row.nodes[id], Node::Constant(_) | Node::Weight(..));
                // Only +, - and * are admitted. Their value on two
                // positive zeros is +0 with round-to-nearest.
                if (a.is_none() && c.is_none())
                    || (op == Op::F64Mul
                        && ((a.is_none() && nonnegative(r)) || (c.is_none() && nonnegative(l))))
                {
                    None
                } else if self.ignore_fill_sign && op == Op::F64Add && (a.is_none() || c.is_none())
                {
                    a.or(c)
                } else if self.ignore_fill_sign && op == Op::F64Mul && (a.is_none() || c.is_none())
                {
                    // Preflight bounded the other operand even if its
                    // use disappears. A nonfinite product cannot hide.
                    None
                } else {
                    // Preserve the sign of any observable zero.
                    let v = f64_arithmetic(b, op, a.unwrap_or(self.zero), c.unwrap_or(self.zero));
                    b.func.preserve_value_placement(v);
                    Some(v)
                }
            }
        };
        self.values.insert(key, value);
        value
    }
}

impl Fusion {
    pub(in super::super) fn emit_expanded(
        &self,
        b: &mut FunctionBuilder<'_>,
        loaded: &BTreeMap<usize, Value>,
        n: Value,
        plane: Value,
        phase: Offset,
        output: Value,
    ) {
        let h = b.ins().ushr_imm(n, 1);
        let small_plane = b.ins().ushr_imm(plane, 2);
        let (planes, z) = start(b);
        let (rows, y) = start(b);
        self.expand_pair(
            b,
            loaded,
            n,
            phase,
            output,
            h,
            small_plane,
            y,
            z,
            plane,
            y,
            z,
        );
        end(b, rows, y, 1, h);
        end(b, planes, z, 1, h);
    }

    pub(super) fn expand_pair(
        &self,
        b: &mut FunctionBuilder<'_>,
        loaded: &BTreeMap<usize, Value>,
        n: Value,
        phase: Offset,
        output: Value,
        h: Value,
        small_plane: Value,
        y: Value,
        z: Value,
        plane: Value,
        dst_y: Value,
        dst_z: Value,
    ) {
        let zero = b.ins().iconst(types::I64, 0);
        let zbits = b.ins().bitcast(types::F64, MemFlags::new(), zero);
        let zeros = b.ins().splat(types::F64X2, zbits);
        let offsets = row_offsets(b, h, small_plane, y, z, 1);
        // Coordinates relative to an even output are -1..2. An odd
        // residue can only reach the previous input, an even residue
        // only the next. Split exactly the pair that could wrap.
        let last = b.ins().iadd_imm(h, -2);
        let two = b.ins().iconst(types::I64, 2);
        let (first, end_x, seam) = if phase[0] != 0 {
            (two, h, zero)
        } else {
            (zero, last, last)
        };
        let empty = BTreeSet::new();
        for edge in [false, true] {
            let body = b.create_block();
            let done = b.create_block();
            let x = b.append_block_param(body, types::I64);
            if edge {
                b.ins().jump(body, &[seam.into()]);
            } else {
                let full = b.ins().icmp(IntCC::UnsignedLessThan, first, end_x);
                b.ins().brif(full, body, &[first.into()], done, &[]);
            }
            b.switch_to_block(body);
            let mut p = Projection {
                phase,
                ignore_fill_sign: self.ignore_fill_sign,
                zero: zeros,
                values: BTreeMap::new(),
                row: Row {
                    nodes: &self.graph.nodes,
                    checks: &empty,
                    values: BTreeMap::new(),
                    loaded,
                    rows: &offsets,
                    x,
                    x_bytes: BTreeMap::new(),
                    n: h,
                    repeated: None,
                    access: if edge { Access::Seam } else { Access::Interior },
                    peak: None,
                    ops: 0,
                },
            };
            let base_z = b.ins().imul(dst_z, plane);
            let base_y = b.ins().imul(dst_y, n);
            let base = b.ins().iadd(base_z, base_y);
            let base = b.ins().iadd(base, x);
            let base = b.ins().ishl_imm(base, 4);
            let base = b.ins().iadd(output, base);
            for dz in 0..=1 {
                for dy in 0..=1 {
                    let [lo, hi] =
                        [0, 1].map(|dx| p.eval(b, self.root, [dx, dy, dz]).unwrap_or(zeros));
                    let mut dst = base;
                    for (use_offset, delta) in [(dz, plane), (dy, n)] {
                        if use_offset != 0 {
                            let bytes = b.ins().ishl_imm(delta, 3);
                            dst = b.ins().iadd(dst, bytes);
                        }
                    }
                    for lane in 0..2 {
                        let v = gather(b, lo, hi, [lane, lane + 2]);
                        b.ins().store(MemFlags::new(), v, dst, i32::from(lane) * 16);
                    }
                }
            }
            if edge {
                b.ins().jump(done, &[]);
            } else {
                let next = b.ins().iadd_imm(x, 2);
                let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end_x);
                b.ins().brif(more, body, &[next.into()], done, &[]);
            }
            b.switch_to_block(done);
        }
    }
}

impl Fusion {
    pub(super) fn emit_selected(
        &self,
        b: &mut FunctionBuilder<'_>,
        loaded: &BTreeMap<usize, Value>,
        n: Value,
        plane: Value,
        phase: Option<Offset>,
        positions: Option<indexed::positions::Positions>,
        output: Value,
        range: Option<team::Range>,
    ) {
        let emit_cell = |b: &mut FunctionBuilder<'_>, x, y, z, ordinal| {
            let offsets = row_offsets(b, n, plane, y, z, 1);
            let empty = BTreeSet::new();
            let mut cell = Row {
                nodes: &self.graph.nodes,
                checks: &empty,
                values: BTreeMap::new(),
                loaded,
                rows: &offsets,
                x,
                x_bytes: BTreeMap::new(),
                n,
                repeated: None,
                access: phase.map_or(Access::Single, |p| Access::EveryOther(p[0])),
                peak: None,
                ops: 0,
            };
            let v = cell.eval(b, self.root, [0; 3]);
            let bytes = b.ins().ishl_imm(ordinal, 3);
            let ptr = b.ins().iadd(output, bytes);
            b.ins().store(MemFlags::new(), v, ptr, 0);
        };
        if let Some(positions) = positions {
            let digit = b.ins().iadd_imm(n, -1);
            let width = b.ins().ctz(n);
            let cursor = positions.start(b);
            let x = b.ins().band(cursor.pos, digit);
            let yz = b.ins().ushr(cursor.pos, width);
            let y = b.ins().band(yz, digit);
            let z = b.ins().ushr(yz, width);
            emit_cell(b, x, y, z, cursor.ordinal);
            cursor.finish(b);
        } else {
            // The selected positions enumerate every other column,
            // row and plane in order. Keep all row bases outside x.
            let [_, py, pz] = phase.unwrap();
            let ((planes, z0), stop) = if let Some(r) = range {
                let lo = b.ins().ishl_imm(r.begin, 1);
                let hi = b.ins().ishl_imm(r.end, 1);
                (from(b, lo), hi)
            } else {
                (start(b), n)
            };
            let z = b.ins().iadd_imm(z0, i64::from(pz));
            let (rows, y0) = start(b);
            let y = b.ins().iadd_imm(y0, i64::from(py));
            let level = b.ins().imul(z0, plane);
            let row = b.ins().imul(y0, n);
            let i = b.ins().ushr_imm(level, 3);
            let j = b.ins().ushr_imm(row, 2);
            let base = b.ins().iadd(i, j);
            let (columns, x0) = start(b);
            let col = b.ins().ushr_imm(x0, 1);
            let ordinal = b.ins().iadd(base, col);
            emit_cell(b, x0, y, z, ordinal);
            end(b, columns, x0, 4, n);
            end(b, rows, y0, 2, n);
            end(b, planes, z0, 2, stop);
        }
    }
}
