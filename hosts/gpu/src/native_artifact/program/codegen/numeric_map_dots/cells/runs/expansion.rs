//! Resolve both phases of a twofold expansion, including the previous
//! sample at a periodic boundary. Keep the FP action list of each phase.
use super::*;
use cranelift_codegen::ir::MemFlags;
use mech_core::ValueData;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Index {
    Constant(u64),
    Cursor,
    Step,
    Span,
    Twice,
    Coarse,
    Base,
    Lane,
    Current,
    Within,
    Wrapped,
    Previous,
    Phase,
    Address(bool),
}

impl Index {
    // Write i=(2q+p)s+x, 0<=x<s. The current input is j=qs+x.
    // The guarded span is a positive multiple of s and divides the
    // input. j+span and 2s both fit under the input byte bound.
    fn apply(self, op: Op, r: Index, step: Index, phase: u64, first: bool) -> Option<Self> {
        use Index::*;
        use Op::*;
        Some(match (op, self, r) {
            (U64Mul, Constant(2), s) if s == step => Twice,
            (U64Div, Cursor, Twice) => Coarse,
            (U64Mul, Coarse, s) if s == step => Base,
            (U64Rem, Cursor, s) if s == step => Lane,
            (U64Add, Base, Lane) => Current,
            (U64Rem, Current, Span) => Within,
            (U64Lt, Within, s) if s == step => Constant(u64::from(first)),
            (U64Add, Current, Span) => Wrapped,
            (U64Sub, Wrapped, s) if first && s == step => Previous,
            (U64Sub, Current, s) if !first && s == step => Previous,
            (U64Div, Cursor, s) if s == step => Phase,
            (U64Rem, Phase, Constant(2)) => Constant(phase),
            (U64Eq, Constant(a), Constant(b)) => Constant(u64::from(a == b)),
            (U64Add, Current, Constant(1)) => Address(false),
            (U64Add, Previous, Constant(1)) => Address(true),
            _ => return None,
        })
    }
}
pub(super) struct Expansion {
    step: u32,
    span: u32,
    unit: bool,
    taps: BTreeMap<u32, bool>,
    phases: [Vec<u32>; 2],
}
impl Expansion {
    pub(super) fn derive(runs: &RangeRuns<'_>) -> Option<Self> {
        let region = runs.region;
        if region.matrices.len() != 1 || region.reads.len() < 2 {
            return None;
        }
        let plan = runs.plan;
        let mut step = None;
        let mut span = None;
        for &s in &region.steps {
            if let Action::Scalar(Scalar::Primitive {
                op: Op::U64Rem,
                operands,
                ..
            }) = plan.blocks()[s as usize].action()
            {
                let y = operands[1].get();
                if operands[0].get() == region.element {
                    step = Some(y);
                } else if span.is_none() {
                    span = Some(y);
                }
            }
        }
        let (step, span) = (step?, span?);
        if step == span || !region.captures.contains(&step) || !region.captures.contains(&span) {
            return None;
        }
        use Index::*;
        let mut params = BTreeMap::from([(region.element, Cursor), (step, Step), (span, Span)]);
        for c in plan.constants() {
            let id = c.value().get();
            if !region.captures.contains(&id) {
                continue;
            }
            let v = match c.constant().data() {
                ValueData::U64(n) => *n,
                ValueData::Bool(b) => u64::from(*b),
                _ => continue,
            };
            if id == span || (id == step && v != 1) {
                return None;
            }
            params.insert(id, Constant(v));
        }
        let scale = params[&step];
        let unit = scale == Constant(1);
        let mut taps = BTreeMap::new();
        let mut phases = [vec![], vec![]];
        for (p, trace) in phases.iter_mut().enumerate() {
            for first in [false, true] {
                let mut at = 0;
                let mut v = params.clone();
                loop {
                    let node = &runs.nodes[at];
                    let block = &plan.blocks()[node.site as usize];
                    match block.action() {
                        Action::LibraryCall { operands, .. } => {
                            let Address(old) = *v.get(&operands[1].get())? else {
                                return None;
                            };
                            if taps.insert(node.site, old).is_some_and(|x| x != old) {
                                return None;
                            }
                        }
                        Action::Scalar(Scalar::Copy { source, output })
                            if runs.stride.contains_key(&output.get()) =>
                        {
                            v.insert(output.get(), *v.get(&source.get())?);
                        }
                        Action::Scalar(Scalar::Primitive {
                            op,
                            operands,
                            output,
                        }) if runs.stride.contains_key(&output.get()) => {
                            let a = *v.get(&operands[0].get())?;
                            let d = *v.get(&operands[1].get())?;
                            v.insert(output.get(), a.apply(*op, d, scale, p as u64, first)?);
                        }
                        Action::CollectionPush { .. } => {
                            if first && *trace != node.floats {
                                return None;
                            }
                            *trace = node.floats.clone();
                            break;
                        }
                        _ => {}
                    }
                    at = match block.terminator() {
                        Terminator::Scalar(Term::Jump(_)) => node.edges[0],
                        Terminator::Scalar(Term::Branch { condition, .. }) => {
                            let Constant(x) = *v.get(&condition.get())? else {
                                return None;
                            };
                            node.edges[usize::from(x == 0)]
                        }
                        Terminator::Scalar(Term::LiteralBranch { left, right, .. }) => {
                            let (Constant(a), Constant(d)) =
                                (*v.get(&left.get())?, *v.get(&right.get())?)
                            else {
                                return None;
                            };
                            node.edges[usize::from(a != d)]
                        }
                        _ => return None,
                    };
                }
            }
        }
        Some(Self {
            step,
            span,
            unit,
            taps,
            phases,
        })
    }

    pub(super) fn emit(
        &self,
        runs: &RangeRuns<'_>,
        b: &mut FunctionBuilder<'_>,
        first: Value,
        count: Value,
        output: Value,
        [input, len, ..]: [Value; 4],
        captures: &BTreeMap<u32, Value>,
        combine: Option<(Value, Op, bool)>,
        miss: Block,
        fallback: Block,
    ) {
        let step = captures[&self.step];
        let span = captures[&self.span];
        let double = b.ins().imul_imm(len, 2);
        let same = b.ins().icmp(IntCC::Equal, double, count);
        require(b, same, fallback);
        let valid = b.ins().icmp_imm(IntCC::Equal, first, 0);
        require(b, valid, fallback);
        for v in [len, step, span] {
            let valid = b.ins().icmp_imm(IntCC::NotEqual, v, 0);
            require(b, valid, fallback);
        }
        for (a, d) in [(len, span), (span, step)] {
            let rem = b.ins().urem(a, d);
            let valid = b.ins().icmp_imm(IntCC::Equal, rem, 0);
            require(b, valid, fallback);
        }
        let width = if self.unit { span } else { step };
        let odd = b.ins().band_imm(width, 1);
        let even = b.ins().icmp_imm(IntCC::Equal, odd, 0);
        require(b, even, fallback);
        let flags = MemFlags::new();
        let mut fixed = BTreeMap::new();
        for (&id, &word) in captures {
            if runs.plan.values()[id as usize].scalar_kind() == Some(Kind::F64) {
                let v = b.ins().bitcast(types::F64, flags, word);
                fixed.insert(id, b.ins().splat(types::F64X2, v));
            }
        }
        let masks = ResultMasks::new(b);
        let step = b.ins().ishl_imm(step, 3);
        let span = b.ins().ishl_imm(span, 3);
        let width = b.ins().ishl_imm(width, 3);
        let bytes = b.ins().ishl_imm(len, 3);
        let zero = b.ins().iconst(types::I64, 0);
        let rows = b.create_block();
        let j = b.append_block_param(rows, types::I64);
        let cols = b.create_block();
        let x = b.append_block_param(cols, types::I64);
        let advance = b.create_block();
        let done = b.create_block();
        b.ins().jump(rows, &[zero.into()]);
        b.switch_to_block(rows);
        let base = b.ins().iadd(input, j);
        let row = b.ins().ishl_imm(j, 1);
        let pair = |b: &mut FunctionBuilder<'_>, at: Value, current: Value, previous: Value| {
            let values = self.phases.each_ref().map(|trace| {
                runs.evaluate(
                    b,
                    fixed.clone(),
                    trace,
                    |_, _, _| {},
                    |_, site| if self.taps[&site] { previous } else { current },
                )
            });
            let values = if self.unit {
                crate::native_artifact::program::codegen::numeric_transpose::interleave(
                    b, values[0], values[1],
                )
            } else {
                values
            };
            let other = if self.unit {
                b.ins().iadd_imm(at, 16)
            } else {
                b.ins().iadd(at, step)
            };
            for (offset, v) in [at, other].into_iter().zip(values) {
                let v = packed::combine_cell(b, combine, offset, 1, true, v);
                masks.push(b, v, true);
                let addr = b.ins().iadd(output, offset);
                b.ins().store(flags, v, addr, 0);
            }
        };
        if self.unit {
            let last = b.ins().iadd(base, span);
            let last = b.ins().load(types::F64, flags, last, -8);
            let first = b.ins().load(types::F64X2, flags, base, 0);
            let v = b.ins().splat(types::F64X2, last);
            let low = b.ins().extractlane(first, 0);
            let prev = b.ins().insertlane(v, low, 1);
            pair(b, row, first, prev);
            let active = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, width, 16);
            let start = b.ins().iconst(types::I64, 16);
            b.ins().brif(active, cols, &[start.into()], advance, &[]);
            b.switch_to_block(cols);
            let addr = b.ins().iadd(base, x);
            let current = b.ins().load(types::F64X2, flags, addr, 0);
            let prev = b.ins().load(types::F64X2, flags, addr, -8);
            let delta = b.ins().ishl_imm(x, 1);
            let index = b.ins().iadd(row, delta);
            pair(b, index, current, prev);
        } else {
            let within = b.ins().urem(j, span);
            let front = b.ins().icmp_imm(IntCC::Equal, within, 0);
            let back = b.ins().iadd(base, span);
            let before = b.ins().select(front, back, base);
            let prev = b.ins().isub(before, step);
            b.ins().jump(cols, &[zero.into()]);
            b.switch_to_block(cols);
            let addr = b.ins().iadd(base, x);
            let current = b.ins().load(types::F64X2, flags, addr, 0);
            let other = b.ins().iadd(prev, x);
            let prev = b.ins().load(types::F64X2, flags, other, 0);
            let index = b.ins().iadd(row, x);
            pair(b, index, current, prev);
        }
        let next = b.ins().iadd_imm(x, 16);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, width);
        b.ins().brif(more, cols, &[next.into()], advance, &[]);
        b.switch_to_block(advance);
        let next = b.ins().iadd(j, width);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, bytes);
        b.ins().brif(more, rows, &[next.into()], done, &[]);
        b.switch_to_block(done);
        masks.validate(b, miss);
    }
}

impl RangeRuns<'_> {
    pub(in crate::native_artifact::program) fn expansion_axes(&self) -> Option<(bool, u32, u32)> {
        let shape = Expansion::derive(self)?;
        Some((shape.unit, shape.step, shape.span))
    }

    // Four input rows cover both dimensions of a two-by-two window.
    // Apply each row phase at z-1 and z first. Feed the rounded values
    // directly into the two plane phases without changing operand order.
    pub(in crate::native_artifact::program) fn expand_pair(
        b: &mut FunctionBuilder<'_>,
        runs: [Self; 2],
        row_cells: Value,
        plane_cells: Value,
        len: Value,
        source: Value,
        output: Value,
        peer: (Value, Op, bool),
        miss: Block,
    ) {
        let flags = MemFlags::new();
        let programs = runs.each_ref().map(|r| {
            let mut fixed = BTreeMap::new();
            for c in r.plan.constants() {
                if r.region.captures.contains(&c.value().get())
                    && let ValueData::F64(bits) = c.constant().data()
                {
                    let x = b
                        .ins()
                        .f64const(cranelift_codegen::ir::immediates::Ieee64::with_bits(
                            bits.bits(),
                        ));
                    fixed.insert(c.value().get(), b.ins().splat(types::F64X2, x));
                }
            }
            (
                Expansion::derive(r).expect("proved expansion phases"),
                fixed,
            )
        });
        let apply = |b: &mut FunctionBuilder<'_>, d: usize, prev: Value, current: Value| {
            let (ex, values) = &programs[d];
            ex.phases.each_ref().map(|phase| {
                runs[d].evaluate(
                    b,
                    values.clone(),
                    phase,
                    |_, _, _| {},
                    |_, site| if ex.taps[&site] { prev } else { current },
                )
            })
        };
        let zero = b.ins().iconst(types::I64, 0);
        let width = b.ins().ishl_imm(row_cells, 3);
        let plane = b.ins().ishl_imm(plane_cells, 3);
        let size = b.ins().ishl_imm(len, 3);
        let plane2 = b.ins().ishl_imm(plane, 1);
        let masks = ResultMasks::new(b);
        let planes = b.create_block();
        let z = b.append_block_param(planes, types::I64);
        let rows = b.create_block();
        let y = b.append_block_param(rows, types::I64);
        let cols = b.create_block();
        let x = b.append_block_param(cols, types::I64);
        let advance = b.create_block();
        let up = b.create_block();
        let done = b.create_block();
        b.ins().jump(planes, &[zero.into()]);
        b.switch_to_block(planes);
        let first = b.ins().icmp_imm(IntCC::Equal, z, 0);
        let before = b.ins().select(first, size, z);
        let zp = b.ins().isub(before, plane);
        let zd = b.ins().ishl_imm(z, 2);
        b.ins().jump(rows, &[zero.into()]);
        b.switch_to_block(rows);
        let first = b.ins().icmp_imm(IntCC::Equal, y, 0);
        let before = b.ins().select(first, plane, y);
        let yp = b.ins().isub(before, width);
        let yd = b.ins().ishl_imm(y, 1);
        let start = b.ins().iadd(zd, yd);
        let addresses = [zp, z].map(|p| {
            [yp, y].map(|u| {
                let at = b.ins().iadd(p, u);
                b.ins().iadd(source, at)
            })
        });
        let second = b.ins().iadd(start, plane2);
        let dest = [start, second].map(|base| [base, b.ins().iadd(base, width)]);
        let outputs = dest.map(|p| p.map(|off| b.ins().iadd(output, off)));
        let peers = dest.map(|p| p.map(|off| b.ins().iadd(peer.0, off)));
        b.ins().jump(cols, &[zero.into()]);
        b.switch_to_block(cols);
        // Keep the original operand order even at either periodic seam.
        let lines = addresses.map(|row| {
            let [low, high] = row.map(|addr| {
                let p = b.ins().iadd(addr, x);
                b.ins().load(types::F64X2, flags, p, 0)
            });
            let first = apply(b, 0, low, high);
            // The second phase need not propagate both inputs. Cover
            // every checked first-phase result before publishing either.
            if runs[0].checked {
                for value in first {
                    masks.push(b, value, true);
                }
            }
            first
        });
        for j in 0..2 {
            let vals = apply(b, 1, lines[0][j], lines[1][j]);
            for k in 0..2 {
                let v = packed::combine_cell(
                    b,
                    Some((peers[k][j], peer.1, peer.2)),
                    x,
                    1,
                    true,
                    vals[k],
                );
                masks.push(b, v, true);
                let address = b.ins().iadd(outputs[k][j], x);
                b.ins().store(flags, v, address, 0);
            }
        }
        let next = b.ins().iadd_imm(x, 16);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, width);
        b.ins().brif(more, cols, &[next.into()], advance, &[]);
        b.switch_to_block(advance);
        let next = b.ins().iadd(y, width);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, plane);
        b.ins().brif(more, rows, &[next.into()], up, &[]);
        b.switch_to_block(up);
        let next = b.ins().iadd(z, plane);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, size);
        b.ins().brif(more, planes, &[next.into()], done, &[]);
        b.switch_to_block(done);
        masks.validate(b, miss);
    }
}
