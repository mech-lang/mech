//! Rectangles cut by source comparisons. A flattened row may have a
//! repeating residue selector. Split only at test boundaries, then prove
//! every actually reached predicate uniformly on the whole product.
use super::*;

#[derive(Default)]
struct Cuts {
    column: BTreeSet<u64>,
    row: BTreeSet<u64>,
    residue: BTreeSet<u64>,
    period: Option<u64>,
}

/// A comparison changes truth only at an operand or its successor.
/// Use just the applicable transition for inequalities. Extra cuts are
/// harmless. A missing cut fails the subsequent universal path proof.
fn split(cuts: &mut BTreeSet<u64>, op: NativeScalarOp, n: u64) {
    use NativeScalarOp::*;
    if matches!(op, U64Eq | U64Ne | U64Lt | U64Ge) {
        cuts.insert(n);
    }
    if matches!(op, U64Eq | U64Ne | U64Le | U64Gt)
        && let Some(next) = n.checked_add(1)
    {
        cuts.insert(next);
    }
}

fn intervals(cuts: &BTreeSet<u64>, first: u64, end: u64) -> Vec<[u64; 2]> {
    let mut at = first;
    let mut ranges = Vec::new();
    for next in cuts.range(first..end).copied().chain([end]) {
        if at < next {
            ranges.push([at, next - 1]);
            at = next;
        }
    }
    ranges
}

impl Cuts {
    fn derive(plan: &Plan, region: &Region, tags: &BTreeMap<u32, Tag>) -> Option<Self> {
        let mut cuts = Self::default();
        let row = region.rectangle.as_ref().map(|r| r.inner_element);
        let mut constants = tags.clone();
        let mut remainders = BTreeSet::new();
        for &site in &region.body {
            let action = plan.blocks().get(site as usize)?.action();
            let Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) = action
            else {
                continue;
            };
            let [a, b] = operands.as_ref() else { continue };
            let [a, b] = [a.get(), b.get()];
            let known = |v| match constants.get(&v) {
                Some(Tag::Known(n)) => Some(*n),
                _ => None,
            };
            if *op == NativeScalarOp::U64Rem && Some(a) == row {
                let pitch = known(b)?;
                if pitch == 0 || cuts.period.replace(pitch).is_some_and(|p| p != pitch) {
                    return None;
                }
                remainders.insert(output.get());
            }
            for (axis, value, reverse) in [(a, b, false), (b, a, true)] {
                let Some(comparison) = comparison(*op, reverse) else {
                    continue;
                };
                let Some(bound) = known(value) else { continue };
                if Some(axis) == row {
                    split(&mut cuts.row, comparison, bound);
                } else if axis == region.element {
                    split(&mut cuts.column, comparison, bound);
                } else if remainders.contains(&axis) {
                    split(&mut cuts.residue, comparison, bound);
                }
            }
            if let (Some(x), Some(y)) = (known(a), known(b))
                && let Some(tag) = known_binary(*op, x, y)
            {
                constants.insert(output.get(), tag);
            }
        }
        Some(cuts)
    }

    fn rows(&self, rows: u64) -> Option<Vec<Band>> {
        let mut result = Vec::new();
        for [lo, hi] in intervals(&self.row, 1, rows.checked_add(1)?) {
            let Some(pitch) = self.period else {
                result.push(Band::single(lo, hi));
                continue;
            };
            // Physical rows are one-based. Partition a partial first plane,
            // all equal complete planes, and a partial last plane. Remainder
            // zero is the last physical row, after residues 1..pitch-1.
            let mut group = |base: u64, first: u64, end: u64, repetitions: u64| {
                let mut emit = |start, last, residue| {
                    result.push(Band {
                        start: base + start,
                        count: last - start + 1,
                        pitch,
                        repetitions,
                        residue: Some((pitch, residue)),
                    });
                };
                if first < pitch {
                    for [l, h] in intervals(&self.residue, first, end.min(pitch - 1) + 1) {
                        emit(l, h, [l, h]);
                    }
                }
                if end == pitch {
                    emit(pitch, pitch, [0, 0]);
                }
            };
            let mut base = (lo - 1) / pitch * pitch;
            if base + 1 != lo {
                group(base, lo - base, (hi - base).min(pitch), 1);
                if hi - base <= pitch {
                    continue;
                }
                base += pitch;
            }
            let full = (hi - base) / pitch;
            if full != 0 {
                group(base, 1, pitch, full);
                base += full * pitch;
            }
            if hi > base {
                group(base, 1, hi - base, 1);
            }
        }
        Some(result)
    }
}

struct Band {
    start: u64,
    count: u64,
    pitch: u64,
    repetitions: u64,
    residue: Option<(u64, [u64; 2])>,
}
impl Band {
    fn single(start: u64, last: u64) -> Self {
        Self {
            start,
            count: last - start + 1,
            pitch: 0,
            repetitions: 1,
            residue: None,
        }
    }
    fn span(&self) -> Span {
        let end = self.start + (self.repetitions - 1) * self.pitch + self.count - 1;
        Span {
            residue: self.residue,
            ..Span::new([self.start, end])
        }
    }
}

pub(super) fn partition(
    plan: &Plan,
    region: &Region,
    latch: u32,
    tags: &BTreeMap<u32, Tag>,
    [rows, columns]: [u64; 2],
    target: usize,
    target_cell: impl Fn(&Operand) -> bool,
) -> Option<Vec<FixedCellWindow>> {
    let cuts = Cuts::derive(plan, region, tags)?;
    let lines = cuts.rows(rows)?;
    let spans = intervals(&cuts.column, 1, columns.checked_add(1)?);
    // A pathologically branched recipe must not cause quadratic expansion
    // without bound. The budget counts source regions, never physical planes.
    if lines.len().checked_mul(spans.len())? > 256 {
        return None;
    }
    let mut windows: Vec<FixedCellWindow> = Vec::new();
    for line in lines {
        for &[col, last] in &spans {
            let mut current = tags.clone();
            if let Some(rectangle) = &region.rectangle {
                current.insert(rectangle.inner_element, Tag::Span(line.span()));
            }
            current.insert(region.element, Tag::Span(Span::new([col, last])));
            let path = fixed_path(plan, region, latch, current)?;
            if path
                .reads
                .iter()
                .any(|read| read.matrix == target && !target_cell(read))
            {
                return None;
            }
            if matches!(path.values.as_slice(), [CellValue::Read(0)])
                && path.result == 0
                && matches!(path.reads.as_slice(),[read] if target_cell(read))
            {
                continue;
            }
            let count = [last - col + 1, line.count];
            let start = [col, line.start];
            if let Some(prev) = windows.last_mut()
                && prev.repetitions == line.repetitions
                && prev.pitch == line.pitch
                && prev.path == path
            {
                if prev.start[1] == start[1]
                    && prev.count[1] == count[1]
                    && prev.start[0] + prev.count[0] == col
                {
                    prev.count[0] += count[0];
                    continue;
                }
                if prev.start[0] == col
                    && prev.count[0] == count[0]
                    && prev.start[1] + prev.count[1] == start[1]
                {
                    prev.count[1] += count[1];
                    continue;
                }
            }
            windows.push(FixedCellWindow {
                start,
                count,
                path,
                pitch: line.pitch,
                repetitions: line.repetitions,
            });
        }
    }
    Some(windows)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipped_and_repeated_bands_are_an_exact_disjoint_cover() {
        for pitch in 1..=11 {
            let rows = 9 * pitch;
            for low in 1..=rows {
                let cuts = Cuts {
                    period: Some(pitch),
                    row: BTreeSet::from([low, rows - 2]),
                    residue: BTreeSet::from([0, 1, 2, 4, 7]),
                    ..Cuts::default()
                };
                let mut seen = BTreeSet::new();
                for line in cuts.rows(rows).unwrap() {
                    let (_, [a, b]) = line.residue.unwrap();
                    for k in 0..line.repetitions {
                        for i in 0..line.count {
                            let r = line.start + k * line.pitch + i;
                            assert!((a..=b).contains(&(r % pitch)));
                            assert!(seen.insert(r));
                        }
                    }
                }
                assert_eq!(seen, BTreeSet::from_iter(1..=rows));
            }
        }
    }
}
