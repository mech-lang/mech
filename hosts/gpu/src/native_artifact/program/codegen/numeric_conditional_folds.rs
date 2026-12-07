//! Read-only ordered folds inside a proved private enum arm. The two streams
//! have one fixed and one monotonically increasing coordinate each. Their
//! source reads and all integer arithmetic are validated before entering the loop.
use super::{Carry, Frame, Path, external, field, row_stop, successor};
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    program::prepare::readonly_numeric::{Operation, Proof},
};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags,
    condcodes::{FloatCC, IntCC},
    types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeCollectionPrimitive, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Id, NativeProgramFacts as Facts,
    NativeScalarKind as Kind, NativeScalarOp as Op, NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stream {
    array: usize,
    source: u32,
    varying_row: bool,
    plus_one: bool,
    fixed: u32,
}

struct Arm {
    // Path-local defs are essential: a checked boolean match assigns the same
    // selected result from different sources on its two alternatives.
    definitions: Vec<Id>,
    sites: BTreeSet<usize>,
    streams: [Stream; 2],
    previous: Id,
    selected: Id,
    advances: BTreeSet<u32>,
    pack: u32,
}

fn constant<'a>(facts: &'a Facts<'_>, value: Id) -> Option<&'a mech_core::ValueData> {
    facts
        .plan()
        .constants()
        .iter()
        .find(|v| v.value() == value)
        .map(|v| v.constant().data())
}

fn trace(
    facts: &Facts<'_>,
    frames: &NativeBufferFrames,
    proof: &Proof,
    k: Id,
    first: u32,
    take_old: bool,
) -> Option<Arm> {
    let kind = |v: Id| facts.plan().values().get(v.get() as usize)?.scalar_kind();
    let iteration = facts.plan().blocks()[first as usize].iteration();
    let mut at = first;
    let mut sites = BTreeSet::new();
    let mut definitions = Vec::new();
    let mut advances = BTreeSet::new();
    let mut reads = BTreeMap::new();
    let mut streams = None;
    let mut sum = None;
    let mut compare = None;
    let mut previous = None;
    let mut selected = None;
    while sites.len() < 64 {
        let site = at as usize;
        if !proof.sites.contains(&site) || !sites.insert(site) {
            return None;
        }
        let block = &facts.plan().blocks()[site];
        if block.iteration() != iteration
            || !matches!(
                proof.action(site),
                None | Some(Operation::CellRead { .. } | Operation::Frame | Operation::Aggregate)
            )
        {
            return None;
        }
        let out = match block.action() {
            Action::Scalar(Scalar::None) => None,
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) => {
                let [a, b] = operands.as_ref() else {
                    return None;
                };
                match op {
                    Op::U64Add
                        if *a == k
                            && matches!(
                                constant(facts, *b),
                                Some(mech_core::ValueData::U64(1))
                            )
                            && kind(*output) == Some(Kind::U64) =>
                    {
                        advances.insert(output.get());
                    }
                    Op::F64Add
                        if reads.len() == 2
                            && sum.is_none()
                            && kind(*output) == Some(Kind::F64) =>
                    {
                        if a == b {
                            return None;
                        }
                        streams = Some([*reads.get(&a.get())?, *reads.get(&b.get())?]);
                        sum = Some(*output);
                    }
                    Op::F64Ge
                        if Some(*b) == sum
                            && compare.is_none()
                            && kind(*a) == Some(Kind::F64)
                            && kind(*output) == Some(Kind::Bool) =>
                    {
                        compare = Some(*output);
                        previous = Some(*a);
                    }
                    _ => return None,
                }
                Some(*output)
            }
            Action::LibraryCall {
                template,
                operands,
                output,
            } if template.primitive() == NativeCollectionPrimitive::MatrixCellAccess => {
                let Operation::CellRead {
                    array,
                    row,
                    column,
                    output: native_output,
                } = proof.action(site)?
                else {
                    return None;
                };
                if *native_output != output.get()
                    || kind(*output) != Some(Kind::F64)
                    || !matches!(operands.as_ref(),[_,y,x] if y.get()==*row && x.get()==*column)
                {
                    return None;
                }
                let storage = proof.arrays.get(*array)?;
                if storage.width != 8 || storage.appends {
                    return None;
                }
                let offset = |id| {
                    if id == k.get() {
                        Some(false)
                    } else if advances.contains(&id) {
                        Some(true)
                    } else {
                        None
                    }
                };
                let (varying_row, plus_one, fixed) = match (offset(*row), offset(*column)) {
                    (Some(delta), None) => (true, delta, *column),
                    (None, Some(delta)) => (false, delta, *row),
                    _ => return None,
                };
                if reads
                    .insert(
                        output.get(),
                        Stream {
                            array: *array,
                            source: operands[0].get(),
                            varying_row,
                            plus_one,
                            fixed,
                        },
                    )
                    .is_some()
                {
                    return None;
                }
                Some(*output)
            }
            Action::Scalar(Scalar::Copy { source, output })
                if compare.is_some() && selected.is_none() =>
            {
                if *source != if take_old { previous? } else { sum? }
                    || kind(*output) != Some(Kind::F64)
                {
                    return None;
                }
                selected = Some(*output);
                Some(*output)
            }
            Action::LibraryCall { .. }
                if matches!(frames.action(site)?.operation(), Frame::Pack { .. }) =>
            {
                if reads.len() != 2 {
                    return None;
                }
                sites.remove(&site);
                return Some(Arm {
                    definitions,
                    sites,
                    streams: streams?,
                    previous: previous?,
                    selected: selected?,
                    advances,
                    pack: at,
                });
            }
            _ => return None,
        };
        if let Some(v) = out {
            definitions.push(v)
        }
        at = match block.terminator() {
            Term::Scalar(Branch::Jump(n)) => n,
            Term::Scalar(Branch::LiteralBranch { .. } | Branch::Branch { .. }) => {
                let (no, yes) = facts.boolean_branch_edges(at, compare?)?;
                if take_old { yes } else { no }
            }
            _ => return None,
        };
    }
    None
}

pub(in crate::native_artifact::program) struct Fold {
    pub first: usize,
    pub pack: u32,
    pub portable_steps: BTreeSet<usize>,
    pub next_k: u32,
    pub selected: u32,
    first_k: u32,
    stop: u32,
    previous: u32,
    streams: [Stream; 2],
}

impl Fold {
    fn at(
        facts: &Facts<'_>,
        frames: &NativeBufferFrames,
        proof: &Proof,
        tail: &NativeTailLoop,
        guard: usize,
    ) -> Option<Self> {
        let carrier = tail.carrier().get();
        let block = facts.plan().blocks().get(guard)?;
        let Action::Scalar(Scalar::Primitive {
            op: Op::U64Lt,
            operands,
            output,
        }) = block.action()
        else {
            return None;
        };
        let [k, bound] = operands.as_ref() else {
            return None;
        };
        let Term::Scalar(Branch::Branch {
            condition,
            yes: first,
            ..
        }) = block.terminator()
        else {
            return None;
        };
        if condition != *output || facts.predecessors(first).ok()? != [guard as u32] {
            return None;
        }
        let keep = trace(facts, frames, proof, *k, first, true)?;
        let take = trace(facts, frames, proof, *k, first, false)?;
        if keep.pack != take.pack
            || keep.previous != take.previous
            || keep.selected != take.selected
            || keep.streams != take.streams
            || keep.advances != take.advances
        {
            return None;
        }
        let kp = field(facts, carrier, k.get())?;
        let bp = field(facts, carrier, keep.previous.get())?;
        let [Path::EnumPayload { ordinal }, _] = kp else {
            return None;
        };
        if kp == bp || bp.first() != kp.first() {
            return None;
        }
        let available = |id| {
            if external(facts, id) {
                return true;
            }
            let Ok([d]) = facts.definition_sites(id) else {
                return false;
            };
            d.site()
                .is_some_and(|site| facts.strictly_dominates(site, first).unwrap_or(false))
        };
        if !available(k.get()) || !available(keep.previous.get()) {
            return None;
        }
        let fixed = |id| {
            available(id)
                && (external(facts, id)
                    || field(facts, carrier, id)
                        .is_some_and(|p| p.first() == kp.first() && p != kp && p != bp))
        };
        if !keep
            .streams
            .iter()
            .all(|s| fixed(s.fixed) && fixed(s.source))
            || !fixed(bound.get())
        {
            return None;
        }
        let [frontier] = facts.predecessors(keep.pack).ok()? else {
            return None;
        };
        if !keep.sites.contains(&(*frontier as usize))
            || !take.sites.contains(&(*frontier as usize))
        {
            return None;
        }
        let Action::LibraryCall { operands, .. } =
            facts.plan().blocks()[keep.pack as usize].action()
        else {
            return None;
        };
        let mut increments = operands.iter().filter(|v| keep.advances.contains(&v.get()));
        let next_k = *increments.next()?;
        if increments.next().is_some() || !operands.contains(&keep.selected) {
            return None;
        }
        // With both numeric outputs rebound, no other previous scalar/compare
        // may be read by the original publication suffix or a later arm.
        for v in keep
            .definitions
            .iter()
            .chain(&take.definitions)
            .copied()
            .chain([tail.carrier()])
        {
            if v != next_k
                && v != keep.selected
                && facts.old_value_has_future_reads(v, *frontier).ok()?
            {
                return None;
            }
        }
        let mut at = keep.pack;
        let mut seen = BTreeSet::new();
        let mut defs = BTreeMap::new();
        while at != tail.latch() {
            let i = at as usize;
            if seen.len() >= 32 || !seen.insert(i) || !proof.sites.contains(&i) {
                return None;
            }
            if facts.plan().blocks()[i].iteration() != block.iteration()
                || !matches!(
                    proof.action(i),
                    None | Some(Operation::Frame | Operation::Aggregate)
                )
            {
                return None;
            }
            let out = match facts.plan().blocks()[i].action() {
                Action::Scalar(Scalar::None) => None,
                Action::Scalar(Scalar::Copy { output, .. }) => Some(*output),
                Action::LibraryCall { output, .. }
                    if matches!(
                        frames.action(i)?.operation(),
                        Frame::Pack { .. } | Frame::EnumPack { .. } | Frame::Copy { .. }
                    ) =>
                {
                    Some(*output)
                }
                _ => return None,
            };
            if let Some(v) = out
                && (facts.old_value_has_future_reads(v, *frontier).ok()?
                    || defs.insert(v.get(), i).is_some())
            {
                return None;
            }
            at = successor(facts, i)?;
        }
        Carry {
            facts,
            frames,
            carrier,
            defs,
            replacements: [
                (k.get(), next_k.get()),
                (keep.previous.get(), keep.selected.get()),
            ],
        }
        .unchanged_except_update(tail.next().get(), &mut Vec::new(), &mut 256)?;
        let stop = row_stop(
            facts,
            proof,
            tail,
            first,
            std::iter::empty(),
            *ordinal,
            kp,
            bp,
            None,
            *frontier,
            None,
            false,
            None,
        )?.columns.stop;
        if stop != bound.get() {
            return None;
        }
        Some(Self {
            first: first as usize,
            pack: keep.pack,
            portable_steps: keep.sites.union(&take.sites).copied().collect(),
            next_k: next_k.get(),
            selected: keep.selected.get(),
            first_k: k.get(),
            stop,
            previous: keep.previous.get(),
            streams: keep.streams,
        })
    }

    pub(in crate::native_artifact::program) fn derive(
        facts: &Facts<'_>,
        frames: &NativeBufferFrames,
        proof: &Proof,
        tail: &NativeTailLoop,
    ) -> Vec<Self> {
        if !proof.exits.is_empty()
            || proof
                .actions
                .iter()
                .filter(|(_, op)| matches!(op, Operation::CellRead { .. }))
                .nth(1)
                .is_none()
        {
            return Vec::new();
        }
        proof
            .sites
            .iter()
            .filter_map(|&i| Self::at(facts, frames, proof, tail, i))
            .collect()
    }

    pub(in crate::native_artifact::program) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        proof: &Proof,
        shadow: usize,
        slow: Block,
        pack: Block,
    ) {
        let k = words.read(b, self.first_k as usize);
        let stop = words.read(b, self.stop as usize);
        let entry = b.create_block();
        let nonempty = b.ins().icmp(IntCC::UnsignedLessThan, k, stop);
        b.ins().brif(nonempty, entry, &[], slow, &[]);
        b.switch_to_block(entry);
        let mut valid = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, k, 0);
        let last = b.ins().iadd_imm(stop, -1);
        let mut inputs = Vec::new();
        for stream in self.streams {
            let view = shadow + proof.view(stream.array);
            let base = words.read(b, view);
            let rows = words.read(b, view + 2);
            let cols = words.read(b, view + 3);
            let fixed = words.read(b, stream.fixed as usize);
            let (vary_bound, fixed_bound) = if stream.varying_row {
                (rows, cols)
            } else {
                (cols, rows)
            };
            let least = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, fixed, 0);
            let within = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, fixed, fixed_bound);
            let max = if stream.plus_one { stop } else { last };
            let upper = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, max, vary_bound);
            let fixed_ok = b.ins().band(least, within);
            let stream_ok = b.ins().band(fixed_ok, upper);
            valid = b.ins().band(valid, stream_ok);
            inputs.push((stream, base, cols, fixed));
        }
        let ready = b.create_block();
        b.ins().brif(valid, ready, &[], slow, &[]);
        b.switch_to_block(ready);
        let mut starts = Vec::new();
        let mut strides = Vec::new();
        for (stream, base, cols, fixed) in inputs {
            let index = if stream.plus_one {
                k
            } else {
                b.ins().iadd_imm(k, -1)
            };
            let axis = b.ins().iadd_imm(fixed, -1);
            let (r, c) = if stream.varying_row {
                (index, axis)
            } else {
                (axis, index)
            };
            let r_off = b.ins().imul(r, cols);
            let at = b.ins().iadd(r_off, c);
            let bytes = b.ins().ishl_imm(at, 3);
            starts.push(b.ins().iadd(base, bytes));
            strides.push(if stream.varying_row {
                b.ins().ishl_imm(cols, 3)
            } else {
                b.ins().iconst(types::I64, 8)
            });
        }
        let best = words.read(b, self.previous as usize);
        let best = b.ins().bitcast(types::F64, MemFlags::new(), best);
        let count = b.ins().isub(stop, k);
        let body = b.create_block();
        let left = b.append_block_param(body, types::I64);
        let right = b.append_block_param(body, types::I64);
        let n = b.append_block_param(body, types::I64);
        let prev = b.append_block_param(body, types::F64);
        let done = b.create_block();
        let chosen = b.append_block_param(done, types::F64);
        b.ins().jump(
            body,
            &[
                starts[0].into(),
                starts[1].into(),
                count.into(),
                best.into(),
            ],
        );
        b.switch_to_block(body);
        let a = b.ins().load(types::F64, MemFlags::new(), left, 0);
        let c = b.ins().load(types::F64, MemFlags::new(), right, 0);
        let term = b.ins().fadd(a, c);
        let keep = b.ins().fcmp(FloatCC::GreaterThanOrEqual, prev, term);
        let acc = b.ins().select(keep, prev, term);
        let l = b.ins().iadd(left, strides[0]);
        let r = b.ins().iadd(right, strides[1]);
        let remain = b.ins().iadd_imm(n, -1);
        b.ins().brif(
            remain,
            body,
            &[l.into(), r.into(), remain.into(), acc.into()],
            done,
            &[acc.into()],
        );
        b.switch_to_block(done);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), chosen);
        words.write(b, self.next_k as usize, stop);
        words.write(b, self.selected as usize, bits);
        b.ins().jump(pack, &[]);
    }
}
