//! Interleave independent integer index searches in a short ASCII gather.
//! No string address is read until every index in a batch is validated.
//! The scalar cursor resumes before an uncommitted group on any bailout.
use super::super::{
    Action, End, Flow, Id, IntCC, Loop, MemFlags, NativeScalarOp as Op,
    NativeStructuralObservation as Observation, NativeStructuralStep as Field, P, Result, S,
    Scalar, Term, U64, Value, Variable, carriers,
    numeric_bounds::{ArithmeticArm, Constants, boolean_branch, literal_successor},
    types,
};
use super::{Indexed, Projection};
use cranelift_codegen::ir::InstBuilder;
use mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX;
use mech_engine::native_artifact::NativeTailLoop;

#[path = "flow_join_pairs.rs"]
mod pairs;

// The scalar and packed emitters use the same group size, restart cursor,
// speculation budget and commit checks.
const LANES: usize = 4;
enum Step {
    Scalar(u32),
    Select(Id, ArithmeticArm, ArithmeticArm),
}

pub(super) struct Batch {
    element: Id,
    setup: Vec<u32>,
    tail: NativeTailLoop,
    inputs: Vec<Id>,
    steps: Vec<Step>,
    stop: Id,
    on_true: bool,
    advance: Id,
    varying: usize,
    cutoff: Option<usize>,
}

fn jump(flow: &Flow<'_, '_, '_>, site: u32) -> Option<u32> {
    match flow.plan.blocks()[site as usize].terminator() {
        Term::Scalar(End::Jump(next)) => Some(next),
        _ => None,
    }
}

// Trace only the final copy/pack chain. Any other work, nested branch or
// early exit must stay on the ordinary scalar path.
fn endpoint(flow: &Flow<'_, '_, '_>, mut at: u32, tail: &NativeTailLoop) -> Option<(bool, Id)> {
    let mut current = None;
    for _ in 0..10 {
        if at == tail.finish() || at == tail.latch() {
            let done = at == tail.finish();
            if current != Some(if done { tail.returned() } else { tail.next() }) {
                return None;
            }
            return Some((done, carriers::uncopy(flow.facts, current?)?));
        }
        match flow.plan.blocks()[at as usize].action() {
            Action::Scalar(Scalar::None) => {}
            Action::Scalar(Scalar::Copy { source, output })
                if current.is_none_or(|v| v == *source) =>
            {
                current = Some(*output);
            }
            Action::LibraryCall {
                template, output, ..
            } if current.is_none() && matches!(template.primitive(), P::CompositePack(_)) => {
                current = Some(*output);
            }
            _ => return None,
        }
        at = jump(flow, at)?;
    }
    None
}

// If the first comparison selects a literal, ordinary constant propagation
// may prove the entire path to the return edge. Test the next cursor against
// the same invariant before replaying a costly terminal iteration. A numeric
// comparison alone is insufficient: even a terminal step might overflow.
fn terminal_prefix(
    flow: &Flow<'_, '_, '_>,
    steps: &[Step],
    tail: &NativeTailLoop,
    varying: usize,
    width: usize,
    returns: u32,
) -> Option<usize> {
    let mut guard = None;
    for step in steps {
        let Step::Scalar(at) = step else {
            let Step::Select(condition, yes, _) = step else {
                return None;
            };
            let (test, bound) = guard?;
            if *condition != test {
                return None;
            }
            let (_, destination) = literal_successor(flow.facts, yes.literal_copy? as usize)?;
            return (destination == returns).then_some(bound);
        };
        match flow.plan.blocks()[*at as usize].action() {
            Action::Structural { .. } => {}
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) => {
                let (current, limit) = match op {
                    Op::U64Le => (operands[0], operands[1]),
                    Op::U64Ge => (operands[1], operands[0]),
                    _ => return None,
                };
                let field =
                    |i, value| carriers::unchanged_field(flow.facts, tail.carrier(), i, value);
                if !field(varying, current) {
                    return None;
                }
                let bound = (0..width).find(|&i| i != varying && field(i, limit))?;
                guard = Some((*output, bound));
            }
            _ => return None,
        }
    }
    None
}

// Bound the specialization to one 4 KiB table per call site. Positions
// and results in each row are byte sized. The other dimension is the
// immutable length of the text, never a property of a particular input.
const WIDTH: usize = 256;
const ROWS: usize = 4096 / WIDTH;

impl Batch {
    fn fold_step(
        &self,
        f: &Flow<'_, '_, '_>,
        env: &mut Constants,
        index: usize,
        len: usize,
    ) -> Option<usize> {
        env.reset();
        for step in &self.steps {
            match step {
                Step::Scalar(site) => match f.plan.blocks()[*site as usize].action() {
                    Action::Structural { path, output, .. } => {
                        let [Field::TupleItem { ordinal }] = path.as_ref() else {
                            return None;
                        };
                        let n = if *ordinal as usize == self.varying {
                            index
                        } else {
                            len
                        };
                        env.bind(*output, n as u64);
                    }
                    _ => env.primitive(f.plan, *site)?,
                },
                Step::Select(test, yes, no) => {
                    let arm = if env.unsigned(*test)? != 0 { yes } else { no };
                    env.arm(f.plan, arm)?;
                }
            }
        }
        if (env.unsigned(self.stop)? != 0) == self.on_true {
            Some(index)
        } else {
            usize::try_from(env.unsigned(self.advance)?)
                .ok()
                .filter(|&next| next < index)
        }
    }

    pub(super) fn small_domain(&self, f: &Flow<'_, '_, '_>) -> Option<Vec<u8>> {
        // The proof identifies the invariant as a length projection and
        // proves every in-bounds index returns itself without an error.
        self.cutoff?;
        if self.inputs.len() != 2 {
            return None;
        }
        let mut env = Constants::new(f.plan);
        let mut cells = vec![0u8; WIDTH * ROWS];
        let mut useful = false;
        for (n, row) in cells.chunks_exact_mut(WIDTH).enumerate() {
            let len = n + 1;
            for index in 1..WIDTH {
                if index <= len {
                    row[index] = index as u8;
                } else if let Some(next) = self.fold_step(f, &mut env, index, len)
                    && next < index
                {
                    // Induction over strictly decreasing states. An unknown
                    // or invalid result stays zero and takes the scalar path.
                    row[index] = row[next];
                    useful |= row[index] != 0;
                }
            }
        }
        useful.then_some(cells)
    }

    pub(super) fn derive(flow: &Flow<'_, '_, '_>, map: Projection) -> Option<Self> {
        let plan = flow.plan;
        let block = |site: u32| &plan.blocks()[site as usize];
        let Loop::Collection(cursor) = &plan.iterations()[map.iteration as usize] else {
            return None;
        };
        let element = cursor.element()?;
        let mut at = cursor.body();
        if !matches!(block(at).action(), Action::CollectionElement { iteration } if *iteration == map.iteration)
        {
            return None;
        }
        at = jump(flow, at)?;
        let mut setup = Vec::new();
        let mut init = None;
        for _ in 0..12 {
            match block(at).action() {
                Action::Scalar(Scalar::None) => {}
                Action::Scalar(Scalar::Primitive {
                    op: Op::U64Add | Op::U64Sub,
                    ..
                }) => setup.push(at),
                Action::LibraryCall {
                    template, operands, ..
                } if template.primitive() == P::SequenceLength
                    && operands.as_ref() == [map.source] =>
                {
                    setup.push(at)
                }
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } if matches!(template.primitive(), P::CompositePack(_))
                    && operands.iter().all(|&id| flow.schema(id).body() == &U64) =>
                {
                    init = Some((operands.to_vec(), *output));
                    at = jump(flow, at)?;
                    break;
                }
                _ => return None,
            }
            at = jump(flow, at)?;
        }
        let (inputs, seed) = init?;
        let Action::Initialize { iteration } = *block(at).action() else {
            return None;
        };
        let Loop::Tail(tail) = &plan.iterations()[iteration as usize] else {
            return None;
        };
        if tail.seed() != seed
            || tail.parent() != Some(map.iteration)
            || tail.result() != map.ordinal
            || jump(flow, tail.exit())? != map.selection
            || !matches!(block(tail.exit()).action(), Action::Scalar(Scalar::Copy { source, output })
                if *source == tail.returned() && *output == tail.result())
            || jump(
                flow,
                plan.collections()[cursor.collection() as usize].push(),
            )? != cursor.latch()
            || !matches!(flow.schema(tail.carrier()).body(), S::Tuple(fields) if fields.len() == inputs.len())
        {
            return None;
        }
        // Setup runs for each lane before any lane enters the recurrence.
        // Generator-local values must flow into it only through the seed,
        // never by capturing a variable overwritten by the next lane.
        let captured = |id: Id| {
            !flow.facts.read_roles(id).is_ok_and(|reads| {
                reads.iter().all(|read| match *read {
                    super::super::Read::Action(site) | super::super::Read::Terminator(site) => {
                        block(site).iteration() == Some(map.iteration)
                    }
                    _ => false,
                })
            })
        };
        if captured(element)
            || setup.iter().any(|&site| match block(site).action() {
                Action::LibraryCall { output, .. }
                | Action::Scalar(Scalar::Primitive { output, .. }) => captured(*output),
                _ => true,
            })
        {
            return None;
        }
        let mut steps = Vec::new();
        let mut costly = false;
        at = tail.body();
        for _ in 0..52 {
            if block(at).iteration() != Some(iteration) {
                return None;
            }
            match block(at).action() {
                Action::Scalar(Scalar::None) => {}
                Action::Structural {
                    source,
                    observation: Observation::U64,
                    path,
                    ..
                } if *source == tail.carrier()
                    && matches!(path.as_ref(), [Field::TupleItem { .. }]) =>
                {
                    steps.push(Step::Scalar(at))
                }
                Action::Scalar(Scalar::Primitive { op, operands, .. }) => {
                    let safe = match op {
                        Op::U64ToF64
                        | Op::F64Mul
                        | Op::F64Add
                        | Op::F64Sub
                        | Op::U64Eq
                        | Op::U64Ne
                        | Op::U64Le
                        | Op::U64Ge
                        | Op::U64Lt
                        | Op::U64Gt
                        | Op::BoolAnd
                        | Op::BoolOr => true,
                        Op::F64Sqrt => {
                            costly = true;
                            true
                        }
                        Op::U64Div | Op::U64Rem => matches!(flow.constant(operands[1]),
                            Some(super::super::ValueData::U64(n)) if *n != 0),
                        Op::U64Add | Op::U64Sub | Op::U64Mul | Op::F64ToU64 => {
                            flow.scalar_proofs[at as usize].arithmetic
                        }
                        _ => false,
                    };
                    if !safe {
                        return None;
                    }
                    steps.push(Step::Scalar(at));
                }
                _ => return None,
            }
            if let Some(next) = jump(flow, at) {
                at = next;
                continue;
            }
            let (condition, no, yes) = boolean_branch(flow.facts, at)?;
            if let (Some(a), Some(b)) = (
                flow.arithmetic_arm(yes, iteration),
                flow.arithmetic_arm(no, iteration),
            ) && a.join == b.join
                && a.output == b.output
            {
                at = a.join;
                steps.push(Step::Select(condition, a, b));
                continue;
            }
            let (on_true, a) = endpoint(flow, yes, tail)?;
            let (on_false, b) = endpoint(flow, no, tail)?;
            if !costly || on_true == on_false {
                return None;
            }
            let (returned, next) = if on_true { (a, b) } else { (b, a) };
            let [definition] = flow.facts.definition_sites(next.get()).ok()? else {
                return None;
            };
            let Action::LibraryCall {
                template, operands, ..
            } = block(definition.site()?).action()
            else {
                return None;
            };
            if !matches!(template.primitive(), P::CompositePack(_))
                || operands.len() != inputs.len()
            {
                return None;
            }
            let varying = (0..inputs.len())
                .find(|&i| carriers::unchanged_field(flow.facts, tail.carrier(), i, returned))?;
            // Inactive lanes can replay the same (successful) terminal step.
            // Every other state component must be constant across the backedge.
            for (i, &value) in operands.iter().enumerate() {
                if i != varying && !carriers::unchanged_field(flow.facts, tail.carrier(), i, value)
                {
                    return None;
                }
            }
            let cutoff = terminal_prefix(
                flow,
                &steps,
                tail,
                varying,
                inputs.len(),
                if on_true { yes } else { no },
            ).filter(|&field| setup.iter().any(|&site| {
                matches!(block(site).action(), Action::LibraryCall { output, .. } if *output == inputs[field])
            }));
            return Some(Self {
                cutoff,
                element,
                setup,
                inputs,
                tail: tail.clone(),
                steps,
                stop: condition,
                on_true,
                advance: operands[varying],
                varying,
            });
        }
        None
    }

    // select(other || next >= current, current, next) is a conditional
    // unsigned minimum. This removes the boolean round trip in the chain
    // that computes the next cursor. Keep the full test for scalar exits.
    fn progress_guard(&self, flow: &Flow<'_, '_, '_>) -> Option<Id> {
        self.cutoff?;
        if !self.on_true {
            return None;
        }
        let inputs = |id: Id| {
            let [def] = flow.facts.definition_sites(id.get()).ok()? else {
                return None;
            };
            let Action::Scalar(Scalar::Primitive { op, operands, .. }) =
                flow.plan.blocks()[def.site()? as usize].action()
            else {
                return None;
            };
            let &[a, b] = operands.as_ref() else {
                return None;
            };
            Some((*op, a, b))
        };
        let (Op::BoolOr, p, q) = inputs(self.stop)? else {
            return None;
        };
        for (test, other) in [(p, q), (q, p)] {
            let (next, current) = match inputs(test) {
                Some((Op::U64Ge | Op::U64Gt, a, b)) => (a, b),
                Some((Op::U64Le | Op::U64Lt, a, b)) => (b, a),
                _ => continue,
            };
            if next == self.advance
                && carriers::unchanged_field(flow.facts, self.tail.carrier(), self.varying, current)
            {
                return Some(other);
            }
        }
        None
    }

    pub(super) fn emit(
        &self,
        f: &mut Flow<'_, '_, '_>,
        indexed: Indexed,
        buffer: Variable,
    ) -> Result<Value> {
        let frame = f.iterations[indexed.projection.iteration as usize];
        let limit = f.body.b.use_var(frame.limit);
        let first = f.body.b.use_var(frame.first);
        let target = f.body.b.use_var(buffer);
        let data = f.body.b.use_var(indexed.source);
        let bytes = f.get(indexed.projection.source)[2];
        let table = if let Some(base) = indexed.lookup {
            let row = f.body.b.ins().iadd_imm(bytes, -1);
            let fits = f
                .body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, row, ROWS as i64);
            let offset = f.body.b.ins().imul_imm(row, WIDTH as i64);
            Some((f.body.b.ins().iadd(base, offset), fits))
        } else {
            None
        };
        let group = f.body.b.create_block();
        let seed = f.body.b.create_block();
        let recur = f.body.b.create_block();
        let check = f.body.b.create_block();
        let store = f.body.b.create_block();
        let resume = f.body.b.create_block();
        let zero = f.iconst(0);
        let used = f.body.b.declare_var(types::I64);
        f.body.b.def_var(used, zero);
        let fallback = f.body.b.ins().icmp_imm(IntCC::Equal, data, 0);
        f.body.b.ins().brif(fallback, resume, &[], group, &[]);
        f.body.b.switch_to_block(group);
        let base = f.body.b.use_var(used);
        let end = f.body.b.ins().iadd_imm(base, LANES as i64);
        let fits = f
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, end, limit);
        f.body.b.ins().brif(fits, seed, &[], resume, &[]);
        f.body.b.switch_to_block(seed);
        let start = f.body.b.ins().iadd(first, base);
        let mut states = Vec::new();
        let mut bad = f.body.b.ins().iconst(types::I8, 0);
        for lane in 0..LANES {
            let item = f.body.b.ins().iadd_imm(start, lane as i64);
            f.write(self.element, &[item])?;
            for &site in &self.setup {
                match f.plan.blocks()[site as usize].action() {
                    Action::LibraryCall { output, .. } => f.write(*output, &[bytes])?,
                    Action::Scalar(Scalar::Primitive {
                        op,
                        operands,
                        output,
                    }) => {
                        let (a, b) = (f.word(operands[0])?, f.word(operands[1])?);
                        let (word, error) = if *op == Op::U64Add {
                            f.body.b.ins().uadd_overflow(a, b)
                        } else {
                            f.body.b.ins().usub_overflow(a, b)
                        };
                        bad = f.body.b.ins().bor(bad, error);
                        f.write(*output, &[word])?;
                    }
                    _ => unreachable!(),
                }
            }
            let fields = self
                .inputs
                .iter()
                .map(|&id| f.word(id))
                .collect::<Result<Vec<_>>>()?;
            let cursor = f.body.b.declare_var(types::I64);
            f.body.b.def_var(cursor, fields[self.varying]);
            states.push((cursor, fields));
        }
        // This is a speculative bound only. Restart long-running groups
        // in source order, without imposing any runtime work limit.
        let fuel = f.body.b.declare_var(types::I64);
        let initial = f.iconst(16);
        f.body.b.def_var(fuel, initial);
        f.body.b.ins().brif(bad, resume, &[], recur, &[]);
        f.body.b.switch_to_block(recur);
        f.body.b.append_block_param(check, types::I8);
        for _ in 0..LANES {
            f.body.b.append_block_param(check, types::I64);
        }
        if let Some((row, fits)) = table {
            let positions: Vec<_> = states
                .iter()
                .map(|(cursor, _)| f.body.b.use_var(*cursor))
                .collect();
            // OR combines the high bits without a branch per cursor.
            let high = positions
                .iter()
                .copied()
                .reduce(|a, b| f.body.b.ins().bor(a, b))
                .unwrap();
            let small = f
                .body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, high, WIDTH as i64);
            let hit = f.body.b.ins().band(fits, small);
            let lookup = f.body.b.create_block();
            let regular = f.body.b.create_block();
            f.body.b.ins().brif(hit, lookup, &[], regular, &[]);
            f.body.b.switch_to_block(lookup);
            let mut words = vec![f.body.b.ins().iconst(types::I8, 0).into()];
            for pos in positions {
                let ptr = f.body.b.ins().iadd(row, pos);
                let index = f
                    .body
                    .b
                    .ins()
                    .uload8(types::I64, MemFlags::trusted(), ptr, 0);
                words.push(index.into());
            }
            f.body.b.ins().jump(check, &words);
            f.body.b.switch_to_block(regular);
        }
        let (all, failed, indices) = self.advance_cursors(f, states)?;
        let remaining = f.body.b.use_var(fuel);
        let left = f.body.b.ins().iadd_imm(remaining, -1);
        f.body.b.def_var(fuel, left);
        let exhausted = f.body.b.ins().icmp_imm(IntCC::Equal, left, 0);
        let bail = f.body.b.ins().bor(exhausted, failed);
        let exit = f.body.b.ins().bor(bail, all);
        let mut words = vec![bail.into()];
        for index in indices {
            words.push(index.into());
        }
        f.body.b.ins().brif(exit, check, &words, recur, &[]);
        f.body.b.switch_to_block(check);
        let mut invalid = f.body.b.block_params(check)[0];
        let indices = f.body.b.block_params(check)[1..].to_vec();
        let ceiling = f.iconst(PORTABLE_SELECTOR_INDEX_MAX as u64);
        let bound = f.body.b.ins().umin(bytes, ceiling);
        let mut offsets = Vec::new();
        for index in indices {
            let offset = f.body.b.ins().iadd_imm(index, -1);
            let oob = f
                .body
                .b
                .ins()
                .icmp(IntCC::UnsignedGreaterThanOrEqual, offset, bound);
            invalid = f.body.b.ins().bor(invalid, oob);
            offsets.push(offset);
        }
        f.body.b.ins().brif(invalid, resume, &[], store, &[]);
        f.body.b.switch_to_block(store);
        // Commit only a complete validated group. A local slot holds the
        // full range. An owned buffer may be empty or have less than one
        // group's spare capacity. Grow at the same initialized prefix as
        // the scalar writer and recheck the actual capacity it returned.
        let capacity = f.body.b.use_var(indexed.capacity);
        let room = f.body.b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, capacity);
        let write = f.body.b.create_block();
        let grow = f.body.b.create_block();
        f.body.b.set_cold_block(grow);
        f.body.b.ins().brif(room, write, &[], grow, &[]);
        f.body.b.switch_to_block(grow);
        let capacity = f.grow_indexed_join(indexed, target, base, limit)?;
        let room = f.body.b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, capacity);
        f.body.b.ins().brif(room, write, &[], resume, &[]);
        f.body.b.switch_to_block(write);
        let output = f.body.b.use_var(indexed.destination);
        let dest = f.body.b.ins().iadd(output, base);
        for (lane, offset) in offsets.into_iter().enumerate() {
            let address = f.body.b.ins().iadd(data, offset);
            let byte = f
                .body
                .b
                .ins()
                .load(types::I8, MemFlags::trusted(), address, 0);
            f.body
                .b
                .ins()
                .store(MemFlags::trusted(), byte, dest, lane as i32);
        }
        f.body.b.def_var(used, end);
        f.body.b.ins().jump(group, &[]);
        f.body.b.switch_to_block(resume);
        let written = f.body.b.use_var(used);
        f.body.b.def_var(indexed.written, written);
        Ok(written)
    }

    fn advance_cursors(
        &self,
        f: &mut Flow<'_, '_, '_>,
        states: Vec<(Variable, Vec<Value>)>,
    ) -> Result<(Value, Value, Vec<Value>)> {
        if self.supports_pairs(f) {
            return self.paired(f, &states);
        }
        let mut all = f.body.b.ins().iconst(types::I8, 1);
        let mut failed = f.body.b.ins().iconst(types::I8, 0);
        let mut indices = Vec::new();
        let progress = self.progress_guard(f);
        for (cursor, mut fields) in states {
            let current = f.body.b.use_var(cursor);
            fields[self.varying] = current;
            let limit = self.cutoff.map(|i| fields[i]);
            f.write(self.tail.carrier(), &fields)?;
            for step in &self.steps {
                match step {
                    Step::Scalar(at) => {
                        let block = &f.plan.blocks()[*at as usize];
                        f.action(
                            block.action(),
                            block.iteration(),
                            None,
                            f.scalar_proofs[*at as usize],
                        )?;
                    }
                    Step::Select(condition, a, b) => {
                        let predicate = f.word(*condition)?;
                        let (l, le) = f.arm_result(a)?;
                        let (r, re) = f.arm_result(b)?;
                        let value = f.body.b.ins().select(predicate, l, r);
                        let error = f.body.b.ins().select(predicate, le, re);
                        failed = f.body.b.ins().bor(failed, error);
                        f.write(a.output, &[value])?;
                    }
                }
            }
            let stop = f.word(self.stop)?;
            let next = f.word(self.advance)?;
            let held = if let Some(other) = progress {
                let guard = f.word(other)?;
                let smaller = f.body.b.ins().umin(current, next);
                f.body.b.ins().select(guard, current, smaller)
            } else if self.on_true {
                f.body.b.ins().select(stop, current, next)
            } else {
                f.body.b.ins().select(stop, next, current)
            };
            f.body.b.def_var(cursor, held);
            // When every in-bounds ordinal is terminal, use the next
            // ordinal directly. A stopped out-of-range lane stays held
            // until the budget expires and the scalar path raises its error.
            let done = if let Some(limit) = limit {
                f.body
                    .b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, held, limit)
            } else {
                let cmp = if self.on_true {
                    IntCC::NotEqual
                } else {
                    IntCC::Equal
                };
                f.body.b.ins().icmp_imm(cmp, stop, 0)
            };
            all = f.body.b.ins().band(all, done);
            indices.push(held);
        }
        Ok((all, failed, indices))
    }
}
