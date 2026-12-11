//! A four-way literal gap. The ordered cursor makes the difference
//! exact. A pair can flush as one accumulator, or as two successive
//! accumulators carrying the same prefix. Check every joined frame.
use super::super::{Action, Branch, Loop, Scalar, Term, repeat_scan};
use super::{
    Accumulation, Op, Primitive, Serialize, Shape, Site, Tail, Value, accumulation, binary,
    header_runs::{self, precode::writer::state_frame},
    operation, scalar,
    split::Split,
};

#[derive(Serialize)]
pub(in super::super) struct Pair {
    pub(in super::super) appends: [Site; 3],
    pub(in super::super) input: [Site; 2],
    pub(in super::super) codes: [Site; 2],
    pub(in super::super) excluded: Site,
}

fn branch(
    shape: &Shape<'_, '_>,
    id: u32,
    delta: Value,
    at: Site,
    expected: u64,
) -> Option<[Site; 2]> {
    let Term::Scalar(Branch::LiteralBranch {
        left,
        right,
        yes,
        no,
    }) = shape.term(at)
    else {
        return None;
    };
    if left != delta
        || shape.u64(right)? != expected
        || yes == no
        || shape.scope(at) != Some(id)
        || !shape.definition_precedes(shape.site(delta)?, at)
    {
        return None;
    }
    for target in [yes, no] {
        if shape.scope(target) != Some(id)
            || shape.is_backedge(at, target)
            || shape.facts.predecessors(target).ok() != Some(&[at])
        {
            return None;
        }
    }
    Some([yes, no])
}

fn prior(a: &Accumulation) -> [Value; 3] {
    [a.prefix, a.bits, a.count]
}

pub(in super::super) fn gap(
    shape: &Shape<'_, '_>,
    id: u32,
    token: &Tail,
    input: Value,
    words: Value,
    end: Value,
) -> Option<(u32, Value, Split)> {
    let next = shape.pack(token.next(), token.latch())?;
    let [prefix, bits, count] = next[..3].try_into().ok()?;
    let result = state_frame(shape, [prefix, bits, count])?;
    let frontier = shape.site(prefix)?;
    let definitions = shape.facts.definition_sites(result.get()).ok()?;
    if definitions.len() != 4 {
        return None;
    }
    let sites = definitions
        .iter()
        .map(|x| x.site())
        .collect::<Option<Vec<_>>>()?;
    if !shape.current_precedes(&sites, frontier, Some(id)) {
        return None;
    }
    let (run, child, position, delta, initial) = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .find_map(|(i, cycle)| {
            let Loop::Tail(child) = cycle else {
                return None;
            };
            if child.parent() != Some(id) {
                return None;
            }
            let init = child.initialize();
            let &[a, b, c, source, from, to, book] = shape.pack(child.seed(), init)? else {
                return None;
            };
            if [source, book] != [input, words]
                || [a, b, c, from]
                    .into_iter()
                    .zip([0, 1, 2, 6])
                    .any(|(v, lane)| shape.lane(token.carrier(), v) != Some(lane))
            {
                return None;
            }
            let [old, gap] = binary(shape, to, Op::U64WrappingAdd, init)?;
            if old != from || binary(shape, gap, Op::U64WrappingSub, init)? != [end, from] {
                return None;
            }
            Some((i as u32, child, from, gap, [a, b, c]))
        })?;
    let [zero, one, two, other] =
        shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(i, block)| {
                if block.iteration() != Some(id) {
                    return None;
                }
                let [a, next] = branch(shape, id, delta, i as Site, 0)?;
                let [b, next] = branch(shape, id, delta, next, 1)?;
                let [c, d] = branch(shape, id, delta, next, 2)?;
                Some([a, b, c, d])
            })?;
    let on = |edge, site| shape.current_precedes(&[edge], site, Some(id));
    let frame = |edge| {
        let mut alternatives = sites.iter().filter_map(|&site| {
            let Action::Scalar(Scalar::Copy { source, output }) = shape.action(site) else {
                return None;
            };
            (*output == result && on(edge, site)).then_some((*source, site))
        });
        let arm = alternatives.next()?;
        alternatives.next().is_none().then_some(arm)
    };
    let write = |edge, (state, at)| {
        shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(i, block)| {
                let site = i as Site;
                if block.iteration() != Some(id) {
                    return None;
                }
                operation::<3>(shape, site, Primitive::SequenceAppendLeBytes)?;
                let effect = accumulation(shape, id, site, state, at)?;
                on(edge, site).then_some((site, effect))
            })
    };
    let (empty_append, idle) = write(zero, frame(zero)?)?;
    let (single_append, single) = write(one, frame(one)?)?;
    let (run_frame, run_use) = frame(other)?;
    let (run_append, long) = write(other, (run_frame, run_use))?;
    if prior(&idle) != initial
        || prior(&single) != initial
        || !on(other, child.initialize())
        || state_frame(shape, prior(&long))? != child.result()
        || !shape.definition_precedes(child.exit(), run_append)
        || [idle.code, idle.width] != [long.code, long.width]
    {
        return None;
    }
    let (pair, at) = frame(two)?;
    let [(both, used), (second, done)] =
        header_runs::branches(shape, id).find_map(|(edge, test)| {
            let [_, ceiling] = binary(shape, test, Op::U64Le, edge)?;
            if shape.u64(ceiling)? != 63 || !on(two, edge) {
                return None;
            }
            Some(shape.values_selected_by(pair, test, at)?.1)
        })?;
    let (joint, combined) = write(two, (both, used))?;
    let (last, finish) = write(two, (second, done))?;
    let saved = state_frame(shape, prior(&finish))?;
    let (first, head) = write(two, (saved, shape.site(finish.prefix)?))?;
    let start = state_frame(shape, prior(&head))?;
    if prior(&combined) != initial
        || shape.pack(start, shape.site(head.prefix)?)? != initial
        || [finish.code, finish.width] != [long.code, long.width]
    {
        return None;
    }
    let mut reads = [None; 3];
    let mut excluded = None;
    for (i, block) in shape.plan().blocks().iter().enumerate() {
        let site = i as Site;
        if block.iteration() != Some(id) {
            continue;
        }
        let Some(([book, selector], _)) = operation(shape, site, Primitive::MatrixScalarAccess)
        else {
            continue;
        };
        if book != words || !(on(one, site) || on(two, site)) {
            continue;
        }
        let [symbol, unit] = binary(shape, selector, Op::U64WrappingAdd, site)?;
        let &[byte] = scalar(shape, symbol, Op::U8ToU64, site)? else {
            return None;
        };
        let (read, [row, index]) =
            super::operation_value(shape, byte, Primitive::MatrixScalarAccess, site)?;
        if row != input || shape.u64(unit)? != 1 {
            return None;
        }
        let offset = repeat_scan::offset(shape, index, position, read)?;
        let entry = if on(one, site) && on(one, read) && offset == 1 {
            0
        } else if on(two, site) && on(two, read) && (1..=2).contains(&offset) {
            offset as usize
        } else {
            let edge = header_runs::branches(shape, id).find_map(|(edge, predicate)| {
                let [a, b] = binary(shape, predicate, Op::U64Ge, edge)?;
                (shape.u64(a)? < shape.u64(b)?
                    && shape.true_edge_precedes(edge, read)
                    && shape.true_edge_precedes(edge, site))
                .then_some(edge)
            })?;
            if excluded.replace(edge).is_some() {
                return None;
            }
            continue;
        };
        if reads[entry].replace((read, site)).is_some() {
            return None;
        }
    }
    let [Some((input_read, code_read)), Some((a, b)), Some((c, d))] = reads else {
        return None;
    };
    let pair = Pair {
        appends: [joint, first, last],
        input: [a, c],
        codes: [b, d],
        excluded: excluded?,
    };
    Some((
        run,
        position,
        Split {
            input_read,
            code_read,
            single_append,
            empty_append,
            run_append,
            run_frame,
            run_use,
            result,
            pair: Some(pair),
        },
    ))
}
