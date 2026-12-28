//! Rank already legal ordered reductions. These are estimates of target
//! work, never legality tests or resource charges. Shapes affect costs only.
//! Count vector arithmetic in instructions and traffic in 16-byte transfers.
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub(in crate::native_artifact::program) struct Estimate {
    pub outputs: u64,
    groups: u64,
    active_lanes: u64,
    issued_lanes: u64,
    live_vectors: u64,
    live_addresses: u64,
    spills: u64,
    vector_transfers: u64,
    loop_control: u64,
    dependent_adds: u64,
    instructions: u64,
    body_bytes: u64,
    working_set: u64,
    pub score: u64,
}

const ARM: bool = cfg!(target_arch = "aarch64");
const LOCAL_BYTES: u64 = 32 * 1024;
const LINE_BYTES: u64 = 64;

// Half of one performance core's nominal share of a 16 MiB four-core L2.
// Allow other clients, set conflicts and the rest of the working set room.
pub(in crate::native_artifact::program) const SHARED_PANEL_BYTES: u64 = 16 * 1024 * 1024 / 4 / 2;

/// A row tile reuses the right matrix across successive row groups. Bound
/// the active rows of that matrix, the corresponding left fragments and
/// the output and epilogue rows that are live alongside it.
pub(in crate::native_artifact::program) fn product_term_band(
    [rows, terms, columns]: [u64; 3],
    tile_rows: u64,
) -> Option<u64> {
    if !cfg!(all(target_arch = "aarch64", target_os = "macos")) || rows <= tile_rows {
        return None;
    }
    let live_rows = columns.checked_mul(tile_rows)?.checked_mul(2 * 8)?;
    let per_term = columns.checked_add(tile_rows)?.checked_mul(8)?;
    let depth = SHARED_PANEL_BYTES.checked_sub(live_rows)?.checked_div(per_term)?;
    let depth = depth / (LINE_BYTES / 8) * (LINE_BYTES / 8);
    (depth > 0 && terms > depth).then_some(depth)
}

impl Estimate {
    fn finish(&mut self) {
        // Reserve the ABI/platform, frame and counter registers. Price a
        // spilled live value at one store and reload per group. Peak live
        // vectors include the previous product's epilogue operands.
        let line = LINE_BYTES;
        let (vec, addr, issue, load) = if ARM {
            (32, 25, 4, 2)
        } else {
            (16, 12, 3, 1)
        };
        self.spills =
            self.live_vectors.saturating_sub(vec) + self.live_addresses.saturating_sub(addr);
        let traffic = self.vector_transfers + 2 * self.spills * self.groups;
        let mut cycles = (self.instructions + self.loop_control)
            .div_ceil(issue)
            .max(traffic.div_ceil(load))
            .max(self.dependent_adds * if ARM { 3 } else { 4 });
        // Locality is a conservative L1 working-set estimate. Code growth
        // charges first fetch even if a short invocation never amortizes it.
        if self.working_set > LOCAL_BYTES {
            cycles += traffic.div_ceil(line / 16);
        }
        self.score = cycles + self.body_bytes.div_ceil(line) * 4;
    }
}

/// Limit the distance between adjacent column panels when updating a
/// row-major matrix and contracting its transpose. At most one partial
/// sum per column crosses a band. The first and last panels need no
/// special padding, and a lone panel has no reuse to preserve.
pub(in crate::native_artifact::program) fn contraction_band(
    [rows, columns]: [usize; 2],
    updates: usize,
    packs: usize,
) -> Option<usize> {
    panel_band([rows, columns], packs, 2, updates + 1)
}

/// A row-dependent coefficient or accumulator contributes one F64 per
/// row. The panel traversal itself can touch one or more strided matrices.
pub(in crate::native_artifact::program) fn panel_band(
    [rows, columns]: [usize; 2],
    packs: usize,
    matrices: usize,
    streams: usize,
) -> Option<usize> {
    if columns <= packs * 2 {
        return None;
    }
    let bytes = packs as u64 * 16;
    // Charge the worst aligned footprint of each of the source and updated
    // rows. Only F64 alignment is guaranteed. Coefficient streams include
    // the contraction vector and one row factor per update.
    let lines = (bytes + LINE_BYTES - 8).div_ceil(LINE_BYTES);
    let streams = streams as u64;
    let per_row = matrices as u64 * lines * LINE_BYTES + 8 * streams;
    let reserved = streams * lines * LINE_BYTES;
    // A band ends on a row-pair boundary even if the last band is short.
    let limit = (LOCAL_BYTES.saturating_sub(reserved) / per_row) as usize & !1;
    (limit > 0 && rows > limit).then_some(limit)
}

// Sum floor(prefix / width) over 1..=end without iterating over the rows.
fn tiles(end: u64, width: u64) -> u64 {
    let q = end / width;
    q * q.saturating_sub(1) / 2 * width + (end % width + 1) * q
}

/// Upper bound only for arithmetic in the cost model. Physical extents and
/// all emitted loop bounds remain unchanged, including dynamic shapes.
pub(in crate::native_artifact::program) fn selected(
    shape: Option<[u64; 2]>,
    diagonal: bool,
    products: usize,
    bases: usize,
    pointwise: usize,
) -> [Estimate; 2] {
    // For an unknown layout, compare one fully occupied SIMD tile over
    // one cache line of terms. This guess never authorizes a load.
    let [rows, terms] = shape.unwrap_or([4, 8]).map(|n| n.min(u16::MAX.into()));
    let end = rows.saturating_sub(u64::from(!diagonal));
    let p = products as u64;
    let point = pointwise as u64;
    let results = end * (end + 1) / 2;
    let pairs = tiles(end, 2);
    let odd = results - 2 * pairs;
    [2, 4].map(|width| {
        let large = if width == 4 { tiles(end, 4) } else { 0 };
        let groups = large + (pairs - 2 * large) + odd;
        let loads = (groups + results) * p * terms.div_ceil(2);
        let chains = groups * p * terms;
        let lanes = width / 2;
        // Each product loop consumes a shared stream plus one row per
        // output. Two shuffles per output pair serialize its ordered adds.
        let mut cost = Estimate {
            outputs: width,
            groups,
            active_lanes: results * terms * p,
            issued_lanes: results * terms.div_ceil(2) * 2 * p,
            live_vectors: 1 + width + lanes * (p + 1) + point,
            live_addresses: width + 3 * bases as u64 + 8,
            spills: 0,
            vector_transfers: loads + 2 * (pairs + odd),
            loop_control: groups * (p * terms.div_ceil(2) * 4 + 4)
                + rows * if width == 4 { 2 } else { 1 },
            dependent_adds: chains,
            instructions: loads
                + (results + pairs * 2) * p * terms.div_ceil(2)
                + (point + 2) * (pairs + odd),
            body_bytes: 4 * (16 + width * point + (width - 1) * (p * 24 + 8)),
            working_set: (width + 1) * terms * 8,
            score: 0,
        };
        cost.finish();
        cost
    })
}

pub(in crate::native_artifact::program) fn group_width(costs: &[Estimate; 2]) -> u64 {
    if ARM && costs[1].score < costs[0].score {
        4
    } else {
        2
    }
}

/// Stream an independent column tile through the dot and its updates.
/// Every candidate has identical element work, with no materialized sums.
pub(in crate::native_artifact::program) fn streaming(rows: u64, columns: u64, stores: usize, mutation: bool) -> [Estimate; 3] {
    let [rows, columns] = [rows, columns].map(|n| n.min(u16::MAX.into()));
    [1, 2, 4].map(|packs| {
        let outputs = 2 * packs;
        let tile_count = columns / outputs;
        let groups = tile_count + (columns % outputs).div_ceil(2);
        let visits = rows * columns.div_ceil(2);
        let streams = rows * groups;
        let writes = stores as u64 * columns.div_ceil(2);
        let update = u64::from(mutation);
        let loads = visits * (1 + 2 * update) + streams * (1 + update) + writes;
        let mut cost = Estimate {
            outputs,
            groups,
            active_lanes: rows * columns,
            issued_lanes: 2 * visits,
            live_vectors: 3 + packs * (2 + 2 * update),
            live_addresses: 7 + stores as u64 + packs,
            spills: 0,
            vector_transfers: loads,
            loop_control: streams * (4 + 5 * update) + groups * 4,
            dependent_adds: streams,
            instructions: loads + visits * (2 + 6 * update),
            body_bytes: 4 * (12 + packs * (7 + 8 * update + stores as u64)),
            working_set: rows * (outputs + 1) * 8,
            score: 0,
        };
        cost.finish();
        cost
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contraction_bands_preserve_order_and_complete_row_pairs() {
        for updates in 1..=4 {
            for packs in 1..=6 {
                assert_eq!(contraction_band([4096, packs * 2], updates, packs), None);
                let limit = contraction_band([4096, packs * 2 + 1], updates, packs).unwrap();
                assert!(limit > 0 && limit.is_multiple_of(2));
                for rows in [limit - 1, limit, limit + 1, limit * 2, limit * 2 + 3] {
                    let band = contraction_band([rows, 37], updates, packs);
                    assert_eq!(band.is_some(), rows > limit);
                    let width = band.unwrap_or(rows);
                    let spans = (0..rows).step_by(width).map(|k| k..rows.min(k + width));
                    assert!(spans.clone().flatten().eq(0..rows));
                    assert!(rows % 2 != 0 || spans.into_iter().all(|s| s.len() % 2 == 0));
                }
            }
        }
    }
    #[test]
    fn counts_follow_prefixes_and_lane_occupancy() {
        for n in 0..57 {
            for w in [2, 4] {
                assert_eq!(tiles(n, w), (1..=n).map(|k| k / w).sum::<u64>());
            }
        }
        assert_eq!(group_width(&selected(Some([3, 71]), true, 1, 1, 1)), 2);
        let [pair, wide] = selected(Some([45, 63]), false, 1, 1, 3);
        assert!(wide.vector_transfers < pair.vector_transfers && wide.body_bytes > pair.body_bytes);
        let [pair, _, wide] = streaming(70, 101, 2, true);
        assert!(pair.score > wide.score && wide.live_vectors > pair.live_vectors);
        assert_eq!(wide.active_lanes, pair.active_lanes);
    }
}
