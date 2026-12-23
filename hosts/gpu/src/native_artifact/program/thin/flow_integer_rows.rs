//! Unroll small, pure integer row maps and reductions. The original
//! generator handles the remainder, including empty and short rows.
//! Only a direct, single-input, one-push loop qualifies. Branches must
//! rejoin at a copy of the same value and all operations must be total
//! except for checked integer overflow. No calls or indexing are hoisted.
use super::{
    Action, End, Flow, I64, Id, IntCC, Loop, MemFlags, NativeScalarOp as Op,
    NativeStructuralObservation as Observation, NativeStructuralStep as Step, P, Result, S, Scalar, Scope,
    Term, Value, types,
};
use crate::native_artifact::compiler::{primitive, signed_binary};
use cranelift_codegen::ir::InstBuilder;
use std::collections::BTreeMap;

const CHUNK: i64 = 4;

// The recipe is built once at compile time. Indices name previously
// emitted scalar lanes, never runtime interpreter registers.
#[derive(Clone, Copy)]
enum Lane {
    Element(usize),
    Invariant(Id, usize),
    Binary(Op, usize, usize),
    Choose(usize, usize, usize),
}

#[derive(Default)]
struct Map {
    lanes: Vec<Lane>,
    // Arithmetic in just one arm is checked only if that arm is taken.
    checks: Vec<Option<(usize, bool)>>,
    result: Vec<usize>,
    fuel: usize,
}

type Bindings = BTreeMap<u32, Vec<usize>>;

fn inline_width(kind: &S) -> Option<usize> {
    match kind {
        &I64 | S::Bool => Some(1),
        S::Tuple(items) if (1..=4).contains(&items.len()) && items.iter().all(|item| item == &I64) => {
            Some(items.len())
        }
        _ => None,
    }
}

impl Map {
    fn lane(&mut self, lane: Lane) -> usize {
        self.lanes.push(lane);
        self.lanes.len() - 1
    }

    fn read(
        &mut self,
        flow: &Flow<'_, '_, '_>,
        iteration: u32,
        env: &mut Bindings,
        id: Id,
    ) -> Option<Vec<usize>> {
        if let Some(value) = env.get(&id.get()) {
            return Some(value.clone());
        }
        if flow.plan.value_scopes()[id.get() as usize] == (Scope::Immutable { iteration: Some(iteration) }) {
            return None;
        }
        let width = inline_width(flow.schema(id).body())?;
        let value = (0..width).map(|i| self.lane(Lane::Invariant(id, i))).collect::<Vec<_>>();
        env.insert(id.get(), value.clone());
        Some(value)
    }

    // Stop each arm at its final copy. The outer walk must prove that
    // both arms name exactly the same destination and successor.
    fn walk(
        &mut self,
        flow: &Flow<'_, '_, '_>,
        iteration: u32,
        mut at: u32,
        env: &mut Bindings,
        guard: Option<(usize, bool)>,
    ) -> Option<(Id, Vec<usize>, u32)> {
        let plan = flow.plan;
        let Loop::Collection(cursor) = &plan.iterations()[iteration as usize] else { return None };
        loop {
            self.fuel = self.fuel.checked_sub(1)?;
            let block = &plan.blocks()[at as usize];
            if block.iteration() != Some(iteration) {
                return None;
            }
            let term = block.terminator();
            let mut read = |id| self.read(flow, iteration, env, id);
            match block.action() {
                Action::Scalar(Scalar::None) => {}
                Action::Structural { source, path, observation: Observation::CanonicalValue, output } => {
                    let [Step::TupleItem { ordinal }] = path.as_ref() else { return None };
                    let field = *read(*source)?.get(*ordinal as usize)?;
                    env.insert(output.get(), vec![field]);
                }
                Action::LibraryCall { template, operands, output }
                    if matches!(template.primitive(), P::CompositePack(_))
                        && matches!(template.output().body(), S::Tuple(_)) =>
                {
                    let width = inline_width(template.output().body())?;
                    let cells = operands
                        .iter()
                        .map(|&id| read(id))
                        .collect::<Option<Vec<_>>>()?
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>();
                    if cells.len() != width {
                        return None;
                    }
                    env.insert(output.get(), cells);
                }
                Action::Scalar(Scalar::Primitive { op, operands, output }) => {
                    let (a, b) = match (*op, operands.as_ref()) {
                        (Op::I64Neg, [x]) => (*x, *x),
                        (
                            Op::I64Add
                            | Op::I64Sub
                            | Op::I64Mul
                            | Op::I64Lt
                            | Op::I64Le
                            | Op::I64Ge
                            | Op::I64Gt
                            | Op::I64Eq
                            | Op::I64Ne
                            | Op::BoolEq
                            | Op::BoolNe,
                            [a, b],
                        ) => (*a, *b),
                        _ => return None,
                    };
                    let a = read(a)?[0];
                    let b = read(b)?[0];
                    let index = self.lane(Lane::Binary(*op, a, b));
                    if matches!(op, Op::I64Add | Op::I64Sub | Op::I64Mul | Op::I64Neg) {
                        self.checks.push(guard);
                    }
                    env.insert(output.get(), vec![index]);
                }
                Action::Scalar(Scalar::Copy { source, output }) => {
                    let value = read(*source)?;
                    if guard.is_some() {
                        let Term::Scalar(End::Jump(join)) = term else { return None };
                        return Some((*output, value, join));
                    }
                    env.insert(output.get(), value);
                }
                Action::CollectionPush { collection, value }
                    if guard.is_none()
                        && *collection == cursor.collection()
                        && term == Term::Scalar(End::Jump(cursor.latch())) =>
                {
                    return Some((*value, read(*value)?, at));
                }
                _ => return None,
            }
            if let Term::Scalar(End::Jump(next)) = term {
                at = next;
                continue;
            }
            if guard.is_some() {
                return None;
            }
            let (id, no, yes) = super::numeric_bounds::boolean_branch(flow.facts, at)?;
            let bit = self.read(flow, iteration, env, id)?[0];
            let (out, a, join) = self.walk(flow, iteration, yes, &mut env.clone(), Some((bit, true)))?;
            let (other, b, next) = self.walk(flow, iteration, no, &mut env.clone(), Some((bit, false)))?;
            if out != other || join != next || a.len() != b.len() {
                return None;
            }
            let result = a
                .into_iter()
                .zip(b)
                .map(|(a, b)| {
                    if a == b {
                        return a;
                    }
                    // An invariant Boolean can swap two invariant choices once
                    // before the loop, keeping only the row comparison inside it.
                    if let Lane::Binary(Op::BoolEq, test, polarity) = self.lanes[bit]
                        && [polarity, a, b].iter().all(|&n| matches!(self.lanes[n], Lane::Invariant(..)))
                    {
                        let yes = self.lane(Lane::Choose(polarity, a, b));
                        let no = self.lane(Lane::Choose(polarity, b, a));
                        self.lane(Lane::Choose(test, yes, no))
                    } else {
                        self.lane(Lane::Choose(bit, a, b))
                    }
                })
                .collect();
            env.insert(out.get(), result);
            at = join;
        }
    }

    fn derive(flow: &Flow<'_, '_, '_>, iteration: u32, width: usize) -> Option<Self> {
        let Loop::Collection(cursor) = &flow.plan.iterations()[iteration as usize] else { return None };
        let entry = &flow.plan.blocks()[cursor.body() as usize];
        if !matches!(entry.action(), Action::CollectionElement { iteration: id } if *id == iteration) {
            return None;
        }
        let Term::Scalar(End::Jump(first)) = entry.terminator() else { return None };
        let element = cursor.element()?;
        let kind = flow.schema(element).body();
        let lanes = inline_width(kind)?;
        let mut map = Self { fuel: 48, ..Self::default() };
        let mut env = Bindings::new();
        env.insert(element.get(), (0..lanes).map(|n| map.lane(Lane::Element(n))).collect());
        let (_, result, push) = map.walk(flow, iteration, first, &mut env, None)?;
        if push != flow.plan.collections()[cursor.collection() as usize].push()
            || result.len() != width
            || map.lanes.len() > 24
            || !map.lanes.iter().any(|n| matches!(n, Lane::Choose(..)))
        {
            return None;
        }
        map.result = result;
        Some(map)
    }
}

impl Flow<'_, '_, '_> {
    pub(super) fn integer_chunks(
        &mut self,
        iteration: u32,
        source: Id,
        pointer: Value,
        limit: Value,
    ) -> Result<Option<Value>> {
        let Loop::Collection(cursor) = &self.plan.iterations()[iteration as usize] else { return Ok(None) };
        let collection = &self.plan.collections()[cursor.collection() as usize];
        let output = collection.output();
        let sum = self.sum_overflow[output.get() as usize];
        let store = self.full_row_writes[cursor.collection() as usize];
        if (sum.is_some()
            && (store.is_some() || !super::wide::is_flat_word_matrix(self.schema(output).body(), &I64)))
            || (sum.is_none() && store.is_none())
            || !self.direct_row_source(iteration)
            || collection.generators() != [iteration]
        {
            return Ok(None);
        }
        let in_lanes = self.buffer_lanes(source)?;
        let out_lanes = self.buffer_lanes(output)?;
        if cursor.element().and_then(|id| inline_width(self.schema(id).body())) != Some(in_lanes as usize) {
            return Ok(None);
        }
        let Some(map) = Map::derive(self, iteration, out_lanes as usize) else { return Ok(None) };
        let target = store.map(|v| self.body.b.use_var(v));
        if cfg!(target_arch = "aarch64")
            && in_lanes == 2
            && ((target.is_some() && out_lanes == 2) || (sum.is_some() && out_lanes == 1))
            && !map.lanes.iter().any(|lane| matches!(lane, Lane::Binary(Op::I64Mul, ..)))
        {
            return self.vector_pairs(&map, pointer, target, limit, output).map(Some);
        }
        let initial = if sum.is_some() { Some(self.word(output)?) } else { None };
        let mut invariants: Vec<Option<Value>> = Vec::with_capacity(map.lanes.len());
        for &lane in &map.lanes {
            let value = match lane {
                Lane::Invariant(id, lane) => Some(self.get(id)[lane]),
                Lane::Choose(test, yes, no)
                    if let (Some(test), Some(yes), Some(no)) =
                        (invariants[test], invariants[yes], invariants[no]) =>
                {
                    Some(self.body.b.ins().select(test, yes, no))
                }
                _ => None,
            };
            invariants.push(value);
        }
        let b = &mut self.body.b;
        let end = b.ins().band_imm(limit, -CHUNK);
        let start = b.ins().iconst(types::I64, 0);
        let clear = b.ins().iconst(types::I8, 0);
        let body = b.create_block();
        let done = b.create_block();
        let bytes = b.ins().imul_imm(end, in_lanes * 8);
        let stop = b.ins().iadd(pointer, bytes);
        let input = b.append_block_param(body, types::I64);
        let output_ptr = target.map(|_| b.append_block_param(body, types::I64));
        let mut running = initial.map(|_| b.append_block_param(body, types::I64));
        let mut overflow = b.append_block_param(body, types::I8);
        let total = initial.map(|_| b.append_block_param(done, types::I64));
        let bad = b.append_block_param(done, types::I8);
        if let Some(word) = initial {
            b.ins().brif(
                end,
                body,
                &[pointer.into(), word.into(), clear.into()],
                done,
                &[word.into(), clear.into()],
            );
        } else {
            b.ins().brif(
                end,
                body,
                &[pointer.into(), target.unwrap().into(), clear.into()],
                done,
                &[clear.into()],
            );
        }
        b.switch_to_block(body);
        let mut arithmetic_error = clear;
        for cell in 0..CHUNK {
            let mut words: Vec<Value> = Vec::with_capacity(map.lanes.len());
            let mut checks = Vec::new();
            for (slot, lane) in map.lanes.iter().enumerate() {
                if let Some(value) = invariants[slot] {
                    words.push(value);
                    continue;
                }
                let value = match *lane {
                    Lane::Element(i) => b.ins().load(
                        types::I64,
                        MemFlags::new(),
                        input,
                        ((cell * in_lanes + i as i64) * 8) as i32,
                    ),
                    Lane::Invariant(..) => unreachable!(),
                    Lane::Choose(test, yes, no) => b.ins().select(words[test], words[yes], words[no]),
                    Lane::Binary(op, a, c) => {
                        let (x, y) = (words[a], words[c]);
                        if matches!(op, Op::I64Add | Op::I64Sub | Op::I64Mul | Op::I64Neg) {
                            let (value, flag) = if op == Op::I64Neg {
                                signed_binary(b, Op::I64Sub, start, x)
                            } else {
                                signed_binary(b, op, x, y)
                            };
                            checks.push(flag);
                            value
                        } else {
                            primitive(b, op, &[x, y], self.arithmetic_error)
                        }
                    }
                };
                words.push(value);
            }
            for (guard, mut flag) in map.checks.iter().zip(checks) {
                if let Some((test, truth)) = guard {
                    let (a, c) = if *truth { (flag, clear) } else { (clear, flag) };
                    flag = b.ins().select(words[*test], a, c);
                }
                arithmetic_error = b.ins().bor(arithmetic_error, flag);
            }
            if let Some(addr) = output_ptr {
                for (i, &lane) in map.result.iter().enumerate() {
                    let offset = ((cell * out_lanes + i as i64) * 8) as i32;
                    b.ins().store(MemFlags::new(), words[lane], addr, offset);
                }
            }
            if let Some(word) = running {
                let (next, flag) = signed_binary(b, Op::I64Add, word, words[map.result[0]]);
                overflow = b.ins().bor(overflow, flag);
                running = Some(next);
            }
        }
        if !map.checks.is_empty() {
            if sum.is_some() {
                // A failing element aborts the comprehension before its sum.
                let proceed = b.create_block();
                b.ins().brif(arithmetic_error, self.body.overflow, &[], proceed, &[]);
                b.switch_to_block(proceed);
            } else {
                overflow = b.ins().bor(overflow, arithmetic_error);
            }
        }
        let next = b.ins().iadd_imm(input, CHUNK * in_lanes * 8);
        let more = b.ins().icmp(IntCC::NotEqual, next, stop);
        if let Some(word) = running {
            b.ins().brif(
                more,
                body,
                &[next.into(), word.into(), overflow.into()],
                done,
                &[word.into(), overflow.into()],
            );
        } else {
            let dst = b.ins().iadd_imm(output_ptr.unwrap(), CHUNK * out_lanes * 8);
            b.ins().brif(more, body, &[next.into(), dst.into(), overflow.into()], done, &[overflow.into()]);
        }
        b.switch_to_block(done);
        if let (Some(total), Some(flag)) = (total, sum) {
            b.def_var(flag, bad);
            self.write(output, &[total])?;
        } else {
            self.body.reject(bad, self.body.overflow);
        }
        Ok(Some(end))
    }
}

// A map of two-word records can process two records per vector. Unzip
// the columns on load and interleave the results on store. All predicates
// use all-ones/zero masks. Only the sign bit of an overflow mask matters.
// Multiplication stays scalar. A reduction must also establish that every
// partial sum fits in i64 before it can commit a reassociated result.
impl Flow<'_, '_, '_> {
    fn vector_pairs(
        &mut self,
        map: &Map,
        input: Value,
        target: Option<Value>,
        count: Value,
        output: Id,
    ) -> Result<Value> {
        use cranelift_codegen::ir::{ConstantData, Endianness};
        let splats: Vec<_> = map
            .lanes
            .iter()
            .map(|lane| match *lane {
                Lane::Invariant(id, k) => {
                    let mut word = self.get(id)[k];
                    if self.schema(id).body() == &S::Bool {
                        word = self.body.b.ins().ineg(word);
                    }
                    Some(self.body.b.ins().splat(types::I64X2, word))
                }
                _ => None,
            })
            .collect();
        let b = &mut self.body.b;
        let [even, odd] = [0u8, 8].map(|offset| {
            b.func.dfg.immediates.push(ConstantData::from(
                (offset..offset + 8).chain(offset + 16..offset + 24).collect::<Vec<_>>(),
            ))
        });
        let little = MemFlags::new().with_endianness(Endianness::Little);
        let zero = b.ins().iconst(types::I64, 0);
        let clear = b.ins().splat(types::I64X2, zero);
        let end = b.ins().band_imm(count, -2);
        let bytes = b.ins().ishl_imm(end, 4);
        let stop = b.ins().iadd(input, bytes);
        let body = b.create_block();
        let done = b.create_block();
        let src = b.append_block_param(body, types::I64);
        let state = b.append_block_param(body, if target.is_some() { types::I64 } else { types::I64X2 });
        let mut overflow = b.append_block_param(body, types::I64X2);
        let bad = b.append_block_param(done, types::I64X2);
        let total = if let Some(dst) = target {
            b.ins().brif(end, body, &[input.into(), dst.into(), clear.into()], done, &[clear.into()]);
            None
        } else {
            let total = b.append_block_param(done, types::I64X2);
            b.ins().brif(
                end,
                body,
                &[input.into(), clear.into(), clear.into()],
                done,
                &[clear.into(), clear.into()],
            );
            Some(total)
        };
        b.switch_to_block(body);
        let a = b.ins().load(types::I8X16, MemFlags::new(), src, 0);
        let c = b.ins().load(types::I8X16, MemFlags::new(), src, 16);
        let fields = [even, odd].map(|pattern| {
            let v = b.ins().shuffle(a, c, pattern);
            b.ins().bitcast(types::I64X2, little, v)
        });
        let mut values: Vec<Value> = Vec::with_capacity(map.lanes.len());
        let mut guards = map.checks.iter();
        for (slot, lane) in map.lanes.iter().enumerate() {
            let value = match *lane {
                Lane::Element(i) => fields[i],
                Lane::Invariant(..) => splats[slot].unwrap(),
                Lane::Choose(test, yes, no) => b.ins().bitselect(values[test], values[yes], values[no]),
                Lane::Binary(op, x, y) => {
                    let (x, y) = (values[x], values[y]);
                    if matches!(op, Op::I64Add | Op::I64Sub | Op::I64Neg) {
                        let (result, flag) = match op {
                            Op::I64Neg => {
                                let r = b.ins().ineg(x);
                                (r, b.ins().band(x, r))
                            }
                            Op::I64Add => {
                                let r = b.ins().iadd(x, y);
                                let l = b.ins().bxor(x, r);
                                let h = b.ins().bxor(y, r);
                                (r, b.ins().band(l, h))
                            }
                            _ => {
                                let r = b.ins().isub(x, y);
                                let l = b.ins().bxor(x, y);
                                let h = b.ins().bxor(x, r);
                                (r, b.ins().band(l, h))
                            }
                        };
                        let flag = match *guards.next().expect("one guard per checked operation") {
                            None => flag,
                            Some((test, true)) => b.ins().band(flag, values[test]),
                            Some((test, false)) => b.ins().band_not(flag, values[test]),
                        };
                        overflow = b.ins().bor(overflow, flag);
                        result
                    } else {
                        let cc = match op {
                            Op::I64Lt => IntCC::SignedLessThan,
                            Op::I64Le => IntCC::SignedLessThanOrEqual,
                            Op::I64Gt => IntCC::SignedGreaterThan,
                            Op::I64Ge => IntCC::SignedGreaterThanOrEqual,
                            Op::I64Eq | Op::BoolEq => IntCC::Equal,
                            Op::I64Ne | Op::BoolNe => IntCC::NotEqual,
                            _ => unreachable!("supported pair comparison"),
                        };
                        b.ins().icmp(cc, x, y)
                    }
                }
            };
            values.push(value);
        }
        let next = b.ins().iadd_imm(src, 32);
        let more = b.ins().icmp(IntCC::NotEqual, next, stop);
        if let Some(total) = total {
            let term = values[map.result[0]];
            let sum = b.ins().iadd(state, term);
            // OR of unsigned magnitudes bounds every term. Checked operations
            // also contribute their overflow sign bit. A set high bit (including
            // abs(MIN)) forces an ordered retry, preserving error precedence.
            let magnitude = b.ins().iabs(term);
            let bound = b.ins().bor(overflow, magnitude);
            b.ins().brif(
                more,
                body,
                &[next.into(), sum.into(), bound.into()],
                done,
                &[bound.into(), sum.into()],
            );
            b.switch_to_block(done);
            let [a, c] = [0, 1].map(|i| b.ins().extractlane(bad, i));
            let bound = b.ins().bor(a, c);
            // At most bit_width(bound) + bit_width(end) bits are required
            // by any prefix. The scalar loop starts at zero on a failed proof.
            let bits = b.ins().clz(bound);
            let spare = b.ins().clz(end);
            let room = b.ins().iadd(bits, spare);
            let safe = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, room, 65);
            let [a, c] = [0, 1].map(|i| b.ins().extractlane(total, i));
            let sum = b.ins().iadd(a, c);
            let sum = b.ins().select(safe, sum, zero);
            let processed = b.ins().select(safe, end, zero);
            self.write(output, &[sum])?;
            return Ok(processed);
        }
        let l = b.ins().bitcast(types::I8X16, little, values[map.result[0]]);
        let r = b.ins().bitcast(types::I8X16, little, values[map.result[1]]);
        for (offset, pattern) in [(0, even), (16, odd)] {
            let pair = b.ins().shuffle(l, r, pattern);
            b.ins().store(MemFlags::new(), pair, state, offset);
        }
        let out = b.ins().iadd_imm(state, 32);
        b.ins().brif(more, body, &[next.into(), out.into(), overflow.into()], done, &[overflow.into()]);
        b.switch_to_block(done);
        if !map.checks.is_empty() {
            let negative = b.ins().icmp(IntCC::SignedLessThan, bad, clear);
            let fail = b.ins().vany_true(negative);
            self.body.reject(fail, self.body.overflow);
        }
        Ok(end)
    }
}
