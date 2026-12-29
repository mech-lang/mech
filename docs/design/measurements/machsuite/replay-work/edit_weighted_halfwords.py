from pathlib import Path
from subprocess import run
s=Path('masked-window-edges-proof.rs').read_text()
i=s.index('    fn collect_sum(')
s=s[:i]+'''    // Write a linear window as a sum or difference of weighted groups
    // of shifted inputs. A repeated use contributes once per occurrence.
    // Each (coefficient, count) contributes |coefficient| * count to
    // the bound per unit of input magnitude. Reject nonlinear products.
    pub(super) fn weights(&self) -> Option<BTreeMap<usize, u32>> {
        let mut taps = Vec::<u32>::new();
        for cell in &self.cells {
            taps.push(match *cell {
                Cell::Load(_, Index::Offset(_)) => 1,
                Cell::Add(a, b) | Cell::Sub(a, b) if taps[a] != 0 && taps[b] != 0 => {
                    taps[a].checked_add(taps[b])?
                }
                _ => 0,
            });
        }
        let mut uses = vec![0u32; self.cells.len()];
        uses[self.result] = 1;
        let mut weights = BTreeMap::<usize, u32>::new();
        for (i, cell) in self.cells.iter().enumerate().rev() {
            let count = uses[i];
            if count == 0 {
                continue;
            }
            match *cell {
                Cell::Add(a, b) | Cell::Sub(a, b) => {
                    for j in [a, b] {
                        uses[j] = uses[j].checked_add(count)?;
                    }
                }
                Cell::Mul(a, b) => {
                    let (coefficient, n) = if taps[a] != 0 { (b, taps[a]) } else { (a, taps[b]) };
                    if n == 0 || !matches!(self.cells[coefficient], Cell::Load(_, Index::Literal(_)) | Cell::Literal(_)) {
                        return None;
                    }
                    let entry = weights.entry(coefficient).or_default();
                    *entry = entry.checked_add(count.checked_mul(n)?)?;
                }
                Cell::Literal(0) => {}
                _ => return None,
            }
        }
        (!weights.is_empty()).then_some(weights)
    }

'''+s[i:]
Path('weighted-halfwords-proof.rs').write_text(s)
s=Path('masked-window-edges-kernel.rs').read_text()
s=s.replace('    lane: Lane,\n) -> Value {','    lane: Lane,\n    tighter: Option<Value>,\n) -> Value {',3)
s=s.replace('let bound = b.ins().iconst(ty.lane_type(), magnitude);','''let bound = match tighter {
        Some(value) => b.ins().ireduce(ty.lane_type(), value),
        None => b.ins().iconst(ty.lane_type(), magnitude),
    };''')
s=s.replace('destination, groups, magnitude, lane);','destination, groups, magnitude, lane, tighter);').replace('magnitude, Some(output), lane);','magnitude, Some(output), lane, tighter);').replace('span, magnitude, scratch, lane)','span, magnitude, scratch, lane, tighter)')
s=s.replace('''    let bound = b.ins().iconst(types::I64, magnitude);
    let limit = b.ins().iconst(types::I64, magnitude * 2);''','''    let bound = tighter.unwrap_or_else(|| b.ins().iconst(types::I64, magnitude));
    let limit = b.ins().iadd(bound, bound);''')
s=s.replace('limit, scratch, lane);','limit, scratch, lane, None);')
s=s.replace('    interleave_stores: bool,','    interleave_stores: bool,\n    halfword_output: bool,').replace('        interleave_stores: false,','        interleave_stores: false,\n        halfword_output: false,').replace('        interleave_stores: prefers_interleaved_stores(window),','        interleave_stores: prefers_interleaved_stores(window),\n        halfword_output: tighter.is_some(),')
i=s.index('    fn blended_group(')
s=s[:i]+'''    // All eight lanes now fit. Select copied boundary cells before
    // either widening so the edge needs only one mask and no extensions.
    fn halfword_group(
        &self,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        edge: Option<(u64, &Range<u64>, usize)>,
    ) {
        use cranelift_codegen::ir::ConstantData;
        let mut values = Vec::with_capacity(self.expression.cells.len());
        let mut origins = BTreeMap::new();
        for (i, cell) in self.expression.cells.iter().enumerate() {
            values.push(match *cell {
                Cell::Add(a, c) => b.ins().iadd(values[a], values[c]),
                Cell::Sub(a, c) => b.ins().isub(values[a], values[c]),
                Cell::Mul(a, c) => b.ins().imul(values[a], values[c]),
                Cell::Load(input, index @ Index::Offset(_)) => {
                    self.narrow(b, input.get(), index, at, false, &mut origins)
                }
                _ => self.invariants[i].expect("fixed window cell"),
            });
        }
        let mut value = values[self.expression.result];
        if let Some((start, valid, index)) = edge {
            let bytes = (start..start+8).flat_map(|i| if valid.contains(&i) { [0xff; 2] } else { [0; 2] }).collect::<Vec<u8>>();
            let mask = b.func.dfg.constants.insert(ConstantData::from(bytes));
            let keep = b.ins().vconst(types::I16X8, mask);
            value = b.ins().bitselect(keep, value, values[index]);
        }
        let destination = address(b, self.output, at);
        let halves = [b.ins().swiden_low(value), b.ins().swiden_high(value)];
        self.store_pair(b, destination, halves);
    }

'''+s[i:]
s=s.replace('''            self.blended_group(b, start, 0, &columns.valid, row.edge_cell);''','''            let boundary = |b: &mut FunctionBuilder<'_>, at, col| {
                if self.halfword_output {
                    self.halfword_group(b, at, Some((col, &columns.valid, row.edge_cell)));
                } else {
                    self.blended_group(b, at, col, &columns.valid, row.edge_cell);
                }
            };
            boundary(b, start, 0);''').replace('''                    self.group::<2>(b, at, None, false);
                });
                self.blended_group(b, last, columns.size - 8, &columns.valid, row.edge_cell);''','''                    if self.halfword_output {
                        self.halfword_group(b, at, None);
                    } else {
                        self.group::<2>(b, at, None, false);
                    }
                });
                boundary(b, last, columns.size - 8);''')
i=s.index('fn emit_window(')
s=s[:i]+'''// Each coefficient is checked by the original immutable input scan.
// Clamp it here only to keep the proof arithmetic safe even before that
// scan. With at most MAX_OPERATIONS cells, u32 counts and signed i16
// magnitudes, neither the products nor the bound can overflow i64.
fn weighted_limit(
    b: &mut FunctionBuilder<'_>,
    expression: &Expression,
    pointers: &BTreeMap<u32, Value>,
    magnitude: i64,
) -> Option<Value> {
    let weights = expression.weights()?;
    let cap = b.ins().iconst(types::I64, magnitude);
    let mut total = b.ins().iconst(types::I64, 0);
    for (index, count) in weights {
        let coefficient = match expression.cells[index] {
            Cell::Literal(n) => b.ins().iconst(types::I64, n.abs()),
            Cell::Load(input, Index::Literal(at)) => {
                let (pointer, bytes) = offset(b, pointers[&input.get()], (at * 8) as i64);
                let word = b.ins().load(types::I64, MemFlags::new().with_readonly(), pointer, bytes);
                let absolute = b.ins().iabs(word);
                b.ins().umin(absolute, cap)
            }
            _ => unreachable!("proved invariant weight"),
        };
        let contribution = b.ins().imul_imm(coefficient, i64::from(count));
        total = b.ins().iadd(total, contribution);
    }
    let one = b.ins().iconst(types::I64, 1);
    let scale = b.ins().umax(total, one);
    let largest = b.ins().iconst(types::I64, i64::from(i16::MAX));
    let limit = b.ins().udiv(largest, scale);
    // Keep the independent bound on the unweighted additions, even for
    // a zero coefficient. Any miss still enters the original i32 path.
    Some(b.ins().umin(limit, cap))
}

'''+s[i:]
s=s.replace('''    let mut packed = BTreeMap::new();
    for input in &window.inputs {''','''    let tighter = full_row.and_then(|_| weighted_limit(b, &window.interior, pointers, magnitude));
    let mut packed = BTreeMap::new();
    for input in &window.inputs {''')
s=s.replace('let bad = scan(b, pointers[&id], span, magnitude, destination, lane);','let bad = scan(b, pointers[&id], span, magnitude, destination, lane, destination.and(tighter));')
Path('weighted-halfwords-kernel.rs').write_text(s)
for f in ['proof','kernel']:
 run(['rustfmt','--edition','2024','weighted-halfwords-'+f+'.rs'],check=True)
