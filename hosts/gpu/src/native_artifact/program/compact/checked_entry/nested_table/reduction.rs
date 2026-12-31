//! Local work and checked arithmetic for a forward U8 sum.
use super::*;

const SUM: &str = "checked byte reduction requires the accumulator plus the guarded byte";
const ROW: &str = "checked byte reduction requires the original row on every backedge";

#[derive(Serialize)]
pub(super) struct Proof {
    tail: u32,
    parent: Option<u32>,
    pub(super) header: u32,
    backedge: [u32; 2],
    guard_branches: BTreeSet<u32>,
    row_lane: u32,
    cursor_lane: u32,
    accumulator_lane: u32,
    cursor_seed: u64,
    accumulator_seed: u64,
    exclusive_end: u64,
    read: u32,
    increment: u32,
    sum_upper_bound: u64,
    known_row_length: Option<u64>,
    sampled_from: Option<u32>,
    work: Work,
}

#[derive(Serialize)]
struct Work {
    active_visits: u64,
    maximum_reads: u64,
    all_active_visits_read: bool,
    increments: u64,
    terminal_visits: u64,
    terminal_reads: u64,
    total_visits: u64,
    maximum_active_body_sites: usize,
    terminal_body_sites: usize,
    parent_activations: Option<u64>,
    selected_machine_work: Option<u64>,
}

impl Proof {
    pub(super) fn interval(&self) -> Option<(u64, u64, u64)> {
        self.work.all_active_visits_read.then_some((
            self.cursor_seed,
            self.exclusive_end,
            self.accumulator_seed,
        ))
    }

    pub(super) fn sampled_from(&self) -> Option<u32> {
        self.sampled_from
    }

    pub(super) fn visits(&self) -> u64 {
        self.work.total_visits
    }
}

pub(super) fn candidate(shape: &Shape<'_, '_>, id: u32, tail: &Tail, reads: &[u32]) -> bool {
    if shape.kind(tail.result()) != Some(Kind::U64)
        || reads.len() != 1
        || !shape
            .rank_guard(id, tail)
            .is_some_and(|(_, end)| shape.u64(end).is_some())
        || !shape
            .pack(tail.seed(), tail.initialize())
            .is_some_and(|seed| seed.len() == 3)
    {
        return false;
    }
    let Action::LibraryCall { operands, .. } = shape.action(reads[0]) else {
        return false;
    };
    operands
        .first()
        .is_some_and(|&row| shape.lane(tail.carrier(), row).is_some())
}

pub(super) fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    read_sites: &[u32],
    samplers: &BTreeMap<u32, Decision>,
) -> Result<Proof, Missing> {
    let header = tail.header();
    let bad_rank = (header, PROGRESS);
    let bad_sum = (header, SUM);
    let paths = shape.tail_paths(id, tail, None)?;
    let (rank, end) = paths.rank;
    let cap = shape.u64(end).ok_or(bad_rank)?;
    let cursor_lane = shape.lane(tail.carrier(), rank).ok_or(bad_rank)?;
    let seed = shape.pack(tail.seed(), tail.initialize()).ok_or(bad_rank)?;
    let cursor_seed = shape.u64(seed[cursor_lane as usize]).ok_or(bad_rank)?;
    let visits = cap.saturating_sub(cursor_seed);
    let total_visits = visits.checked_add(1).ok_or(bad_rank)?;

    let [read_path, fallback_path] = &paths.active;
    let terminal = &paths.terminal;
    let accumulator = shape.resolve(terminal, tail.returned());
    let accumulator_lane = shape.lane(tail.carrier(), accumulator).ok_or(bad_sum)?;
    let accumulator_seed = shape.u64(seed[accumulator_lane as usize]).ok_or(bad_sum)?;
    let sum_upper_bound = visits
        .checked_mul(u64::from(u8::MAX))
        .and_then(|value| value.checked_add(accumulator_seed))
        .ok_or(bad_sum)?;

    let mut increment = None;
    let mut summands = Vec::with_capacity(2);
    let mut sum_paths = Vec::with_capacity(2);
    for path in &paths.active {
        let next = shape.path_pack(path, tail.next()).ok_or(bad_rank)?;
        let step = shape.resolve(path, next[cursor_lane as usize]);
        let (site, args) = shape.scalar_in(path, step, Op::U64Add).ok_or(bad_rank)?;
        if !shape.plus_one(args, rank)
            || terminal.contains(&site)
            || increment.replace(site).is_some_and(|old| old != site)
        {
            return Err((site, PROGRESS));
        }
        let sum = shape.resolve(path, next[accumulator_lane as usize]);
        let (site, &[left, right]) = shape.scalar_in(path, sum, Op::U64Add).ok_or(bad_sum)? else {
            return Err(bad_sum);
        };
        if terminal.contains(&site) {
            return Err((site, SUM));
        }
        let addend = if left == accumulator {
            right
        } else if right == accumulator {
            left
        } else {
            return Err((site, SUM));
        };
        summands.push(addend);
        sum_paths.push(shape.before(path, site).ok_or((site, SUM))?);
    }
    let (row, offset, read) = if let Some(test) = paths.read_test {
        shape.guarded_byte(
            sum_paths[0],
            sum_paths[1],
            test,
            summands[0],
            summands[1],
            bad_sum,
        )?
    } else {
        shape
            .byte_read(sum_paths[0], shape.resolve(sum_paths[0], summands[0]))
            .ok_or(bad_sum)?
    };
    let row_lane = shape.lane(tail.carrier(), row).ok_or((read, ROW))?;
    let read_at = |site: u32| {
        matches!(shape.action(site), Action::LibraryCall { template, .. }
        if template.primitive() == Primitive::MatrixScalarAccess)
    };
    if offset != rank
        || read_sites != [read]
        || !read_path
            .iter()
            .copied()
            .filter(|&site| read_at(site))
            .eq([read])
        || (paths.read_test.is_some() && fallback_path.iter().copied().any(read_at))
        || terminal.iter().copied().any(read_at)
        || [row_lane, cursor_lane, accumulator_lane]
            .into_iter()
            .collect::<BTreeSet<_>>()
            .len()
            != seed.len()
    {
        return Err((read, SUM));
    }
    if !shape.invariant_lane(tail, row_lane) || !shape.same_row(tail.carrier(), row_lane, row, read)
    {
        return Err((tail.latch(), ROW));
    }
    if !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output })
        if (*source, *output) == (tail.returned(), tail.result()))
    {
        return Err((tail.exit(), SUM));
    }
    let sampler = samplers.values().find_map(|decision| {
        let Decision::Certified(proof) = decision else {
            return None;
        };
        shape
            .seed_matches(tail, seed[row_lane as usize], proof.result, proof.exit)
            .then_some(proof)
    });
    let known_row_length = sampler.map(|proof| proof.initializer.yields);
    let all_active_visits_read = known_row_length.is_some_and(|length| cap <= length);
    if paths.read_test.is_none() && !all_active_visits_read {
        return Err((
            read,
            "direct U8 reduction requires the visited range inside a proven row",
        ));
    }
    Ok(Proof {
        tail: id,
        parent: tail.parent(),
        header,
        backedge: [tail.latch(), header],
        guard_branches: paths.branches,
        row_lane,
        cursor_lane,
        accumulator_lane,
        cursor_seed,
        accumulator_seed,
        exclusive_end: cap,
        read,
        increment: increment.ok_or(bad_rank)?,
        sum_upper_bound,
        known_row_length,
        sampled_from: sampler.map(|proof| proof.tail),
        work: Work {
            active_visits: visits,
            maximum_reads: visits,
            all_active_visits_read,
            increments: visits,
            terminal_visits: 1,
            terminal_reads: 0,
            total_visits,
            maximum_active_body_sites: read_path.len().max(fallback_path.len()),
            terminal_body_sites: terminal.len(),
            parent_activations: None,
            selected_machine_work: None,
        },
    })
}
