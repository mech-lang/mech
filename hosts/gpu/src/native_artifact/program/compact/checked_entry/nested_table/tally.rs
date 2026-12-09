//! Checked unit traversal over a bounded byte span and a private U32 histogram.
use super::shapes::paths;
use super::*;

const SPAN: &str = "checked byte tally requires a finite span at the call site";
const TABLE: &str = "checked byte tally requires matching in-range selectors in its private row";
const ACTIVE: &str =
    "checked byte tally must increment and carry the initialized row only on active visits";

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: u32,
    backedge: [u32; 2],
    pub(super) input: Value,
    pub(super) initializer: Initializer,
    span: u64,
    pub(super) write: u32,
    reads: [u32; 2],
    pub(super) visits: u64,
}

/// Bound the successful result of `value - base`, or the absolute value if
/// there is no base. Unknown arithmetic and missed definitions withdraw it.
fn bound(
    shape: &Shape<'_, '_>,
    value: Value,
    base: Option<Value>,
    at: u32,
    active: &mut BTreeSet<(u32, Option<u32>, u32)>,
) -> Option<u64> {
    let value = shape.packed_source(value, at);
    if Some(value) == base {
        return Some(0);
    }
    if base.is_none() {
        if let Some(n) = shape.u64(value) {
            return Some(n);
        }
        if let Some((_, cap, _)) = shape.clipped_limit(value, shape.scope(at), at) {
            return Some(cap);
        }
    }
    let key = (value.get(), base.map(Value::get), at);
    if !active.insert(key) {
        return None;
    }
    let result = (|| {
        let definitions = shape.facts.definition_sites(value.get()).ok()?;
        let sites = definitions
            .iter()
            .map(|d| d.site())
            .collect::<Option<Vec<_>>>()?;
        if sites.is_empty() || !shape.current_precedes(&sites, at, shape.scope(at)) {
            return None;
        }
        let mut maximum = 0;
        for site in sites {
            let value = match shape.action(site) {
                Action::Scalar(Scalar::Copy { source, output }) if *output == value => {
                    bound(shape, *source, base, site, active)?
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) if *output == value => {
                    let &[left, right] = operands.as_ref() else {
                        return None;
                    };
                    match op {
                        Op::U64Add => {
                            let left = bound(shape, left, base, site, active)?;
                            left.checked_add(bound(shape, right, None, site, active)?)?
                        }
                        Op::U64Sub if base.is_none() => {
                            bound(shape, left, Some(right), site, active)?
                        }
                        Op::U64Div if base.is_none() => bound(shape, left, None, site, active)?
                            .checked_div(shape.u64(right)?)?,
                        _ => return None,
                    }
                }
                _ => return None,
            };
            maximum = maximum.max(value);
        }
        Some(maximum)
    })();
    active.remove(&key);
    result
}

pub(super) fn candidate(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> bool {
    shape.rank_guard(id, tail).is_some()
        && admission::LayoutDomain::UnsignedRows.row(
            shape.plan().values()[tail.result().get() as usize]
                .definition()
                .body(),
        ) == Some(CompactPortKind::U32Row)
}

fn guarded_access(shape: &Shape<'_, '_>, read: u32, row: Value, at: Value) -> Option<Value> {
    let scope = shape.scope(read);
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as u32;
            if block.iteration() != scope || !shape.true_edge_precedes(site, read) {
                return None;
            }
            let (predicate, _, _) = shape.branch(site)?;
            let (cmp, &[offset, length]) = shape.primitive(predicate, Op::U64Lt)? else {
                return None;
            };
            let length_at = shape.site(length)?;
            let Action::LibraryCall {
                template, operands, ..
            } = shape.action(length_at)
            else {
                return None;
            };
            let &[source] = operands.as_ref() else {
                return None;
            };
            (template.primitive() == Primitive::SequenceLength
                && shape.packed_source(offset, cmp) == at
                && shape.packed_source(source, length_at) == row
                && shape.definition_precedes(length_at, cmp)
                && shape.definition_precedes(cmp, site))
            .then_some(predicate)
        })
}

pub(super) fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    write: u32,
) -> Result<Proof, Missing> {
    let header = tail.header();
    let bad = (header, SPAN);
    let (index, length) = shape.rank_guard(id, tail).ok_or(bad)?;
    shape.tail_geometry(id, tail).ok_or(bad)?;
    let seed = shape.pack(tail.seed(), tail.initialize()).ok_or(bad)?;
    let lane = |value| {
        shape
            .lane(tail.carrier(), value)
            .map(|n| n as usize)
            .ok_or(bad)
    };
    let index_lane = lane(index)?;
    let length_lane = lane(length)?;
    if seed.len() != 5 || shape.u64(seed[index_lane]) != Some(0) {
        return Err(bad);
    }
    let span = bound(
        shape,
        seed[length_lane],
        None,
        tail.initialize(),
        &mut BTreeSet::new(),
    )
    .filter(|&n| n <= u64::from(u32::MAX))
    .ok_or(bad)?;

    let Action::LibraryCall {
        operands,
        output: updated,
        ..
    } = shape.action(write)
    else {
        return Err((write, TABLE));
    };
    let &[row, frequency, selector] = operands.as_ref() else {
        return Err((write, TABLE));
    };
    let row_lane = lane(row)?;
    let initializer = shape.zero_initializer(seed[row_lane], tail, CompactPortKind::U32Row)?;
    let select = |v| {
        shape
            .primitive(v, Op::U64WrappingAdd)
            .or_else(|| shape.primitive(v, Op::U64Add))
    };
    let (selected_at, &[symbol, one]) = select(selector).ok_or((write, TABLE))? else {
        return Err((write, TABLE));
    };
    let (widen, &[byte]) = shape.primitive(symbol, Op::U8ToU64).ok_or((write, TABLE))? else {
        return Err((write, TABLE));
    };
    if initializer.yields < 256
        || shape.u64(one) != Some(1)
        || !shape.definition_precedes(widen, selected_at)
        || !shape.definition_precedes(selected_at, write)
    {
        return Err((write, TABLE));
    }
    let (increase, &[before, one]) = shape
        .primitive(frequency, Op::U32Add)
        .ok_or((write, ACTIVE))?
    else {
        return Err((write, ACTIVE));
    };
    if !shape.is_one_u32(one) || !shape.definition_precedes(increase, write) {
        return Err((write, ACTIVE));
    }

    let mut input_read = None;
    let mut row_read = None;
    let mut active_flag = None;
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as u32;
        if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
            continue;
        }
        if let Some((predicate, _, _)) = shape.branch(site)
            && shape
                .primitive(predicate, Op::U64Lt)
                .is_some_and(|(_, a)| a == [index, length])
        {
            active_flag = Some(predicate);
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            continue;
        };
        match template.primitive() {
            Primitive::SequenceLength | Primitive::CompositePack(_) => {}
            Primitive::MatrixIndexedReplace if site == write => {}
            Primitive::MatrixScalarAccess => {
                let &[source, selector] = operands.as_ref() else {
                    return Err((site, TABLE));
                };
                let source = shape.packed_source(source, site);
                let (ordinal_at, &[offset, one]) = select(selector).ok_or((site, TABLE))? else {
                    return Err((site, TABLE));
                };
                let offset = shape.packed_source(offset, ordinal_at);
                if shape.u64(one) != Some(1) || !shape.definition_precedes(ordinal_at, site) {
                    return Err((site, TABLE));
                }
                let guard = guarded_access(shape, site, source, offset).ok_or((site, TABLE))?;
                match shape.kind(*output) {
                    Some(Kind::U8) if input_read.is_none() => {
                        input_read = Some((site, source, offset, *output))
                    }
                    Some(Kind::U32) if row_read.is_none() && source == row && offset == symbol => {
                        row_read = Some((site, guard, *output))
                    }
                    _ => return Err((site, TABLE)),
                }
            }
            _ => return Err((site, ACTIVE)),
        }
    }
    let active = active_flag.ok_or((header, ACTIVE))?;
    let (input_at, input, offset, input_byte) = input_read.ok_or((header, TABLE))?;
    let (row_at, row_guard, row_count) = row_read.ok_or((header, TABLE))?;
    let input_lane = lane(input)?;
    let (sum, &[start, relative]) = shape.primitive(offset, Op::U64Add).ok_or(bad)? else {
        return Err(bad);
    };
    let start_lane = lane(start)?;
    if relative != index
        || !shape.definition_precedes(sum, input_at)
        || [index_lane, length_lane, row_lane, input_lane, start_lane]
            .into_iter()
            .collect::<BTreeSet<_>>()
            .len()
            != seed.len()
    {
        return Err(bad);
    }
    let loan = shape
        .borrowed_row(seed[input_lane], tail.initialize())
        .ok_or(bad)?;

    for path in paths(
        shape,
        id,
        tail,
        BTreeMap::from([(active.get(), false)]),
        tail.finish(),
        ACTIVE,
    )? {
        if path
            .iter()
            .any(|&site| [input_at, row_at, write].contains(&site))
            || shape.resolve(&path, tail.returned()) != row
        {
            return Err((tail.finish(), ACTIVE));
        }
    }
    for path in paths(
        shape,
        id,
        tail,
        BTreeMap::from([(active.get(), true), (row_guard.get(), true)]),
        tail.latch(),
        ACTIVE,
    )? {
        let next = shape
            .path_pack(&path, tail.next())
            .ok_or((tail.latch(), ACTIVE))?;
        if next.len() != seed.len()
            || shape.resolve(&path, next[row_lane]) != *updated
            || shape.resolve(&path, next[length_lane]) != length
            || shape.resolve(&path, next[input_lane]) != input
            || shape.resolve(&path, next[start_lane]) != start
            || !shape
                .scalar_in(&path, shape.resolve(&path, next[index_lane]), Op::U64Add)
                .is_some_and(|(_, args)| shape.plus_one(args, index))
            || !path.contains(&write)
            || !path.contains(&row_at)
        {
            return Err((tail.latch(), ACTIVE));
        }
        let before_widen = shape.before(&path, widen).ok_or((widen, TABLE))?;
        let selected = shape.resolve(before_widen, byte);
        let before_increment = shape.before(&path, increase).ok_or((increase, TABLE))?;
        if shape.resolve(before_increment, before) != row_count
            || (path.contains(&input_at) && selected != input_byte)
            || (!path.contains(&input_at) && !shape.is_zero_u8(selected))
        {
            return Err((increase, TABLE));
        }
    }
    Ok(Proof {
        header,
        backedge: [tail.latch(), header],
        input: loan,
        initializer,
        span,
        write,
        reads: [input_at, row_at],
        visits: span + 1,
    })
}
