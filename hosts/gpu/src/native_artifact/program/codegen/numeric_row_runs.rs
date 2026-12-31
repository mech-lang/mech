//! Prove that a private point update re-enters the same source arm up to an
//! exclusive column limit. Only the source matrix and column may change.
use super::{successor, windows::Window};
#[path = "numeric_conditional_folds.rs"]
pub(in crate::native_artifact::program) mod conditional_folds;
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
    pub pair: Option<RowPair>,
}

pub(in crate::native_artifact::program) struct RowPair {
    pub row: u32,
    pub stop: u32,
    pub restart: u32,
    pub lag: i32,
}

#[derive(Clone, Copy)]
struct Limit {
    stop: u32,
    exit: u32,
}

struct RowRoute {
    columns: Limit,
    rows: Option<Limit>,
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
    replacements: [(u32, u32); 2],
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
        if let Some(&(old, _)) = self.replacements.iter().find(|&&(_, new)| id == new) {
            return (field(self.facts, self.carrier, old)? == path.as_slice()).then_some(());
        }
        let Some(&site) = self.defs.get(&id) else {
            let p = field(self.facts, self.carrier, id)?;
            if p != path.as_slice() {
                return None;
            }
            for &(old, _) in &self.replacements {
                if p == field(self.facts, self.carrier, old)? {
                    return None;
                }
            }
            return Some(());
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
    first: u32,
    float_captures: impl Iterator<Item = u32>,
    ordinal: u32,
    column_path: &[Path],
    matrix_path: &[Path],
    restored_column: Option<u32>,
    write: u32,
    minimum_column: Option<u64>,
    inclusive: bool,
    row_axis: Option<(u32, &[Path])>,
) -> Option<RowRoute> {
    let (before_limit, after_limit) = if inclusive {
        (Op::U64Le, Op::U64Gt)
    } else {
        (Op::U64Lt, Op::U64Ge)
    };
    let carrier = tail.carrier().get();
    let row_path = |p: &[Path]| row_axis.is_some_and(|(_, path)| p == path);
    let axis = |path: &[Path]| {
        if path == column_path {
            Some(0)
        } else {
            row_path(path).then_some(1)
        }
    };
    let stable = |v| {
        external(facts, v)
            || field(facts, carrier, v).is_some_and(|p| {
                p != column_path
                    && !row_path(p)
                    && p != matrix_path
                    && p.first() == Some(&Path::EnumPayload { ordinal })
            })
    };
    if !float_captures.into_iter().all(stable) {
        return None;
    }
    // Reverse slice stops at the header: other arms can reach the window on a
    // later iteration but those paths must cross the latch before doing so.
    if !facts.strictly_dominates(tail.header(), first).ok()? {
        return None;
    }
    let mut reaches = BTreeSet::new();
    let mut todo = vec![first];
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
    let mut tag_predicates = BTreeSet::new();
    let mut required_tag = false;
    let mut limits = [None; 2];
    while at != first {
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
                tag_predicates.insert(output.get());
            }
            Action::Structural { output, .. }
                if field(facts, carrier, output.get())?.first()
                    == Some(&Path::EnumPayload { ordinal }) =>
            {
                let p = field(facts, carrier, output.get())?;
                // Earlier guards can bind changing coordinates to additional
                // SSA names. The fast path only republishes the writer's coordinates.
                if (p == column_path || p == matrix_path || row_path(p))
                    && Some(output.get()) != restored_column
                    && !row_axis.is_some_and(|(row, _)| row == output.get())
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
                // Normalize presentation only. A stable bound on the left
                // still establishes the same strict or inclusive endpoint.
                let (changing, bound, cmp) = if stable(a) && !stable(b) {
                    let reversed = match *op {
                        Op::U64Le => Op::U64Ge,
                        Op::U64Lt => Op::U64Gt,
                        Op::U64Ge => Op::U64Le,
                        Op::U64Gt => Op::U64Lt,
                        other => other,
                    };
                    (b, a, reversed)
                } else {
                    (a, b, *op)
                };
                if stable(a) && stable(b) {
                    predicates.insert(output.get(), (None, None));
                } else if let Some(axis) = field(facts, carrier, changing).and_then(axis)
                    && stable(bound)
                    && (cmp == before_limit || cmp == after_limit)
                {
                    predicates.insert(output.get(), (None, Some((axis, cmp, bound))));
                } else {
                    // The folded row arm repeats only above its source
                    // lower-edge test (for example an empty prefix at one).
                    let minimum = minimum_column?;
                    let literal =
                        |value| {
                            facts.plan().constants().iter().find_map(|c| {
                                match c.constant().data() {
                                    mech_core::ValueData::U64(n) if c.value().get() == value => {
                                        Some(*n)
                                    }
                                    _ => None,
                                }
                            })
                        };
                    let changing = |value| field(facts, carrier, value) == Some(column_path);
                    let below = |value| literal(value).is_some_and(|n| n < minimum);
                    if !matches!(op, Op::U64Eq | Op::U64Ne)
                        || !(changing(a) && below(b) || changing(b) && below(a))
                    {
                        return None;
                    }
                    predicates.insert(output.get(), (Some(*op == Op::U64Ne), None));
                }
            }
            _ => return None,
        }
        at = match block.terminator() {
            Term::TailHeader { body, .. } if at == tail.header() => body,
            Term::Scalar(Branch::Jump(next)) => next,
            Term::Scalar(branch @ (Branch::Branch { .. } | Branch::LiteralBranch { .. })) => {
                let (condition, expected, yes, no) = match branch {
                    Branch::Branch { condition, yes, no } => (condition, true, yes, no),
                    Branch::LiteralBranch {
                        left,
                        right,
                        yes,
                        no,
                    } if minimum_column.is_some() => {
                        let literal = facts
                            .plan()
                            .constants()
                            .iter()
                            .find(|c| c.value() == right)?;
                        let mech_core::ValueData::Bool(expected) = literal.constant().data() else {
                            return None;
                        };
                        (left, *expected, yes, no)
                    }
                    _ => return None,
                };
                let (known, variable) = *predicates.get(&condition.get())?;
                let taken = match known {
                    Some(t) => t == expected,
                    None if reaches.contains(&yes) != reaches.contains(&no) => {
                        reaches.contains(&yes)
                    }
                    None => return None,
                };
                let chosen = if taken { yes } else { no };
                if !reaches.contains(&chosen) {
                    return None;
                }
                if tag_predicates.contains(&condition.get())
                    && known == Some(true)
                    && facts.predecessors(chosen).ok()? == [at]
                    && (chosen == first || facts.strictly_dominates(chosen, first).ok()?)
                {
                    // Even a path from a different enum arm cannot enter this
                    // window without taking a successful test of its active tag.
                    required_tag = true;
                }
                if let Some((axis, op, stop)) = variable {
                    let exit = if taken { no } else { yes };
                    if (taken == expected) != (op == before_limit)
                        || limits[axis].replace(Limit { stop, exit }).is_some()
                    {
                        return None;
                    }
                }
                chosen
            }
            _ => return None,
        };
    }
    if !required_tag {
        return None;
    }
    let [columns, rows] = limits;
    Some(RowRoute {
        columns: columns?,
        rows,
    })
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
        let after_write = carry_cell_step(
            facts,
            frames,
            proof,
            tail,
            write,
            matrix.get(),
            written.get(),
            *column,
        )?;
        let route = |row_axis| {
            row_stop(
                facts,
                proof,
                tail,
                u32::try_from(prefix.first).ok()?,
                prefix
                    .inputs
                    .iter()
                    .filter_map(|(&id, &kind)| (kind == Kind::F64).then_some(id)),
                *ordinal,
                column_path,
                matrix_path,
                Some(*column),
                prefix.next,
                None,
                false,
                row_axis,
            )
        };
        let stop = route(None)?.columns.stop;
        let pair = (|| {
            let lag = window.adjacent_row_lag()?;
            let route = route(Some((*row, row_path)))?;
            let stop = route.rows?.stop;
            let restart = prove_row_advance(
                facts,
                frames,
                proof,
                tail,
                write,
                route.columns.exit,
                *row,
                *column,
            )?;
            Some(RowPair {
                row: *row,
                stop,
                restart,
                lag,
            })
        })();
        Some(Self {
            stop,
            column: *column,
            after_write,
            write,
            fresh,
            pair,
        })
    }
}

/// The column limit's other edge must only advance the row and restore a
/// stable starting column. All other carrier fields must be reconstructed
/// unchanged before the common latch.
fn prove_row_advance(
    facts: &Facts<'_>,
    frames: &NativeBufferFrames,
    proof: &Proof,
    tail: &NativeTailLoop,
    write: usize,
    mut at: u32,
    row: u32,
    column: u32,
) -> Option<u32> {
    let carrier = tail.carrier().get();
    let row_path = field(facts, carrier, row)?;
    let mut defs = BTreeMap::new();
    let mut restarts = BTreeSet::new();
    let mut next_row = None;
    let mut seen = BTreeSet::new();
    while at != tail.latch() {
        let site = at as usize;
        if !seen.insert(site) || seen.len() > 32 || !proof.sites.contains(&site) {
            return None;
        }
        let output = match facts.plan().blocks().get(site)?.action() {
            Action::Scalar(Scalar::None) => None,
            Action::Scalar(Scalar::Copy { output, .. }) => Some(*output),
            Action::Structural { output, .. } if field(facts, carrier, output.get()).is_some() => {
                Some(*output)
            }
            Action::Scalar(Scalar::Primitive {
                op: Op::U64Add,
                operands,
                output,
            }) => {
                let [left, right] = operands.as_ref() else {
                    return None;
                };
                let is_row = |id| field(facts, carrier, id) == Some(row_path);
                let one = |id| {
                    facts.plan().constants().iter().any(|c| {
                        c.value().get() == id
                            && matches!(c.constant().data(), mech_core::ValueData::U64(1))
                    })
                };
                if !(is_row(left.get()) && one(right.get())
                    || is_row(right.get()) && one(left.get()))
                    || next_row.replace(output.get()).is_some()
                {
                    return None;
                }
                Some(*output)
            }
            Action::LibraryCall {
                operands, output, ..
            } => {
                match frames.action(site)?.operation() {
                    Frame::Pack { .. } => restarts.extend(
                        operands
                            .iter()
                            .copied()
                            .filter(|v| {
                                external(facts, v.get())
                                    && facts.plan().values()[v.get() as usize].scalar_kind()
                                        == Some(Kind::U64)
                            })
                            .map(|v| v.get()),
                    ),
                    Frame::EnumPack { .. } | Frame::Copy { .. } => {}
                    _ => return None,
                }
                Some(*output)
            }
            _ => return None,
        };
        if let Some(output) = output {
            if facts
                .old_value_has_future_reads(output, write as u32)
                .ok()?
            {
                return None;
            }
            // Direct projections are resolved by Carry's field query.
            if field(facts, carrier, output.get()).is_none()
                && defs.insert(output.get(), site).is_some()
            {
                return None;
            }
        }
        at = successor(facts, site)?;
    }
    let next_row = next_row?;
    let mut carry = Carry {
        facts,
        frames,
        carrier,
        defs,
        replacements: [(row, next_row), (column, column)],
    };
    restarts.into_iter().find(|&restart| {
        carry.replacements[1].1 = restart;
        carry
            .unchanged_except_update(tail.next().get(), &mut Vec::new(), &mut 256)
            .is_some()
    })
}

fn carry_cell_step(
    facts: &Facts<'_>,
    frames: &NativeBufferFrames,
    proof: &Proof,
    tail: &NativeTailLoop,
    write: usize,
    matrix: u32,
    written: u32,
    column: u32,
) -> Option<u32> {
    let c = tail.carrier().get();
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
                if !(x.get() == column && one(y.get()) || y.get() == column && one(x.get()))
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
            && (facts.old_value_has_future_reads(*v, write as u32).ok()?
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
        replacements: [(matrix, written), (column, increment?)],
    };
    carry.unchanged_except_update(tail.next().get(), &mut Vec::new(), &mut 256)?;
    Some(after_write)
}

/// Prove the writer's next-state constructor and the guards needed to
/// take this same prefix arm again when its column advances by one.
pub(in crate::native_artifact::program::codegen) fn proved_folded_row(
    facts: &Facts<'_>,
    frames: &NativeBufferFrames,
    proof: &Proof,
    tail: &NativeTailLoop,
    entry: usize,
    write: usize,
    minimum_column: u64,
) -> Option<u32> {
    let Operation::CellWrite { row, column, .. } = proof.action(write)? else {
        return None;
    };
    let Action::LibraryCall {
        operands,
        output: written,
        ..
    } = facts.plan().blocks().get(write)?.action()
    else {
        return None;
    };
    let [matrix, _, y, x] = operands.as_ref() else {
        return None;
    };
    if (y.get(), x.get()) != (*row, *column) {
        return None;
    }
    let carrier = tail.carrier().get();
    let matrix_path = field(facts, carrier, matrix.get())?;
    let row_path = field(facts, carrier, *row)?;
    let column_path = field(facts, carrier, *column)?;
    let [Path::EnumPayload { ordinal }, _] = matrix_path else {
        return None;
    };
    if row_path == column_path
        || row_path.first() != matrix_path.first()
        || column_path.first() != matrix_path.first()
        || facts
            .old_value_has_future_reads(tail.carrier(), write as u32)
            .ok()?
    {
        return None;
    }
    carry_cell_step(
        facts,
        frames,
        proof,
        tail,
        write,
        matrix.get(),
        written.get(),
        *column,
    )?;
    let stop = row_stop(
        facts,
        proof,
        tail,
        u32::try_from(entry).ok()?,
        std::iter::empty(),
        *ordinal,
        column_path,
        matrix_path,
        Some(*column),
        write as u32,
        Some(minimum_column),
        false,
        None,
    )?
    .columns
    .stop;
    // A separate projection of the stationary row has the same value.
    (field(facts, carrier, stop)? == row_path).then_some(*row)
}

/// The indexed vector writer advances the selected row by one under the
/// source's inclusive bound. No other carrier field changes on repetition.
pub(in crate::native_artifact::program::codegen) fn proved_solve_step(
    facts: &Facts<'_>,
    frames: &NativeBufferFrames,
    proof: &Proof,
    tail: &NativeTailLoop,
    entry: usize,
    write: usize,
) -> Option<u32> {
    let Operation::Write { index: row, .. } = proof.action(write)? else {
        return None;
    };
    let Action::LibraryCall {
        operands,
        output: written,
        ..
    } = facts.plan().blocks().get(write)?.action()
    else {
        return None;
    };
    let [matrix, _, index] = operands.as_ref() else {
        return None;
    };
    if index.get() != *row
        || facts
            .old_value_has_future_reads(tail.carrier(), write as u32)
            .ok()?
    {
        return None;
    }
    let carrier = tail.carrier().get();
    let matrix_path = field(facts, carrier, matrix.get())?;
    let row_path = field(facts, carrier, *row)?;
    let [Path::EnumPayload { ordinal }, _] = matrix_path else {
        return None;
    };
    if row_path == matrix_path || row_path.first() != matrix_path.first() {
        return None;
    }
    carry_cell_step(
        facts,
        frames,
        proof,
        tail,
        write,
        matrix.get(),
        written.get(),
        *row,
    )?;
    row_stop(
        facts,
        proof,
        tail,
        u32::try_from(entry).ok()?,
        std::iter::empty(),
        *ordinal,
        row_path,
        matrix_path,
        Some(*row),
        write as u32,
        Some(2),
        true,
        None,
    )
    .map(|route| route.columns.stop)
}
