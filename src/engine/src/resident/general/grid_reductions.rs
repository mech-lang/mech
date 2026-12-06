//! Select packed geometric collections from the canonical
//! typed plan. Execution keeps the same ordered matrix yields and output checks.
use super::{
    ArtifactSource, BTreeMap, FunctionCatalog, NodeId, ProgramArtifact,
    collection_reductions::Reduction, node_inputs, node_output_slot,
};
use crate::native_artifact::{
    NativeCollectionPrimitive, NativeIterationAction, NativeRotatedSquareCount,
    NativeMatchValue, NativeSquareCount, lower_native_program_artifact,
};

mod length;
pub(super) use length::{LengthRoute, prepare_lengths};

#[derive(Clone, Copy)]
pub(super) struct LengthGroup {
    coordinates: NodeId,
    pairs: NodeId,
    length: NodeId,
    rows: mech_core::CellSlotId,
    needle: u8,
}

#[derive(Default)]
pub(super) struct GridReductions {
    pub(super) collections: BTreeMap<NodeId, Reduction>,
    lengths: Vec<LengthGroup>,
}

impl GridReductions {
    pub(super) fn length_reads(&self) -> Vec<(mech_core::CellSlotId, NodeId)> {
        self.lengths
            .iter()
            .map(|group| (group.rows, group.length))
            .collect()
    }
}

pub(super) fn select(
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
) -> GridReductions {
    let mut reductions = GridReductions::default();
    let aligned = NativeSquareCount::has_candidate(artifact);
    let rotated = NativeRotatedSquareCount::has_candidate(artifact);
    if !aligned && !rotated {
        return reductions;
    }
    let Ok(plan) = lower_native_program_artifact(artifact, catalog) else {
        return reductions;
    };
    let facts = plan.facts();
    let capture = |node, source| {
        let source = ArtifactSource::Slot(node_output_slot(artifact, source).ok()?);
        let inputs = node_inputs(artifact, node).ok()?;
        let input = inputs.iter().position(|arg| *arg == source)?;
        u16::try_from(input).ok()
    };
    let grid_rows = |value: NativeMatchValue| {
        let [definition] = facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        let block = plan.blocks().get(definition.site()? as usize)?;
        matches!(block.action(), NativeIterationAction::LibraryCall { template, .. }
            if template.primitive() == NativeCollectionPrimitive::TextLines)
        .then_some(block.origin().node())
    };
    for (index, candidate) in plan.collections().iter().enumerate() {
        let node = candidate.origin().node();
        if aligned
            && candidate.parent().is_none()
            && candidate.parent_collection().is_none()
            && let Some(proof) = NativeSquareCount::prove(&plan, &facts, index as u32)
            && let Some(rows) = grid_rows(proof.rows()).and_then(|rows| capture(node, rows))
        {
            reductions.collections.insert(
                node,
                Reduction::AlignedGrid {
                    rows,
                    needle: proof.needle(),
                    by_top_edge: proof.by_top_edge(),
                },
            );
            continue;
        }
        let Some(proof) = rotated
            .then(|| NativeRotatedSquareCount::prove(&plan, &facts, index as u32))
            .flatten()
        else {
            continue;
        };
        let Some(geometry) = grid_rows(proof.rows()) else {
            continue;
        };
        let keys = plan.collections()[proof.coordinates() as usize]
            .origin()
            .node();
        let pairs = candidate.origin().node();
        let (Some(coordinate_rows), Some(pair_keys), Some(pair_rows)) = (
            capture(keys, geometry),
            capture(pairs, keys),
            capture(pairs, geometry),
        ) else {
            continue;
        };
        reductions.collections.insert(
            keys,
            Reduction::GridCoordinates {
                rows: coordinate_rows,
                needle: proof.needle(),
            },
        );
        reductions.collections.insert(
            pairs,
            Reduction::RotatedGrid {
                rows: pair_rows,
                keys: pair_keys,
                needle: proof.needle(),
            },
        );
        let length = &plan.blocks()[proof.length() as usize];
        if length.origin().block().is_none()
            && let Ok(rows) = node_output_slot(artifact, geometry)
        {
            reductions.lengths.push(LengthGroup {
                coordinates: keys,
                pairs,
                length: length.origin().node(),
                rows,
                needle: proof.needle(),
            });
        }
    }
    reductions
}

pub(super) struct AsciiGrid<'a> {
    rows: &'a [Box<str>],
    needle: u8,
}

impl<'a> AsciiGrid<'a> {
    pub(super) fn new(rows: &'a [Box<str>], needle: u8) -> Option<Self> {
        let max = mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX.min(u64::from(u32::MAX - 1));
        if rows.len() as u64 > max
            || rows
                .iter()
                .any(|row| !row.is_ascii() || row.len() as u64 > max)
        {
            return None;
        }
        // The proven text/lines producer splits every CRLF pair before any
        // coordinate is accessed. Every remaining ASCII byte is a grapheme.
        Some(Self { rows, needle })
    }

    pub(super) fn coordinates(&self) -> impl Iterator<Item = u64> + '_ {
        self.rows.iter().enumerate().flat_map(move |(row, line)| {
            let word = ((row + 1) as u64) << 32;
            line.as_bytes()
                .iter()
                .enumerate()
                .filter_map(move |(col, &byte)| {
                    (byte == self.needle).then_some(word | (col + 1) as u64)
                })
        })
    }

    fn aligned_side_limit(&self) -> usize {
        let width = self.rows.iter().map(|line| line.len()).max().unwrap_or(0);
        width.saturating_sub(1).min(self.rows.len().saturating_sub(1))
    }

    /// Include empty row pairs for side-first enumeration.
    pub(super) fn aligned_candidates(&self, by_top_edge: bool) -> Option<u64> {
        let columns = self.rows.iter().enumerate().try_fold(0_u64, |total, (row, top)| {
            let sides = (self.rows.len() - row - 1).min(top.len().saturating_sub(1));
            total.checked_add((top.len() as u64).checked_mul(sides as u64)?)
        })?;
        if by_top_edge {
            Some(columns)
        } else {
            (1..=self.aligned_side_limit()).try_fold(columns, |total, side| {
                total.checked_add((self.rows.len() - side) as u64)
            })
        }
    }

    /// Visit the yielded one-based columns in the original loop order.
    pub(super) fn aligned_columns(&self, by_top_edge: bool, mut visit: impl FnMut(u64)) {
        let needle = self.needle;
        if by_top_edge {
            for (row, top) in self.rows.iter().map(|line| line.as_bytes()).enumerate() {
                for (left, &cell) in top.iter().enumerate() {
                    if cell != needle {
                        continue;
                    }
                    let limit = (top.len() - left - 1).min(self.rows.len() - row - 1);
                    for side in 1..=limit {
                        let right = left + side;
                        let bottom = self.rows[row + side].as_bytes();
                        if top[right] == needle
                            && bottom.get(left) == Some(&needle)
                            && bottom.get(right) == Some(&needle)
                        {
                            visit(left as u64 + 1);
                        }
                    }
                }
            }
        } else {
            for side in 1..=self.aligned_side_limit() {
                for (top, bottom) in self.rows.iter().zip(&self.rows[side..]) {
                    let top = top.as_bytes();
                    let bottom = bottom.as_bytes();
                    let limit = top.len().min(bottom.len()).saturating_sub(side);
                    for left in 0..limit {
                        let right = left + side;
                        if top[left] == needle
                            && top[right] == needle
                            && bottom[left] == needle
                            && bottom[right] == needle
                        {
                            visit(left as u64 + 1);
                        }
                    }
                }
            }
        }
    }

    /// Every successful pair for one origin yields the exact same key.
    pub(super) fn rotated_counts(
        &self,
        coordinates: &'a [u64],
    ) -> impl Iterator<Item = usize> + '_ {
        // The coordinate collector yields in row-major order. For the
        // clockwise top edge, b is later and d.row = b.row + dx.
        coordinates.iter().copied().enumerate().map(move |(i, a)| {
            let a_row = (a >> 32) as usize;
            let a_col = (a as u32) as usize;
            let last_row = (a_row + a_col - 1).min(self.rows.len().saturating_sub(1));
            let after = &coordinates[i + 1..];
            let end = after.partition_point(|b| (*b >> 32) as usize <= last_row);
            after[..end]
                .iter()
                .filter_map(move |&b| {
                    let b_row = (b >> 32) as usize;
                    let b_col = (b as u32) as usize;
                    let dx = b_col.checked_sub(a_col).filter(|&dx| dx != 0)?;
                    let d_row = b_row + dx;
                    if d_row > self.rows.len() {
                        return None;
                    }
                    let dy = b_row - a_row;
                    let c_col = a_col - dy;
                    let d_col = b_col - dy;
                    let c = self.rows[a_row + dx - 1].as_bytes().get(c_col - 1);
                    let d = self.rows[d_row - 1].as_bytes().get(d_col - 1);
                    (c == Some(&self.needle) && d == Some(&self.needle)).then_some(())
                })
                .count()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::AsciiGrid;

    #[test]
    fn aligned_grid_preserves_each_generator_order() {
        let rows = ["####", "####", "####", "####"].map(Box::from);
        let grid = AsciiGrid::new(&rows, b'#').unwrap();
        let mut columns = Vec::new();
        grid.aligned_columns(true, |column| columns.push(column));
        assert_eq!(columns, [1, 1, 1, 2, 2, 3, 1, 1, 2, 2, 3, 1, 2, 3]);
        columns.clear();
        grid.aligned_columns(false, |column| columns.push(column));
        assert_eq!(columns, [1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 1, 2, 1]);
    }

    #[test]
    fn aligned_grid_checks_both_ragged_rows_and_skips_non_ascii() {
        let rows = ["##.", "#", "##"].map(Box::from);
        let grid = AsciiGrid::new(&rows, b'#').unwrap();
        for by_top_edge in [false, true] {
            grid.aligned_columns(by_top_edge, |_| panic!("square at a missing corner"));
        }
        let rows = ["#é#", "#.#"].map(Box::from);
        assert!(AsciiGrid::new(&rows, b'#').is_none());
    }
}
