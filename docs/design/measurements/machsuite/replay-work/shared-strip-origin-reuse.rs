//! Reuse packed input rows across complete window updates.
use super::{Bank, Cell, Expression, Extent, Index, Window};
use cranelift_codegen::ir::{
    BlockArg, ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use std::collections::BTreeMap;

struct Strip {
    input: u32,
    center: i64,
    groups: usize,
    // The first lane relative to the beginning of the preceding row.
    starts: Vec<Option<usize>>,
}

impl Strip {
    fn plan(width: u64, input: u32, center: i64, reads: &[Option<(u32, i64)>]) -> Option<Self> {
        let groups = usize::try_from(width / 8).ok()?;
        // Allow three adjacent rows and nearby taps to use at most twenty
        // SIMD registers. Leave the remainder for masks and intermediate sums.
        if groups == 0 || !width.is_multiple_of(8) || groups > 20 / 3 {
            return None;
        }
        let stride = width as i64;
        center.checked_add(2 * stride - 8)?;
        center.checked_sub(stride)?;
        let starts: Vec<_> = reads
            .iter()
            .map(|&read| {
                let (key, at) = read?;
                let shift = at.checked_sub(center)?;
                (key == input && (-stride..=stride).contains(&shift))
                    .then(|| (shift + stride) as usize)
            })
            .collect();
        let n = width as usize;
        // Each staged row must already be an admitted full-vector load.
        // No halo beyond those rows is touched. A shifted vector can span
        // two staged registers, including at the ends of the current row.
        if ![0, n, 2 * n].iter().all(|&at| starts.contains(&Some(at)))
            || 3 * groups
                + reads
                    .iter()
                    .zip(&starts)
                    .filter(|(r, s)| r.is_some() && s.is_none())
                    .count()
                > 20
        {
            return None;
        }
        Some(Self {
            input,
            center,
            groups,
            starts,
        })
    }

    // A single-vector row needs only one arriving vector. Collect the
    // other uncached taps of the same input when all their displacements
    // fit the scaled unsigned offset of an AArch64 vector load.
    fn shared_origin(&self, reads: &[Option<(u32, i64)>]) -> Option<(i64, Vec<(usize, i64)>)> {
        if self.groups != 1 {
            return None;
        }
        let extra = reads
            .iter()
            .zip(&self.starts)
            .enumerate()
            .filter_map(|(i, (read, start))| {
                let (key, delta) = (*read)?;
                (key == self.input && start.is_none()).then_some((i, delta))
            })
            .collect::<Vec<_>>();
        if extra.is_empty() {
            return None;
        }
        let arriving = self.center.checked_add(8)?;
        let first = extra.iter().map(|&(_, d)| d).fold(arriving, i64::min);
        for delta in std::iter::once(arriving).chain(extra.iter().map(|&(_, d)| d)) {
            let cells = delta.checked_sub(first)?;
            if cells % 8 != 0 || cells / 8 > 4095 {
                return None;
            }
        }
        Some((first, extra))
    }

    fn read_row(
        &self,
        bank: &Bank<'_>,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        row: i64,
    ) -> Vec<Value> {
        let mut origins = BTreeMap::new();
        (0..self.groups)
            .map(|i| {
                let offset = self.center + (row * self.groups as i64 + i as i64) * 8;
                bank.narrow(
                    b,
                    self.input,
                    Index::Offset(offset),
                    at,
                    false,
                    &mut origins,
                )
            })
            .collect()
    }

    fn extract(b: &mut FunctionBuilder<'_>, vectors: &[Value], first: usize) -> Value {
        let index = first / 8;
        let bytes = (first % 8) * 2;
        if bytes == 0 {
            return vectors[index];
        }
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let a = b.ins().bitcast(types::I8X16, flags, vectors[index]);
        let c = b.ins().bitcast(types::I8X16, flags, vectors[index + 1]);
        let mask = std::array::from_fn::<_, 16, _>(|i| (bytes + i) as u8);
        let mask = b.func.dfg.immediates.push(ConstantData::from(&mask[..]));
        let value = b.ins().shuffle(a, c, mask);
        b.ins().bitcast(types::I16X8, flags, value)
    }
}

// Find two independently replaceable weights in a sum of products.
// On the border the result must be exactly the requested input cell.
// Selecting 1 for its factor and 0 for the other suffices, including
// when the second product also reads the first factor.
fn identity_weights(
    expr: &Expression,
    edge: usize,
    is_weight: impl Fn(usize) -> bool,
) -> Option<[usize; 2]> {
    let Cell::Add(left, right) = expr.cells[expr.result] else {
        return None;
    };
    let product = |index: usize| match expr.cells[index] {
        Cell::Mul(x, y) => Some([x, y]),
        _ => None,
    };
    let a = product(left)?;
    let b = product(right)?;
    for ([x, y], other) in [(a, b), (b, a)] {
        for (value, one) in [(x, y), (y, x)] {
            if value == edge
                && is_weight(one)
                && let Some(zero) = other.into_iter().find(|&k| k != one && is_weight(k))
            {
                return Some([one, zero]);
            }
        }
    }
    None
}

impl Bank<'_> {
    // Only replace scanned input broadcasts. Both 0 and 1 are inside
    // their proved range. Literal constants retain their exact bounds.
    fn border_weights(
        &self,
        b: &mut FunctionBuilder<'_>,
        edge: usize,
        first: u64,
        valid: &std::ops::Range<u64>,
    ) -> Option<[(usize, Value); 2]> {
        // Specialize a single border. Interior vectors need no mask,
        // and a vector spanning both borders keeps the compact blend.
        if valid.contains(&first) == valid.contains(&(first + 7)) {
            return None;
        }
        let [one, zero] = identity_weights(self.expression, edge, |k| {
            matches!(self.expression.cells[k], Cell::Load(_, Index::Literal(_)))
        })?;
        let bytes = (first..first + 8)
            .flat_map(|column| {
                if valid.contains(&column) {
                    [0xff; 2]
                } else {
                    [0; 2]
                }
            })
            .collect::<Vec<u8>>();
        let mask = b.func.dfg.constants.insert(ConstantData::from(bytes));
        let mask = b.ins().vconst(types::I16X8, mask);
        let unit = b.ins().iconst(types::I16, 1);
        let unit = b.ins().splat(types::I16X8, unit);
        let center = b.ins().bitselect(mask, self.invariants[one]?, unit);
        let others = b.ins().band(mask, self.invariants[zero]?);
        Some([(one, center), (zero, others)])
    }

    pub(super) fn carried_rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        window: &Window,
        rows: &Extent,
        start: Value,
    ) -> Option<Value> {
        let full = self.halfword_sums?.full_row.as_ref()?;
        let columns = &window.axes[0];
        let height = rows.valid.end - rows.valid.start;
        if rows.stride != columns.size || height < 3 {
            return None;
        }
        let Cell::Load(source, Index::Offset(delta)) = self.edge else {
            return None;
        };
        let offsets = self
            .expression
            .cells
            .iter()
            .map(|cell| match *cell {
                Cell::Load(input, Index::Offset(offset)) => Some((input.get(), offset)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let strip = Strip::plan(columns.size, source.get(), delta, &offsets)?;
        // The complete row is emitted straight-line, unlike a long interior.
        // Limit duplication and keep space for the invariant coefficients.
        if self.expression.cells.len() * strip.groups > 128
            || 3 * strip.groups + self.invariants.iter().flatten().count() > 20
        {
            return None;
        }
        // Select border coefficients once, before the row loop. All
        // other expressions retain the checked result blend.
        let weights = (0..strip.groups)
            .map(|group| self.border_weights(b, full.edge_cell, (group * 8) as u64, &columns.valid))
            .collect::<Vec<_>>();
        let width = columns.size as i64;
        // The first two rows are taps of the first output. A later load
        // has only moved earlier, before more private output stores.
        let shared = if cfg!(target_arch = "aarch64") {
            strip.shared_origin(&offsets).and_then(|(first, taps)| {
                let &(base, start) = self.packed.get(&strip.input)?;
                // Bias only the address calculation. The resulting vector
                // loads below stay inside the original checked packed span.
                let bias = first.wrapping_sub(start as i64).wrapping_mul(2);
                let base = b.ins().iadd_imm(base, bias);
                b.func.preserve_value_placement(base);
                Some((base, first, taps))
            })
        } else {
            None
        };
        let above = strip.read_row(self, b, start, -1);
        let current = strip.read_row(self, b, start, 0);
        let head = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(head, types::I64);
        for _ in 0..2 * strip.groups {
            b.append_block_param(head, types::I16X8);
        }
        let args = |at, rows: &[Value]| {
            std::iter::once(at)
                .chain(rows.iter().copied())
                .map(BlockArg::Value)
                .collect::<Vec<_>>()
        };
        let end = b.ins().iadd_imm(start, (height * columns.size) as i64);
        b.ins().jump(head, &args(start, &[above, current].concat()));
        b.switch_to_block(head);
        let mut vectors = b.block_params(head)[1..].to_vec();
        // Two rows replace both carried values on the backedge. An odd
        // height keeps the one-row loop, so priming and the last tap stay
        // inside the proved span. Every store stays in its original order.
        let step = rows_per_trip(height, strip.groups, self.expression.cells.len());
        for n in 0..step {
            let row = b.ins().iadd_imm(at, n * width);
            let mut staged = Vec::new();
            if let Some((base, first, taps)) = &shared {
                let offset = b.ins().ishl_imm(row, 1);
                let origin = b.ins().iadd(*base, offset);
                b.func.preserve_value_placement(origin);
                let mut origins = BTreeMap::from([(strip.input, (origin, *first))]);
                let mut load = |delta| {
                    self.narrow(
                        b,
                        strip.input,
                        Index::Offset(delta),
                        row,
                        false,
                        &mut origins,
                    )
                };
                vectors.push(load(strip.center + width));
                staged.extend(taps.iter().map(|&(index, delta)| (index, load(delta))));
            } else {
                vectors.extend(strip.read_row(self, b, row, 1));
            }
            for (group, weights) in weights.iter().enumerate() {
                let first = group * 8;
                let position = b.ins().iadd_imm(row, first as i64);
                let mut loads = strip
                    .starts
                    .iter()
                    .map(|shift| shift.map(|index| Strip::extract(b, &vectors, first + index)))
                    .collect::<Vec<_>>();
                for &(index, value) in &staged {
                    loads[index] = Some(value);
                }
                if let Some(weights) = weights {
                    for &(index, value) in weights {
                        loads[index] = Some(value);
                    }
                    let values = self.evaluate::<2>(b, position, false, None, &loads);
                    let destination = super::address(b, self.output, position);
                    self.store_pair(b, destination, values[self.expression.result]);
                    continue;
                }
                self.blended_group(
                    b,
                    position,
                    first as u64,
                    &columns.valid,
                    full.edge_cell,
                    &loads,
                );
            }
            drop(vectors.drain(..strip.groups));
        }
        let next = b.ins().iadd_imm(at, width * step);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins().brif(more, head, &args(next, &vectors), done, &[]);
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        Some(end)
    }
}

// Use the existing straight-line expression budget for the whole trip.
fn rows_per_trip(height: u64, groups: usize, cells: usize) -> i64 {
    // A single vector includes both borders. Keep its compact loop:
    // there are no additional groups to share the extra row code.
    if groups > 1 && height.is_multiple_of(2) && groups.saturating_mul(cells) <= 64 {
        2
    } else {
        1
    }
}

#[test]
fn row_pairing_requires_multiple_vectors_within_the_trip_budget() {
    for height in 3..=40 {
        assert_eq!(rows_per_trip(height, 1, 9), 1);
        assert_eq!(
            rows_per_trip(height, 2, 32),
            if height % 2 == 0 { 2 } else { 1 }
        );
        assert_eq!(rows_per_trip(height, 2, 33), 1);
    }
}

#[test]
fn complete_row_pairs_end_at_the_last_proved_tap() {
    for height in 3..=39u64 {
        for (groups, cells) in [(1, 27), (2, 32), (3, 21), (5, 13), (4, 17)] {
            let step = rows_per_trip(height, groups, cells) as u64;
            assert_eq!(
                step == 2,
                groups > 1 && height % 2 == 0 && groups * cells * 2 <= 128
            );
            let mut held = [0, 1];
            let mut seen = Vec::new();
            for at in (1..=height).step_by(step as usize) {
                for i in at..at + step {
                    assert_eq!(held, [i - 1, i]);
                    seen.push(i);
                    held = [held[1], i + 1];
                }
            }
            assert_eq!(seen, (1..=height).collect::<Vec<_>>());
            assert_eq!(held, [height, height + 1]);
        }
    }
}

#[test]
fn complete_row_reuse_proves_every_staged_input_and_shift() {
    for groups in 1..=5 {
        let width = groups * 8i64;
        let center = -43;
        let offsets = [
            -width,
            0,
            width,
            -1,
            1,
            1 - width,
            width - 1,
            -width - 1,
            width + 1,
        ];
        let mut reads = offsets.map(|delta| Some((2, center + delta)));
        let plan = Strip::plan(width as u64, 2, center, &reads).unwrap();
        for (i, &delta) in offsets.iter().enumerate() {
            if delta.abs() > width {
                assert_eq!(plan.starts[i], None);
                continue;
            }
            let start = plan.starts[i].unwrap();
            for lane in 0..width {
                let index = start + lane as usize;
                assert_eq!(index as i64 - width, delta + lane);
                assert!(index < plan.groups * 24);
            }
        }
        for i in 0..3 {
            let old = reads[i].unwrap();
            reads[i] = Some((3, old.1));
            assert!(Strip::plan(width as u64, 2, center, &reads).is_none());
            reads[i] = Some(old);
        }
    }
    assert!(Strip::plan(7, 1, 0, &[Some((1, -7)), Some((1, 0)), Some((1, 7))]).is_none());
    assert!(Strip::plan(64, 1, 0, &[Some((1, -64)), Some((1, 0)), Some((1, 64))]).is_none());
}

#[test]
fn border_identity_requires_independent_weights_and_the_requested_cell() {
    // Stand-ins for three varying cells and two input broadcasts.
    let mut expr = Expression {
        cells: vec![Cell::Literal(0); 5],
        result: 7,
    };
    expr.cells
        .extend([Cell::Mul(3, 1), Cell::Mul(2, 4), Cell::Add(6, 5)]);
    let weights = |edge| identity_weights(&expr, edge, |i| i == 3 || i == 4);
    assert_eq!(weights(1), Some([3, 4]));
    assert_eq!(weights(2), Some([4, 3]));
    assert_eq!(weights(0), None);
    assert_eq!(identity_weights(&expr, 1, |i| i == 3), None);
    expr.cells[6] = Cell::Mul(2, 3);
    assert_eq!(identity_weights(&expr, 1, |i| i == 3 || i == 4), None);
    expr.cells[7] = Cell::Sub(5, 6);
    assert_eq!(identity_weights(&expr, 1, |i| i == 3 || i == 4), None);
}

#[test]
fn shared_strip_address_requires_aligned_same_input_displacements() {
    let reads = [-8, 0, 8, -1, 1, 40, -24].map(|offset| Some((5, offset)));
    let strip = Strip::plan(8, 5, 0, &reads).unwrap();
    assert_eq!(
        strip.shared_origin(&reads),
        Some((-24, vec![(5, 40), (6, -24)]))
    );
    for (other, expected) in [
        ((6, -81), Some((8, vec![(5, 40)]))),
        ((5, 41), None),
        (
            (5, 8 + 4095 * 8),
            Some((8, vec![(5, 40), (6, 8 + 4095 * 8)])),
        ),
        ((5, 8 + 4096 * 8), None),
        ((5, i64::MIN), None),
    ] {
        let mut altered = reads;
        altered[6] = Some(other);
        let strip = Strip::plan(8, 5, 0, &altered).unwrap();
        assert_eq!(strip.shared_origin(&altered), expected);
    }
    let wide = [-16, 0, 16, 48].map(|offset| Some((7, offset)));
    assert!(
        Strip::plan(16, 7, 0, &wide)
            .unwrap()
            .shared_origin(&wide)
            .is_none()
    );
}
