//! Prove that a private point update re-enters the same source arm up to an
//! exclusive column limit. Only the source matrix and column may change.
use super::{Prefix, successor, windows::Window};
use crate::native_artifact::program::prepare::readonly_numeric::{Operation, Proof};
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as Frame, NativeBufferFrames, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeProgramFacts as Facts,
    NativeProgramProducerRole as Role, NativeScalarKind as Kind, NativeScalarOp as Op,
    NativeStructuralObservation as Observation, NativeStructuralStep as Path, NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program) struct RowRun {
    pub stop: u32,
    pub column: u32,
    pub after_write: u32,
    pub write: usize,
    pub fresh: usize,
}

fn external(facts: &Facts<'_>, value: u32) -> bool {
    matches!(facts.definition_sites(value), Ok([d]) if matches!(d.role(), Role::Constant | Role::Input))
}

// Direct source projections only. A nested enum would require additional tag
// proofs before its comparison and field reads could be skipped on repetition.
fn field<'a>(facts: &'a Facts<'_>, carrier: u32, id: u32) -> Option<&'a [Path]> {
    let [def] = facts.definition_sites(id).ok()? else {
        return None;
    };
    match facts.plan().blocks().get(def.site()? as usize)?.action() {
        Action::Structural {
            source,
            path,
            observation: Observation::U64 | Observation::CanonicalValue,
            ..
        } if source.get() == carrier
            && matches!(
                path.as_ref(),
                [Path::EnumPayload { .. }, Path::TupleItem { .. }]
            ) =>
        {
            Some(path)
        }
        _ => None,
    }
}

struct Carry<'a, 'p> {
    facts: &'a Facts<'p>,
    frames: &'a NativeBufferFrames,
    carrier: u32,
    // The same logical 'next' has other definitions on the row-end and exit
    // arms. Only the straight-line suffix of this store may supply its recipe.
    defs: BTreeMap<u32, usize>,
    old_matrix: u32,
    new_matrix: u32,
    column: u32,
    increment: u32,
}

impl Carry<'_, '_> {
    fn unchanged_except_update(
        &self,
        id: u32,
        path: &mut Vec<Path>,
        budget: &mut usize,
    ) -> Option<()> {
        *budget = budget.checked_sub(1)?;
        if path.len() > 32 {
            return None;
        }
        if id == self.new_matrix || id == self.increment {
            let source = if id == self.new_matrix {
                self.old_matrix
            } else {
                self.column
            };
            return (field(self.facts, self.carrier, source)? == path.as_slice()).then_some(());
        }
        let Some(&site) = self.defs.get(&id) else {
            // A straight copy of the OLD matrix/column would otherwise look
            // invariant. Both changing fields have exactly one legal producer.
            let p = field(self.facts, self.carrier, id)?;
            return (p == path.as_slice()
                && p != field(self.facts, self.carrier, self.old_matrix)?
                && p != field(self.facts, self.carrier, self.column)?)
            .then_some(());
        };
        let action = self.facts.plan().blocks()[site].action();
        if let Action::Scalar(Scalar::Copy { source, .. }) = action {
            return self.unchanged_except_update(source.get(), path, budget);
        }
        match self.frames.action(site)?.operation() {
            Frame::Copy { source, .. } => self.unchanged_except_update(source.get(), path, budget),
            Frame::EnumPack {
                payload, ordinal, ..
            } if path.is_empty() => {
                path.push(Path::EnumPayload { ordinal: *ordinal });
                let result = self.unchanged_except_update(payload.get(), path, budget);
                path.pop();
                result
            }
            Frame::Pack { .. } if path.len() == 1 => {
                let Action::LibraryCall { operands, .. } = action else {
                    return None;
                };
                for (n, arg) in operands.iter().enumerate() {
                    path.push(Path::TupleItem {
                        ordinal: u32::try_from(n).ok()?,
                    });
                    self.unchanged_except_update(arg.get(), path, budget)?;
                    path.pop();
                }
                Some(())
            }
            _ => None,
        }
    }
}

fn supported_header_op(op: Op) -> bool {
    matches!(
        op,
        Op::U64Eq | Op::U64Ne | Op::U64Ge | Op::U64Gt | Op::U64Le | Op::U64Lt
    )
}

fn row_stop(
    facts: &Facts<'_>,
    proof: &Proof,
    tail: &NativeTailLoop,
    prefix: &Prefix,
    ordinal: u32,
    column_path: &[Path],
    matrix_path: &[Path],
    column: u32,
    write: u32,
) -> Option<u32> {
    let carrier = tail.carrier().get();
    let stable = |v| {
        external(facts, v)
            || field(facts, carrier, v).is_some_and(|p| {
                p != column_path
                    && p != matrix_path
                    && p.first() == Some(&Path::EnumPayload { ordinal })
            })
    };
    if prefix
        .inputs
        .iter()
        .any(|(&v, &kind)| kind == Kind::F64 && !stable(v))
    {
        return None;
    }
    // Reverse slice stops at the header: other arms can reach the window on a
    // later iteration but those paths must cross the latch before doing so.
    let first = u32::try_from(prefix.first).ok()?;
    if !facts.strictly_dominates(tail.header(), first).ok()? {
        return None;
    }
    let mut reaches = BTreeSet::new();
    let mut todo = vec![u32::try_from(prefix.first).ok()?];
    while let Some(i) = todo.pop() {
        if i == tail.latch()
            || !proof.sites.contains(&(i as usize))
            || facts.plan().blocks()[i as usize].iteration()
                != facts.plan().blocks()[tail.header() as usize].iteration()
        {
            return None;
        }
        if !reaches.insert(i) || i == tail.header() {
            continue;
        }
        todo.extend(facts.predecessors(i).ok()?.iter().copied());
    }
    let mut at = tail.header();
    let mut seen = BTreeSet::new();
    let mut predicates = BTreeMap::new();
    let mut required_tag = false;
    let mut limit = None;
    while at as usize != prefix.first {
        if !seen.insert(at) || !proof.sites.contains(&(at as usize)) {
            return None;
        }
        let block = facts.plan().blocks().get(at as usize)?;
        match block.action() {
            Action::Scalar(Scalar::None) => {}
            Action::Structural {
                source,
                path,
                observation: Observation::EnumOrdinal { ordinal: observed },
                output,
            } if source.get() == carrier && path.is_empty() => {
                if facts.old_value_has_future_reads(*output, write).ok()? {
                    return None;
                }
                predicates.insert(output.get(), (Some(*observed == ordinal), None));
            }
            Action::Structural { output, .. }
                if field(facts, carrier, output.get())?.first()
                    == Some(&Path::EnumPayload { ordinal }) =>
            {
                let p = field(facts, carrier, output.get())?;
                // Earlier guard arms can bind the changing column to additional
                // SSA names. Only the actual writer column is republished.
                if (p == column_path || p == matrix_path)
                    && output.get() != column
                    && facts.old_value_has_future_reads(*output, write).ok()?
                {
                    return None;
                }
            }
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) if supported_header_op(*op) => {
                if facts.old_value_has_future_reads(*output, write).ok()? {
                    return None;
                }
                let [a, b] = operands.as_ref() else {
                    return None;
                };
                let (a, b) = (a.get(), b.get());
                if stable(a) && stable(b) {
                    predicates.insert(output.get(), (None, None));
                } else if field(facts, carrier, a)? == column_path
                    && stable(b)
                    && matches!(op, Op::U64Lt | Op::U64Ge)
                {
                    predicates.insert(output.get(), (None, Some((*op, b))));
                } else {
                    return None;
                }
            }
            _ => return None,
        }
        at = match block.terminator() {
            Term::TailHeader { body, .. } if at == tail.header() => body,
            Term::Scalar(Branch::Jump(next)) => next,
            Term::Scalar(Branch::Branch { condition, yes, no }) => {
                let (tag, variable) = *predicates.get(&condition.get())?;
                let taken = match tag {
                    Some(t) => t,
                    None if reaches.contains(&yes) != reaches.contains(&no) => {
                        reaches.contains(&yes)
                    }
                    None => return None,
                };
                if matches!(tag, Some(true))
                    && facts.predecessors(yes).ok()? == [at]
                    && (yes == first || facts.strictly_dominates(yes, first).ok()?)
                {
                    // Even a path from a different enum arm cannot enter this
                    // window without taking a successful test of its active tag.
                    required_tag = true;
                }
                if let Some((op, stop)) = variable {
                    if taken != (op == Op::U64Lt) || limit.replace(stop).is_some() {
                        return None;
                    }
                }
                if taken { yes } else { no }
            }
            _ => return None,
        };
    }
    if !required_tag {
        return None;
    }
    limit
}

impl RowRun {
    pub(in crate::native_artifact::program) fn derive(
        facts: &Facts<'_>,
        frames: &NativeBufferFrames,
        proof: &Proof,
        tail: &NativeTailLoop,
        window: &Window,
    ) -> Option<Self> {
        let prefix = &window.prefix;
        let [export] = prefix.exports.as_slice() else {
            return None;
        };
        let write = prefix.next as usize;
        let Operation::CellWrite {
            array,
            row,
            column,
            incoming,
        } = proof.action(write)?
        else {
            return None;
        };
        let (window_array, axes, fresh) = window.row_run_geometry();
        let storage = proof.arrays.get(*array)?;
        if incoming != export
            || prefix.kinds.get(incoming) != Some(&Kind::F64)
            || !storage.writable
            || storage.appends
            || storage.width != 8
            || *array != window_array
            || axes != [*row, *column]
            || row == column
            || fresh >= prefix.read_sites.len()
            || !proof.exits.is_empty()
            || proof.actions.iter().any(|(site, op)| {
                !matches!(
                    op,
                    Operation::Frame
                        | Operation::Aggregate
                        | Operation::ArrayCopy
                        | Operation::CellRead { .. }
                ) && !(*site == write && matches!(op, Operation::CellWrite { .. }))
            })
        {
            return None;
        }
        let Action::LibraryCall {
            operands,
            output: written,
            ..
        } = facts.plan().blocks()[write].action()
        else {
            return None;
        };
        let [matrix, value, wy, wx] = operands.as_ref() else {
            return None;
        };
        if value.get() != *incoming || wy.get() != *row || wx.get() != *column {
            return None;
        }
        // All reads must use the same logical value, in addition to having the
        // very same private shadow bank certified by the rectangular window.
        for &i in &prefix.read_sites {
            let Action::LibraryCall { operands, .. } = facts.plan().blocks()[i].action() else {
                return None;
            };
            if operands.first() != Some(matrix) {
                return None;
            }
        }
        let c = tail.carrier().get();
        let matrix_path = field(facts, c, matrix.get())?;
        let row_path = field(facts, c, *row)?;
        let column_path = field(facts, c, *column)?;
        let [Path::EnumPayload { ordinal }, _] = matrix_path else {
            return None;
        };
        if row_path == column_path
            || row_path.first() != matrix_path.first()
            || column_path.first() != matrix_path.first()
        {
            return None;
        }
        // The suffix must reconstruct the state before any old carrier can be
        // observed. The original-visit liveness query places loop and output
        // reads at their real source boundaries and checks reads before kills.
        if facts
            .old_value_has_future_reads(tail.carrier(), prefix.next)
            .ok()?
        {
            return None;
        }
        let after_write = successor(facts, write)?;
        let mut at = after_write;
        let mut seen = BTreeSet::new();
        let mut defs = BTreeMap::new();
        let mut increment = None;
        while at != tail.latch() {
            let i = at as usize;
            if !seen.insert(i) || seen.len() > 32 || !proof.sites.contains(&i) {
                return None;
            }
            let action = facts.plan().blocks()[i].action();
            let out = match action {
                Action::Scalar(Scalar::None) => None,
                Action::Scalar(Scalar::Copy { output, .. }) => Some(output),
                Action::Scalar(Scalar::Primitive {
                    op: Op::U64Add,
                    operands,
                    output,
                }) => {
                    let [x, y] = operands.as_ref() else {
                        return None;
                    };
                    let one = |id| {
                        facts.plan().constants().iter().any(|v| {
                            v.value().get() == id
                                && matches!(v.constant().data(), mech_core::ValueData::U64(1))
                        })
                    };
                    if !(x.get() == *column && one(y.get()) || y.get() == *column && one(x.get()))
                        || increment.replace(output.get()).is_some()
                    {
                        return None;
                    }
                    Some(output)
                }
                Action::LibraryCall { output, .. }
                    if matches!(
                        frames.action(i)?.operation(),
                        Frame::Pack { .. } | Frame::EnumPack { .. } | Frame::Copy { .. }
                    ) =>
                {
                    Some(output)
                }
                _ => return None,
            };
            if let Some(v) = out
                && (facts.old_value_has_future_reads(*v, prefix.next).ok()?
                    || defs.insert(v.get(), i).is_some())
            {
                return None;
            }
            at = successor(facts, i)?;
        }
        let carry = Carry {
            facts,
            frames,
            carrier: c,
            defs,
            old_matrix: matrix.get(),
            new_matrix: written.get(),
            column: *column,
            increment: increment?,
        };
        carry.unchanged_except_update(tail.next().get(), &mut Vec::new(), &mut 256)?;
        let stop = row_stop(
            facts,
            proof,
            tail,
            prefix,
            *ordinal,
            column_path,
            matrix_path,
            *column,
            prefix.next,
        )?;
        Some(Self {
            stop,
            column: *column,
            after_write,
            write,
            fresh,
        })
    }
}
