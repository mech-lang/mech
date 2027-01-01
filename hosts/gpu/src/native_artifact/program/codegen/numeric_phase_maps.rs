//! Simultaneous whole-map replacement through the maintained native map DAG.
//! Old current views remain read-only until every output cell succeeds. Only an
//! already exclusive phase bank receives the final non-failing typed copy.
//! Source-proved identity masks keep the entire checked scratch boundary.
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::prepare::{
    numeric_phase::matrix_maps::{MatrixMap, Replacement},
    readonly_numeric::Proof,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;
use std::collections::{BTreeMap, BTreeSet};

use super::numeric_phase_magnitude::FiniteMaps;
use super::numeric_phase_reductions::{AdmittedView, BankViews, FoldViews, child_views};
#[path = "numeric_phase_column_division.rs"]
mod column_division;
#[path = "numeric_phase_projection_column.rs"]
pub(super) mod projection_column;
/// Descriptive emission information; authority remains in the source mask.
pub(super) struct MapEmission {
    pub mask: Option<(u32, u8)>,
    pub source_selector: u32,
    pub guarded_initialization_bytes: Option<u32>,
    pub compound: Option<(usize, Vec<(u8, u32, u8)>)>,
    pub loop_bounds: Vec<super::numeric_transaction::LoopBound>,
}
/// Reconstruct the strictly same-cell part of a transactional map directly
/// from the immutable admitted source recipe. This fact grants no ownership or
/// span authority: emission must check every actual view before any store.
pub(super) fn transactional_mask(
    plan: &Plan,
    proof: &Proof,
    replacement: &Replacement,
) -> Option<crate::native_artifact::program::prepare::numeric_phase::masks::Mask> {
    let source = &replacement.source;
    let region = &source.region;
    let rectangle = region.rectangle.as_ref()?;
    let [first, _, rows] = rectangle.fixed()?;
    if first != 1
        || rows != source.extents[0]
        || region.transpose.is_some()
        || !region.nested.is_empty()
        || replacement.arrays.len() != region.matrices.len()
        || proof.map_bank(replacement.target).is_none()
    {
        return None;
    }
    let mask = crate::native_artifact::program::prepare::numeric_phase::masks::Mask::derive(
        plan,
        proof,
        replacement,
    )?;
    if mask.base() != replacement.target {
        return None;
    }
    let mut target_read = false;
    for read in &region.reads {
        let array = *replacement.arrays.get(read.matrix)?;
        if array == replacement.target {
            target_read = true;
            if read.indices.as_slice() != [rectangle.inner_element, region.element] {
                return None;
            }
        }
    }
    target_read.then_some(mask)
}

/// Combine the phase mask with the exact maintained cell recipe. The authority
/// is compiler-private and names one target stream, never an arbitrary alias.
pub(super) fn transactional_cell<'p>(
    plan: &'p Plan,
    proof: &Proof,
    replacement: &'p Replacement,
) -> Option<(
    crate::native_artifact::program::prepare::numeric_phase::masks::Mask,
    super::numeric_map_dots::SameCell<'p>,
)> {
    let mask = transactional_mask(plan, proof, replacement)?;
    Some((mask, same_cell(plan, replacement)?))
}

fn unique_target(replacement: &Replacement) -> Option<usize> {
    let mut targets = replacement
        .arrays
        .iter()
        .enumerate()
        .filter_map(|(index, &array)| (array == replacement.target).then_some(index));
    let matrix = targets.next()?;
    if targets.next().is_some() {
        return None;
    }
    Some(matrix)
}

fn same_cell<'p>(
    plan: &'p Plan,
    replacement: &'p Replacement,
) -> Option<super::numeric_map_dots::SameCell<'p>> {
    super::numeric_map_dots::SameCell::derive(
        plan,
        &replacement.source.region,
        unique_target(replacement)?,
    )
}

fn private_rows<'p>(
    plan: &'p Plan,
    replacement: &'p Replacement,
) -> Option<super::numeric_map_dots::cells::CellWrite<'p>> {
    super::numeric_map_dots::cells::CellWrite::private_rows(
        plan,
        &replacement.source.region,
        unique_target(replacement)?,
    )
}

fn require(b: &mut FunctionBuilder<'_>, good: cranelift_codegen::ir::Value, miss: Block) {
    let next = b.create_block();
    b.ins().brif(good, next, &[], miss, &[]);
    b.switch_to_block(next);
}
/// A whole compact phase can discard all its banks and replay from the source
/// owners. Its setup stages disjoint carriers and separate fixed local spans.
/// Every map keeps its root's bank, including across tagged backedges.
pub(super) enum DirectMap {
    Complete,
    SameCell,
    RowBroadcast,
    ColumnCopy,
    ColumnDivision,
}

impl DirectMap {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::SameCell => "same-cell",
            Self::RowBroadcast => "row-broadcast",
            Self::ColumnCopy => "column-copy",
            Self::ColumnDivision => "column-division",
        }
    }
}

/// Both the column vector and the destination are admitted, disjoint
/// private banks. The selected cell is a word copy with no FP operations.
fn emit_private_column_copy(
    b: &mut FunctionBuilder<'_>,
    mask: &crate::native_artifact::program::prepare::numeric_phase::masks::Mask,
    cell: &super::numeric_map_dots::SameCell<'_>,
    views: FoldViews<'_>,
    captures: &BTreeMap<u32, Value>,
    destination: Value,
) -> bool {
    use crate::native_artifact::program::prepare::numeric_phase::masks::{Axis, Comparison};

    let rows = mask.rows();
    let columns = mask.columns();
    if !mask.rectangular()
        || mask.axis() != Axis::Column
        || mask.comparison() != Comparison::Eq
        || !(1..=32).contains(&rows)
    {
        return false;
    }
    let Some(input) = cell.column_copy_source(mask.bound()).and_then(|index| {
        views
            .admitted
            .iter()
            .find(|view| view.index == index && view.geometry == [rows, rows, 1])
    }) else {
        return false;
    };
    let selected = b.ins().iadd_imm(captures[&mask.bound()], -1);
    let reached = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, selected, columns as i64);
    let copy = b.create_block();
    let done = b.create_block();
    b.ins().brif(reached, copy, &[], done, &[]);
    b.switch_to_block(copy);
    let (input, _, _, _) = input.words();
    let byte = b.ins().imul_imm(selected, 8);
    let output = b.ins().iadd(destination, byte);
    let flags = MemFlags::new();
    for row in 0..rows {
        let bits = b.ins().load(types::I64, flags, input, (row * 8) as i32);
        b.ins()
            .store(flags, bits, output, (row * columns * 8) as i32);
    }
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    true
}

/// The identity complement belongs to the current destination; a selected
/// scratch map can settle into it without copying the unchanged cells.
pub(super) fn retains_current_bank(
    plan: &Plan,
    proof: &Proof,
    replacement: &Replacement,
    compound: bool,
    affine_cells: bool,
) -> bool {
    use crate::native_artifact::program::prepare::numeric_phase::masks::{Mask, domains::Domain};
    if affine_cells
        && literal_start(plan, &replacement.source) == Some(1)
        && (same_cell(plan, replacement).is_some() || private_rows(plan, replacement).is_some())
    {
        return true;
    }
    let bank = replacement.target;
    match Mask::derive(plan, proof, replacement) {
        Some(mask) => mask.base() == bank,
        None => {
            compound
                && Domain::derive(plan, proof, replacement)
                    .is_some_and(|domain| domain.base() == bank)
        }
    }
}

fn literal_start(plan: &Plan, source: &MatrixMap) -> Option<u64> {
    plan.constants().iter().find_map(|constant| {
        if constant.value().get() == source.first
            && let mech_core::ValueData::U64(value) = constant.constant().data()
        {
            return Some(*value);
        }
        None
    })
}

pub(super) fn guard_map_shape(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    source: &MatrixMap,
    miss: Block,
) {
    for &(value, expected) in &source.shape_guards {
        let actual = words.read(b, value as usize);
        let valid = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
        require(b, valid, miss);
    }
}

/// Staged emission follows the shape guard, so its map can treat the
/// admitted runtime endpoints as literals in the window and span proof.
fn staged_captures(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    source: &MatrixMap,
) -> BTreeMap<u32, Value> {
    source
        .region
        .captures
        .iter()
        .map(|&value| {
            let expected = source
                .shape_guards
                .iter()
                .find(|(guarded, _)| *guarded == value);
            let current = match expected {
                Some(&(_, expected)) => b.ins().iconst(types::I64, expected as i64),
                None => words.read(b, value as usize),
            };
            (value, current)
        })
        .collect()
}

/// The same dependency proof is used for a bounded-stack plan and at emission.
/// A full rectangle may also carry row coefficients or defer a shared row.
/// A partial writer can only read its own previous output coordinate.
pub(super) struct PrivateWrite<'p> {
    home: usize,
    first: u64,
    rows: Option<super::numeric_map_dots::cells::CellWrite<'p>>,
    same_cell: Option<(
        Option<crate::native_artifact::program::prepare::numeric_phase::masks::Mask>,
        super::numeric_map_dots::SameCell<'p>,
    )>,
}

pub(super) fn private_write<'p>(
    plan: &'p Plan,
    proof: &Proof,
    replacement: &'p Replacement,
    masked_maps: bool,
    compound_domains: bool,
    affine_cells: bool,
) -> Option<PrivateWrite<'p>> {
    use crate::native_artifact::program::prepare::numeric_phase::masks::{Mask, domains::Domain};

    let source = &replacement.source;
    let target = replacement.target;
    let bank = proof.map_banks.iter().find(|bank| bank.array == target);
    let Some(home) = proof.map_bank(target).filter(|_| {
        bank.is_some_and(|bank| bank.elements == source.elements && bank.extents == source.extents)
    }) else {
        return None;
    };
    if proof.arrays[target].width != 8 || source.region.output_width != 8 {
        return None;
    }

    // MatrixMap proves a literal range and full output geometry. Reuse the
    // first literal here, and require a one-based range for same-cell writes.
    let first = literal_start(plan, source)?;
    let cell = if masked_maps && affine_cells && first == 1 {
        transactional_cell(plan, proof, replacement)
            .map(|(mask, cell)| (Some(mask), cell))
            .or_else(|| same_cell(plan, replacement).map(|cell| (None, cell)))
    } else {
        None
    };
    let rows = if cell.is_none() && masked_maps && affine_cells && first == 1 {
        private_rows(plan, replacement)
    } else {
        None
    };
    if cell.is_none()
        && rows.is_none()
        && (replacement.arrays.contains(&target)
            || (masked_maps
                && (Mask::derive(plan, proof, replacement).is_some()
                    || (compound_domains && Domain::derive(plan, proof, replacement).is_some()))))
    {
        return None;
    }
    Some(PrivateWrite {
        home,
        first,
        same_cell: cell,
        rows,
    })
}

pub(super) fn emit_private_bank(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    replacement: &Replacement,
    plan: &Plan,
    masked_maps: bool,
    compound_domains: bool,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    banks: &BankViews,
    miss: Block,
) -> Result<Option<DirectMap>, NativeCompileError> {
    use crate::native_artifact::program::prepare::numeric_phase::masks::domains::Domain;

    let source = &replacement.source;
    let target = replacement.target;
    let Some(PrivateWrite {
        home,
        first,
        same_cell,
        rows,
    }) = private_write(
        plan,
        proof,
        replacement,
        masked_maps,
        compound_domains,
        affine_cells,
    )
    else {
        return Ok(None);
    };
    let (matrices, admitted) = child_views(
        b,
        words,
        shadow,
        plan,
        proof,
        &replacement.arrays,
        &source.region.matrices,
        None,
        Some(banks),
    )?;
    let matrices = FoldViews {
        words: &matrices,
        admitted: &admitted,
    };
    let captures = staged_captures(b, words, source);
    let one_based = first == 1;
    let first = b.ins().iconst(types::I64, first as i64);
    let count = b.ins().iconst(types::I64, source.count as i64);
    let destination = words.read(b, shadow + home);
    let capacity = b.ins().iconst(types::I64, (source.elements * 8) as i64);
    // Both routes write unpublished storage. A checked miss can leave partial
    // writes here because the entire staged phase is abandoned before replay.
    let placement = if let Some(rows) = rows {
        let operands = matrices
            .words
            .iter()
            .map(|&[p, n, r, c]| (p, n, r, c))
            .collect::<Vec<_>>();
        super::numeric_map_dots::cells::emit_staged(
            b,
            &source.region,
            plan,
            &captures,
            &operands,
            source.count,
            source.elements,
            destination,
            None,
            &rows,
            miss,
        )?;
        DirectMap::RowBroadcast
    } else if let Some((mask, cell)) = same_cell {
        if mask.as_ref().is_some_and(|mask| {
            emit_private_column_copy(b, mask, &cell, matrices, &captures, destination)
        }) {
            DirectMap::ColumnCopy
        } else {
            let domain = compound_domains
                .then(|| Domain::derive(plan, proof, replacement))
                .flatten()
                .filter(|domain| domain.base() == target && domain.strictly_refines(mask.as_ref()));
            let selection = if let Some(domain) = &domain {
                Some(super::numeric_map::selection::Selection::compound(
                    b,
                    domain,
                    mask.as_ref(),
                    &captures,
                )?)
            } else {
                mask.as_ref()
                    .map(|mask| super::numeric_map::selection::Selection::new(b, mask, &captures))
                    .transpose()?
            };
            if admitted.len() == source.region.matrices.len() {
                let operands = admitted.iter().map(|view| view.words()).collect::<Vec<_>>();
                super::numeric_map_dots::cells::emit_staged(
                    b,
                    &source.region,
                    plan,
                    &captures,
                    &operands,
                    source.count,
                    source.elements,
                    destination,
                    selection.as_ref(),
                    cell.write(),
                    miss,
                )?;
            } else {
                let initialized = selection.as_ref().map(|_| b.ins().iconst(types::I64, 1));
                super::numeric_phase_reductions::emit_region_transactional(
                    b,
                    &source.region,
                    plan,
                    first,
                    count,
                    matrices,
                    &captures,
                    typed_folds,
                    ordered_dots,
                    affine_cells,
                    Some((destination, capacity)),
                    selection.as_ref(),
                    initialized,
                    &cell,
                    miss,
                    None,
                )?;
            }
            DirectMap::SameCell
        }
    } else if affine_cells
        && one_based
        && column_division::emit(b, plan, source, &admitted, &captures, destination, miss).is_some()
    {
        DirectMap::ColumnDivision
    } else {
        super::numeric_phase_reductions::emit_region_with_selection(
            b,
            &source.region,
            plan,
            first,
            count,
            matrices,
            &captures,
            typed_folds,
            ordered_dots,
            affine_cells,
            Some((destination, capacity)),
            None,
            None,
            miss,
        )?;
        DirectMap::Complete
    };
    words.write(b, shadow + proof.view(target), destination);
    let initialized = b.ins().iconst(types::I64, 1);
    words.write(b, shadow + proof.private_flag(target), initialized);
    Ok(Some(placement))
}

use super::numeric_map_dots::cells::{RegisterBank, StencilPair};
use crate::native_artifact::program::prepare::numeric_maps::dots::FixedCellWindows;

pub(in crate::native_artifact::program) fn fixed_grid(
    plan: &Plan,
    replacement: &Replacement,
) -> Option<(usize, FixedCellWindows)> {
    let source = &replacement.source;
    let width = if source.region.rectangle.is_some() {
        source.extents[1]
    } else {
        source.elements
    };
    if literal_start(plan, source) != Some(1) || source.count != width {
        return None;
    }
    let mut targets = replacement
        .arrays
        .iter()
        .enumerate()
        .filter_map(|(index, &array)| (array == replacement.target).then_some(index));
    let target = targets.next()?;
    if targets.next().is_some() {
        return None;
    }
    let grid = FixedCellWindows::derive(plan, &source.region, source.extents, target)?;
    Some((target, grid))
}

/// Each writer replaces the whole interior and reads only the other
/// bank there. The omitted perimeter is a same-cell identity. This allows
/// the initial producer to borrow the returned seed until its first write.
#[derive(Clone, Copy, serde::Serialize)]
pub(in crate::native_artifact) struct StencilSeeds {
    pub returned: usize,
    pub temporary: usize,
    pub consumer: usize,
    pub validate_at_exit: bool,
    pub borrowed_vector: bool,
}

/// A paired map may preserve nonfinite results across every visit even
/// when the unchanged cells extend beyond a one-cell perimeter. Only the
/// simple perimeter permits borrowing the initial interior.
#[derive(Clone, Copy)]
pub(super) enum StencilPlan {
    Border(StencilSeeds),
    Initialized { returned: usize, elements: u64 },
}

impl StencilPlan {
    pub(super) fn derive(
        plan: &Plan,
        frames: &mech_engine::native_artifact::NativeBufferFrames,
        tail: &mech_engine::native_artifact::NativeTailLoop,
        proof: &Proof,
        returned: usize,
        terminal: usize,
        banks: &BankViews,
    ) -> Option<Self> {
        let [producer, consumer] = stencil_maps(proof, returned)?;
        let temporary = producer.1.target;
        let mut validate_at_exit = true;
        let mut border = true;
        let mut domain = None;
        for ((_, map), other) in [(producer, returned), (consumer, temporary)] {
            let source = &map.source;
            let [rows, columns] = source.extents;
            if source.region.rectangle.is_none()
                || source.elements <= 128
                || map.arrays.len() != source.region.matrices.len()
            {
                return None;
            }
            let (_, grid) = fixed_grid(plan, map)?;
            let [interior] = grid.windows.as_slice() else {
                return None;
            };
            let current = (
                source.extents,
                interior.start,
                interior.count,
                interior.pitch,
                interior.repetitions,
            );
            if domain
                .replace(current)
                .is_some_and(|previous| previous != current)
                || interior
                    .path
                    .reads
                    .iter()
                    .any(|read| map.arrays.get(read.matrix) != Some(&other))
            {
                return None;
            }
            border &= interior.repetitions == 1
                && interior.start == [2, 2]
                && interior.count == [columns.checked_sub(2)?, rows.checked_sub(2)?];
            let geometries = map
                .arrays
                .iter()
                .zip(&source.region.matrices)
                .map(|(&root, child)| {
                    banks
                        .proved_geometry(plan, proof, root, child)
                        .filter(|geometry| *geometry == [source.elements, rows, columns])
                })
                .collect::<Option<Vec<_>>>()?;
            validate_at_exit &= keeps_nonfinite_center(&interior.path)
                && super::numeric_map_dots::cells::rectangular_rows_proved(&grid, &geometries);
        }
        super::numeric_map_dots::cells::prove_alternating(
            plan,
            frames,
            tail,
            proof,
            terminal,
            [producer, consumer],
        )?;
        if !border {
            return validate_at_exit.then_some(Self::Initialized {
                returned,
                elements: consumer.1.source.elements,
            });
        }
        Some(Self::Border(StencilSeeds {
            returned,
            temporary,
            consumer: consumer.0,
            validate_at_exit,
            borrowed_vector: false,
        }))
    }
}

fn stencil_maps(proof: &Proof, returned: usize) -> Option<[(usize, &Replacement); 2]> {
    use crate::native_artifact::program::prepare::readonly_numeric::Operation;
    if proof.arrays.len() != 2
        || proof.actions.iter().any(|(_, action)| {
            !matches!(
                action,
                Operation::Map { .. }
                    | Operation::Frame
                    | Operation::Aggregate
                    | Operation::ArrayCopy
            )
        })
    {
        return None;
    }
    let mut maps = proof.actions.iter().filter_map(|&(site, ref action)| {
        let Operation::Map { replacement } = action else {
            return None;
        };
        Some((site, replacement.as_ref()))
    });
    let pair = [maps.next()?, maps.next()?];
    if maps.next().is_some() {
        return None;
    }
    let [producer, consumer] = if pair[0].1.target == returned {
        [pair[1], pair[0]]
    } else {
        pair
    };
    (consumer.1.target == returned && producer.1.target != returned).then_some([producer, consumer])
}

/// An alternating vector phase uses only the returned seed and the
/// temporary seed's two endpoints.
pub(super) struct BorrowedVectorStencil {
    pub pair: StencilPair,
    selectors: BTreeMap<u32, u64>,
}

pub(super) enum VectorState {
    Registers(
        RegisterBank,
        Option<super::numeric_map_dots::cells::SplitLiteral>,
        Option<[Value; 2]>,
    ),
    Tiles(cranelift_frontend::Variable),
}

impl BorrowedVectorStencil {
    pub(super) fn derive(
        plan: &Plan,
        frames: &mech_engine::native_artifact::NativeBufferFrames,
        tail: &mech_engine::native_artifact::NativeTailLoop,
        proof: &Proof,
        returned: usize,
        terminal: usize,
        banks: &BankViews,
    ) -> Option<Self> {
        use crate::native_artifact::program::prepare::captured_numeric::immutable_source_id;
        if !cfg!(target_arch = "aarch64") {
            return None;
        }
        let maps = stencil_maps(proof, returned)?;
        let staged = BTreeSet::from([maps[0].1.target, returned]);
        if !super::numeric_phase_magnitude::closed_maps(plan, proof, &staged) {
            return None;
        }
        let mut selectors = BTreeMap::new();
        let mut windows = Vec::new();
        for (_, replacement) in maps {
            let source = &replacement.source;
            if source.region.rectangle.is_some()
                || !source.shape_guards.is_empty()
                || replacement.arrays.len() != source.region.matrices.len()
                || !staged
                    .iter()
                    .all(|array| replacement.arrays.contains(array))
            {
                return None;
            }
            let (_, grid) = fixed_grid(plan, replacement)?;
            for &(binding, extent) in &grid.bindings {
                immutable_source_id(plan, tail, binding).ok()?;
                if selectors
                    .insert(binding, extent)
                    .is_some_and(|old| old != extent)
                {
                    return None;
                }
            }
            let [rows, columns] = source.extents;
            for (&root, child) in replacement.arrays.iter().zip(&source.region.matrices) {
                if banks.proved_geometry(plan, proof, root, child)?
                    != [source.elements, rows, columns]
                {
                    return None;
                }
            }
            windows.push(grid);
        }
        let pair = StencilPair::derive(plan, frames, tail, proof, terminal, maps, &windows)?;
        Some(Self { pair, selectors })
    }

    pub(super) fn seeds(&self) -> StencilSeeds {
        StencilSeeds {
            returned: self.pair.returned,
            temporary: self.pair.temporary,
            consumer: self.pair.consumer,
            validate_at_exit: false,
            borrowed_vector: true,
        }
    }

    fn guard_selectors(&self, b: &mut FunctionBuilder<'_>, words: &Words, miss: Block) {
        for (&slot, &expected) in &self.selectors {
            let value = words.read(b, slot as usize);
            let exact = b.ins().icmp_imm(IntCC::Equal, value, expected as i64);
            require(b, exact, miss);
        }
    }

    pub(super) fn bind(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        seeds: [Value; 2],
        destination: Value,
        miss: Block,
    ) -> VectorState {
        self.guard_selectors(b, words, miss);
        use super::numeric_phase_magnitude::{admit, admit_fixed_packs};

        let [returned, temporary] = seeds;
        let cells = self.pair.returned_cells();
        if self.pair.tiled {
            // No interior read can reach the temporary seed. Validate the
            // immutable endpoints and source before writing the private bank.
            let last = b.ins().iadd_imm(temporary, ((cells + 1) * 8) as i64);
            let bounded = admit(
                b,
                &[(returned, cells as u64 + 2), (temporary, 1), (last, 1)],
            );
            require(b, bounded, miss);
            self.publish_boundaries(b, returned, destination);
            let current = b.declare_var(types::I64);
            b.def_var(current, returned);
            return VectorState::Tiles(current);
        }
        let admitted = b.ins().iconst(types::I8, 1);
        let boundaries = self.pair.stage_split_boundaries(b, seeds);
        let bank = if let Some(ends) = boundaries {
            let values = RegisterBank::load_seed_pairs(b, returned, 8, cells);
            let bounded = admit_fixed_packs(b, values.iter().copied().chain(ends));
            require(b, bounded, miss);
            RegisterBank::bind_pairs(
                b,
                self.pair.returned,
                admitted,
                destination,
                8,
                values,
                true,
            )
        } else {
            let last = ((cells + 1) * 8) as i64;
            let temporary_end = b.ins().iadd_imm(temporary, last);
            let bounded = admit(
                b,
                &[
                    (returned, cells as u64 + 2),
                    (temporary, 1),
                    (temporary_end, 1),
                ],
            );
            require(b, bounded, miss);
            RegisterBank::bind_from(
                b,
                self.pair.returned,
                admitted,
                [returned, destination],
                8,
                cells,
                false,
            )
        };
        let literal = self.pair.stage_split_literal(b);
        VectorState::Registers(bank, literal, boundaries)
    }

    pub(super) fn update(
        &self,
        b: &mut FunctionBuilder<'_>,
        seeds: [Value; 2],
        destination: Value,
        state: &VectorState,
    ) -> Result<(), NativeCompileError> {
        match state {
            VectorState::Registers(bank, literal, boundaries) => {
                self.pair
                    .emit(b, seeds, bank, literal.as_ref(), *boundaries)
            }
            VectorState::Tiles(current) => {
                let source = b.use_var(*current);
                self.pair.emit_tiles(b, source, destination, seeds[1])?;
                b.def_var(*current, destination);
                Ok(())
            }
        }
    }

    pub(super) fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
        seed: Value,
        destination: Value,
        state: &VectorState,
    ) -> Result<(), NativeCompileError> {
        match state {
            VectorState::Registers(bank, ..) => {
                bank.publish(b);
                self.publish_boundaries(b, seed, destination);
                Ok(())
            }
            VectorState::Tiles(current) => {
                // A zero-step exit must publish the entire input.
                let current = b.use_var(*current);
                let bytes = (self.pair.returned_cells() + 2) * 8;
                settle_alternating(b, current, destination, bytes as u32)
            }
        }
    }

    pub(super) fn publish_boundaries(
        &self,
        b: &mut FunctionBuilder<'_>,
        seed: Value,
        destination: Value,
    ) {
        let last = ((self.pair.returned_cells() + 1) * 8) as i32;
        for offset in [0, last] {
            let bits = b.ins().load(types::I64, MemFlags::new(), seed, offset);
            b.ins().store(MemFlags::new(), bits, destination, offset);
        }
    }
}

/// Nonfinite cells survive each sweep when the output at the same
/// coordinate depends on them through operations that preserve a
/// nonfinite operand. Every reached producer precedes a consumer, so
/// the final bank witnesses every nonfinite intermediate map result.
fn keeps_nonfinite_center(
    path: &crate::native_artifact::program::prepare::numeric_maps::dots::CellPath,
) -> bool {
    propagates_center(path, None)
}

fn propagates_center(
    path: &crate::native_artifact::program::prepare::numeric_maps::dots::CellPath,
    required: Option<usize>,
) -> bool {
    use crate::native_artifact::program::prepare::numeric_maps::dots::{CellValue, Expr};
    use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul, F64Neg, F64Sub};
    let mut follows_center = Vec::<bool>::with_capacity(path.values.len());
    for node in &path.values {
        let follows = match *node {
            CellValue::Constant(_) | CellValue::Capture(_) => false,
            CellValue::Read(at) => {
                required.is_none_or(|source| source == path.reads[at].matrix)
                    && matches!(path.reads[at].indices.as_slice(), [row, column]
                    if row.expr == Expr::Coordinate(1) && column.expr == Expr::Coordinate(0))
            }
            CellValue::Unary(F64Neg, input) => follows_center[input],
            CellValue::Binary(F64Add | F64Sub | F64Mul, [left, right]) => {
                follows_center[left] || follows_center[right]
            }
            _ => return false,
        };
        follows_center.push(follows);
    }
    follows_center[path.result]
}

pub(super) struct FiniteRowPlan {
    steps: u64,
    captures: BTreeMap<usize, [u64; 3]>,
    pub(super) persistent_results: bool,
}

impl FiniteRowPlan {
    /// Admit only exact, immutable F64 captures and use the same affine row
    /// proof that will select the numerical emitter for each rectangle.
    pub(super) fn derive(
        plan: &Plan,
        proof: &Proof,
        banks: &BankViews,
        staged: &BTreeSet<usize>,
        direct_only: bool,
    ) -> Option<Self> {
        use crate::native_artifact::program::prepare::readonly_numeric::Operation;
        let mut captures = BTreeMap::new();
        let mut has_rows = false;
        let mut writers = BTreeSet::new();
        let mut persistent_results = direct_only;
        for (_, action) in &proof.actions {
            let Operation::Map { replacement } = action else {
                continue;
            };
            let source = &replacement.source;
            if source.region.rectangle.is_none()
                || replacement.arrays.len() != source.region.matrices.len()
            {
                return None;
            }
            let geometries = replacement
                .arrays
                .iter()
                .zip(&source.region.matrices)
                .map(|(&root, child)| {
                    if staged.contains(&root) {
                        return banks.proved_geometry(plan, proof, root, child);
                    }
                    let geometry =
                        AdmittedView::capture_geometry(plan, proof.arrays.get(root)?, child, true)?;
                    match captures.insert(root, geometry) {
                        Some(old) if old != geometry => None,
                        _ => Some(geometry),
                    }
                })
                .collect::<Option<Vec<_>>>()?;
            if let Some((target, grid)) = fixed_grid(plan, replacement) {
                let [rows, columns] = source.extents;
                let exact = geometries[target] == [source.elements, rows, columns];
                has_rows |= exact
                    && super::numeric_map_dots::cells::rectangular_rows_proved(&grid, &geometries);
                // A single fixed writer partitions its bank into disjoint
                // windows and omitted identity cells. Every arithmetic
                // window must carry a nonfinite value at the *same* target
                // coordinate to every subsequent write there. A literal or
                // an admitted immutable capture can never introduce one.
                // Direct-only selector misses discard the entire phase.
                use crate::native_artifact::program::prepare::numeric_maps::dots::CellValue;
                persistent_results &= exact
                    && writers.insert(replacement.target)
                    && grid.windows.iter().all(|w| {
                        let path = &w.path;
                        match path.values.as_slice() {
                            [CellValue::Constant(bits)] => f64::from_bits(*bits).is_finite(),
                            [CellValue::Read(index)] => {
                                let root = replacement.arrays[path.reads[*index].matrix];
                                captures.contains_key(&root)
                                    || propagates_center(path, Some(target))
                            }
                            _ => propagates_center(path, Some(target)),
                        }
                    });
            } else {
                persistent_results = false;
            }
        }
        if !has_rows {
            return None;
        }
        let steps = super::numeric_phase_magnitude::rectangular_budget(
            plan,
            proof,
            staged,
            &captures.keys().copied().collect(),
            direct_only,
        )?;
        // rectangular_budget also excludes array reads outside the maps,
        // alternate writes and reductions that could observe a deferred error.
        persistent_results &= &writers == staged;
        Some(Self {
            steps,
            captures,
            persistent_results,
        })
    }

    /// A malformed or overlapping capture declines magnitude admission
    /// before the scan. The existing map guards still order source errors.
    pub(super) fn at_entry(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        mut banks: Vec<(Value, u64)>,
        alternate: Option<(Value, u64)>,
        seed_copies: Option<([Value; 3], Block)>,
    ) -> FiniteMaps {
        let capture_guard = (!self.captures.is_empty()).then(|| {
            let writable = banks
                .iter()
                .copied()
                .chain(alternate)
                .map(|(base, count)| {
                    let end = b.ins().iadd_imm(base, (count * 8) as i64);
                    (base, end)
                })
                .collect::<Vec<_>>();
            let mut valid = b.ins().iconst(types::I8, 1);
            for (&array, &geometry) in &self.captures {
                let home = shadow + proof.view(array);
                let base = words.read(b, home);
                let count = geometry[0];
                let bytes = b.ins().iconst(types::I64, (count * 8) as i64);
                let (end, overflow) = b.ins().uadd_overflow(base, bytes);
                let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                let address = b.ins().icmp_imm(IntCC::NotEqual, base, 0);
                valid = b.ins().band(valid, fits);
                valid = b.ins().band(valid, address);
                valid = capture_geometry_matches(b, words, home, geometry, valid);
                for &(start, limit) in &writable {
                    let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, start);
                    let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, limit, base);
                    let disjoint = b.ins().bor(before, after);
                    valid = b.ins().band(valid, disjoint);
                }
                banks.push((base, count));
            }
            valid
        });
        if let Some((sources, replay)) = seed_copies {
            // A capture miss leaves the banks uninitialized. Replay from the
            // unchanged original inputs before reading or publishing them.
            if let Some(valid) = capture_guard {
                let scan = b.create_block();
                b.ins().brif(valid, scan, &[], replay, &[]);
                b.switch_to_block(scan);
            }
            let destinations =
                std::array::from_fn(|at| std::mem::replace(&mut banks[at].0, sources[at]));
            FiniteMaps::with_copied_seeds(b, &banks, destinations, self.steps)
        } else {
            FiniteMaps::at_entry(b, &banks, self.steps, capture_guard)
        }
    }
}

fn capture_geometry_matches(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    home: usize,
    geometry: [u64; 3],
    mut valid: Value,
) -> Value {
    for (i, expected) in geometry.into_iter().enumerate() {
        let actual = words.read(b, home + i + 1);
        let matches = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
        valid = b.ins().band(valid, matches);
    }
    valid
}

pub(super) enum VectorWindows {
    Register(RegisterBank),
    Stream {
        pair: StencilPair,
        returned: RegisterBank,
        split: Option<super::numeric_map_dots::cells::SplitLiteral>,
    },
}

/// Pin each map's selector at phase entry so the checked paths never consume
/// an unpublished intermediate. A proved pair can stream it directly.
pub(super) fn vector_windows(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    plan: &Plan,
    tail: &mech_engine::native_artifact::NativeTailLoop,
    banks: &BankViews,
    returned: usize,
    bounded: Value,
    pair_scope: Option<(&mech_engine::native_artifact::NativeBufferFrames, usize)>,
) -> Result<Option<VectorWindows>, NativeCompileError> {
    use crate::native_artifact::program::prepare::{
        captured_numeric::immutable_source_id, readonly_numeric::Operation,
    };
    if !cfg!(target_arch = "aarch64") || proof.arrays.len() != 2 {
        return Ok(None);
    }
    let maps = proof
        .actions
        .iter()
        .filter_map(|&(site, ref action)| {
            if let Operation::Map { replacement } = action {
                Some((site, replacement.as_ref()))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let &[first, second] = maps.as_slice() else {
        return Ok(None);
    };
    let [(producer_site, producer), (consumer_site, consumer)] = if first.1.target == returned {
        [second, first]
    } else {
        [first, second]
    };
    if consumer.target != returned
        || producer.target == returned
        || proof.actions.iter().any(|(_, action)| {
            !matches!(
                action,
                Operation::Map { .. }
                    | Operation::Frame
                    | Operation::Aggregate
                    | Operation::ArrayCopy
            )
        })
    {
        return Ok(None);
    }
    let mut required = BTreeMap::new();
    let mut windows = Vec::new();
    let mut range = None;
    for replacement in [producer, consumer] {
        let source = &replacement.source;
        if source.region.rectangle.is_some()
            || !source.shape_guards.is_empty()
            || !replacement.arrays.contains(&producer.target)
            || !replacement.arrays.contains(&consumer.target)
        {
            return Ok(None);
        }
        let Some((target, grid)) = fixed_grid(plan, replacement) else {
            return Ok(None);
        };
        for &(binding, extent) in &grid.bindings {
            if immutable_source_id(plan, tail, binding).is_err()
                || required
                    .insert(binding, extent)
                    .is_some_and(|before| before != extent)
            {
                return Ok(None);
            }
        }
        let (_, admitted) = child_views(
            b,
            words,
            shadow,
            plan,
            proof,
            &replacement.arrays,
            &source.region.matrices,
            None,
            Some(banks),
        )?;
        let [rows, columns] = source.extents;
        if admitted.len() != source.region.matrices.len()
            || admitted[target].geometry != [source.elements, rows, columns]
        {
            return Ok(None);
        }
        let Some(span) = super::numeric_map_dots::cells::register_window(&grid, &admitted, target)
        else {
            return Ok(None);
        };
        if replacement.target == producer.target {
            range = Some(span);
        }
        windows.push(grid);
    }
    let (first, count) = range.expect("proved register producer");
    let mut admit = bounded;
    for (binding, expected) in required {
        let current = words.read(b, binding as usize);
        let exact = b.ins().icmp_imm(IntCC::Equal, current, expected as i64);
        admit = b.ins().band(admit, exact);
    }
    if let Some((frames, terminal)) = pair_scope
        && let Some(pair) = StencilPair::derive(
            plan,
            frames,
            tail,
            proof,
            terminal,
            [(producer_site, producer), (consumer_site, consumer)],
            &windows,
        )
    {
        let base = words.read(b, shadow + proof.view(pair.returned));
        let returned = RegisterBank::bind(
            b,
            pair.returned,
            admit,
            base,
            8,
            pair.returned_cells(),
            pair.split_lanes(),
        );
        let split = pair.stage_split_literal(b);
        return Ok(Some(VectorWindows::Stream {
            pair,
            returned,
            split,
        }));
    }
    let base = words.read(b, shadow + proof.view(producer.target));
    Ok(Some(VectorWindows::Register(RegisterBank::bind(
        b,
        producer.target,
        admit,
        base,
        first,
        count,
        false,
    ))))
}

pub(super) enum FixedWindowEmission {
    Guarded,
    Exact,
}

/// A boundary split specialized to the admitted geometry and any current
/// selector binding. It writes only to the unpublished destination.
pub(super) fn emit_fixed_windows(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    replacement: &Replacement,
    plan: &Plan,
    banks: &BankViews,
    bounded: Option<Value>,
    exact: Option<&super::numeric_phase_magnitude::ExactScales>,
    registers: Option<&RegisterBank>,
    stencil_source: Option<(usize, Value)>,
    row_bands: Option<(&super::numeric_map_dots::cells::RowBands, usize)>,
    direct_only: bool,
    done: Block,
    miss: Block,
) -> Result<Option<FixedWindowEmission>, NativeCompileError> {
    let source = &replacement.source;
    let Some((target, mut grid)) = fixed_grid(plan, replacement) else {
        return Ok(None);
    };
    // A read-only capture can be used by one boundary path while the
    // interior reads only staged banks. Admit the capture's current span
    // once so the numerical rows can use the exact fixed-window schedule.
    let stable_captures = replacement
        .arrays
        .iter()
        .copied()
        .filter(|&array| {
            source.region.rectangle.is_some() && proof.arrays[array].immutable_capture()
        })
        .collect::<BTreeSet<_>>();
    let (_, mut admitted) = child_views(
        b,
        words,
        shadow,
        plan,
        proof,
        &replacement.arrays,
        &source.region.matrices,
        Some(&stable_captures),
        Some(banks),
    )?;
    if let Some((array, pointer)) = stencil_source {
        for view in &mut admitted {
            if replacement.arrays[view.index] == array {
                view.use_pointer(pointer);
            }
        }
    }
    let [rows, columns] = source.extents;
    if admitted.len() != source.region.matrices.len()
        || admitted[target].geometry != [source.elements, rows, columns]
    {
        return Ok(None);
    }
    let destination = words.read(b, shadow + proof.view(replacement.target));
    if !stable_captures.is_empty() {
        let destination_end = b.ins().iadd_imm(destination, (source.elements * 8) as i64);
        for view in &admitted {
            let array = replacement.arrays[view.index];
            if !stable_captures.contains(&array) {
                continue;
            }
            let home = shadow + proof.view(array);
            let pointer = words.read(b, home);
            let size = b.ins().iconst(types::I64, (view.geometry[0] * 8) as i64);
            let (end, overflow) = b.ins().uadd_overflow(pointer, size);
            let before = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, end, destination);
            let after = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, destination_end, pointer);
            let disjoint = b.ins().bor(before, after);
            let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            let address = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
            let valid = b.ins().band(disjoint, fits);
            let valid = b.ins().band(valid, address);
            let valid = capture_geometry_matches(b, words, home, view.geometry, valid);
            require(b, valid, miss);
        }
    }
    let captures = staged_captures(b, words, source);
    let ordinary = grid
        .bindings
        .split_first()
        .and_then(|(&(binding, extent), rest)| {
            let mut exact = b
                .ins()
                .icmp_imm(IntCC::Equal, captures[&binding], extent as i64);
            for &(id, n) in rest {
                let matches = b.ins().icmp_imm(IntCC::Equal, captures[&id], n as i64);
                exact = b.ins().band(exact, matches);
            }
            if direct_only || stencil_source.is_some() {
                // The unrestricted map could read a cell whose first writer
                // has not run. A shape miss restarts from the intact source.
                require(b, exact, miss);
                return None;
            }
            let selected = b.create_block();
            let ordinary = b.create_block();
            b.ins().brif(exact, selected, &[], ordinary, &[]);
            b.switch_to_block(selected);
            Some(ordinary)
        });
    // All staged banks are separate. The one equal view was proved to be
    // read only at the current cell even when the current bank alternates.
    let register_view = registers.and_then(|bank| {
        let index = replacement
            .arrays
            .iter()
            .position(|&array| array == bank.array)?;
        Some((bank, index))
    });
    let bounded = if let Some((bands, site)) = row_bands {
        let admitted_group = bounded.ok_or_else(|| backend("banded rows lost group admission"))?;
        let fast = b.create_block();
        let checked = b.create_block();
        b.set_cold_block(checked);
        b.ins().brif(admitted_group, fast, &[], checked, &[]);
        b.switch_to_block(fast);
        let index = bands.guard(b, words, shadow, proof, site, miss)?;
        let delayed = grid.windows.remove(index);
        if !grid.windows.is_empty() {
            super::numeric_map_dots::cells::emit_fixed_windows(
                b,
                plan,
                &source.region,
                &captures,
                &admitted,
                target,
                &grid,
                destination,
                None,
                None,
                None,
                miss,
            )?;
        }
        grid.windows.insert(index, delayed);
        if bands.last(site) {
            bands.emit(b, plan, miss)?;
        }
        b.ins().jump(done, &[]);
        // The admission bit is invariant for the whole group. A failed
        // scan therefore uses the original checked order at every site.
        b.switch_to_block(checked);
        None
    } else {
        bounded
    };
    super::numeric_map_dots::cells::emit_fixed_windows(
        b,
        plan,
        &source.region,
        &captures,
        &admitted,
        target,
        &grid,
        destination,
        bounded,
        exact,
        register_view,
        miss,
    )?;
    b.ins().jump(done, &[]);
    let result = if let Some(ordinary) = ordinary {
        b.switch_to_block(ordinary);
        FixedWindowEmission::Guarded
    } else {
        FixedWindowEmission::Exact
    };
    Ok(Some(result))
}

/// Evaluate every cell from the old view into its disjoint alternating bank.
pub(super) fn emit_alternating(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    replacement: &Replacement,
    plan: &Plan,
    controls: [bool; 3],
    banks: Option<&BankViews>,
    miss: Block,
) -> Result<(), NativeCompileError> {
    let source = &replacement.source;
    let target = replacement.target;
    let view = shadow + proof.view(target);
    let spare = shadow
        + proof
            .map_bank(target)
            .ok_or_else(|| backend("alternating map has no bank"))?;
    let old = words.read(b, view);
    let new = words.read(b, spare);
    let (matrices, admitted) = child_views(
        b,
        words,
        shadow,
        plan,
        proof,
        &replacement.arrays,
        &source.region.matrices,
        None,
        banks,
    )?;
    let matrices = FoldViews {
        words: &matrices,
        admitted: &admitted,
    };
    let captures = staged_captures(b, words, source);
    let first = words.read(b, source.first as usize);
    let count = b.ins().iconst(types::I64, source.count as i64);
    let bytes = b.ins().iconst(types::I64, (source.elements * 8) as i64);
    let [typed_folds, ordered_dots, affine_cells] = controls;
    super::numeric_phase_reductions::emit_region_with_selection(
        b,
        &source.region,
        plan,
        first,
        count,
        matrices,
        &captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        Some((new, bytes)),
        None,
        None,
        miss,
    )?;
    words.write(b, view, new);
    words.write(b, spare, old);
    Ok(())
}

pub(super) fn settle_alternating(
    b: &mut FunctionBuilder<'_>,
    current: Value,
    owned: Value,
    bytes: u32,
) -> Result<(), NativeCompileError> {
    let copy = b.create_block();
    let done = b.create_block();
    let temporary = b.ins().icmp(IntCC::NotEqual, current, owned);
    b.ins().brif(temporary, copy, &[], done, &[]);
    b.switch_to_block(copy);
    publish_complete(b, current, owned, 8, bytes, &mut Vec::new())?;
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    Ok(())
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    replacement: &Replacement,
    plan: &Plan,
    masked_maps: bool,
    selective_initialization: bool,
    compound_domains: bool,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    record_loops: bool,
    banks: Option<&BankViews>,
    miss: Block,
    slots: Option<&super::numeric_phase_reductions::SourceSlots<'_>>,
    published_mask: impl FnOnce(&mut FunctionBuilder<'_>, Value, Value, u8, u32),
) -> Result<MapEmission, NativeCompileError> {
    let source = &replacement.source;
    let mut loop_bounds = Vec::new();
    let target = replacement.target;
    let width = proof.arrays[target].width;
    if replacement.arrays.len() != source.region.matrices.len()
        || width != source.region.output_width
    {
        return Err(backend("phase map lost exact views or output width"));
    }
    let view = shadow + proof.view(target);
    let owned = proof.map_bank(target);
    if owned.is_none() {
        let private = words.read(b, shadow + proof.private_flag(target));
        let good = b.ins().icmp_imm(IntCC::NotEqual, private, 0);
        require(b, good, miss);
    }
    for (lane, expected) in [
        (1, source.elements),
        (2, source.extents[0]),
        (3, source.extents[1]),
    ] {
        let actual = words.read(b, view + lane);
        let good = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
        require(b, good, miss);
    }
    if let Some(bank) = owned {
        let pointer = words.read(b, shadow + bank);
        let good = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
        require(b, good, miss);
    }
    let first = words.read(b, source.first as usize);
    let last = words.read(b, source.last as usize);
    let (mut count, overflow) = b.ins().usub_overflow(last, first);
    let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    require(b, good, miss);
    if source.inclusive {
        let one = b.ins().iconst(types::I64, 1);
        let (next, overflow) = b.ins().uadd_overflow(count, one);
        count = next;
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, good, miss);
    }
    let good = b.ins().icmp_imm(IntCC::Equal, count, source.count as i64);
    require(b, good, miss);
    // The equality guard above proves this exact fixed source cardinality.
    let count = b.ins().iconst(types::I64, source.count as i64);
    let bytes = source
        .elements
        .checked_mul(u64::from(width))
        .and_then(|n| u32::try_from(n).ok())
        .filter(|&n| n > 0 && n <= 65536)
        .ok_or_else(|| backend("phase map lost finite scratch geometry"))?;
    let scratch = if let Some(slots) = slots {
        slots.scratch(b, bytes)?
    } else {
        let slot =
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3));
        b.ins().stack_addr(types::I64, slot, 0)
    };
    let capacity = b.ins().iconst(types::I64, i64::from(bytes));
    let (matrices, admitted) = child_views(
        b,
        words,
        shadow,
        plan,
        proof,
        &replacement.arrays,
        &source.region.matrices,
        None,
        banks,
    )?;
    let matrices = FoldViews {
        words: &matrices,
        admitted: &admitted,
    };
    let captures = source
        .region
        .captures
        .iter()
        .map(|&v| (v, words.read(b, v as usize)))
        .collect::<BTreeMap<_, _>>();
    let mask = if masked_maps {
        crate::native_artifact::program::prepare::numeric_phase::masks::Mask::derive(
            plan,
            proof,
            replacement,
        )
    } else {
        None
    };
    let domain = if masked_maps && compound_domains {
        crate::native_artifact::program::prepare::numeric_phase::masks::domains::Domain::derive(
            plan,
            proof,
            replacement,
        )
        .filter(|domain| domain.strictly_refines(mask.as_ref()))
    } else {
        None
    };
    let identity = domain
        .as_ref()
        .map(|domain| domain.base())
        .or_else(|| mask.as_ref().map(|mask| mask.base()));
    let mut whole_output_initialized = None;
    let old = if let Some(identity) = identity {
        // The source proof uses literal one-based coordinates. Check the
        // actual current first word too, not only the range cardinality.
        let one = b.ins().icmp_imm(IntCC::Equal, first, 1);
        require(b, one, miss);
        let base_view = shadow + proof.view(identity);
        for (lane, expected) in [
            (1, source.elements),
            (2, source.extents[0]),
            (3, source.extents[1]),
        ] {
            let actual = words.read(b, base_view + lane);
            let good = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
            require(b, good, miss);
        }
        let old = words.read(b, base_view);
        span(b, old, bytes, miss);
        let size = b.ins().iconst(types::I64, i64::from(bytes));
        let old_end = b.ins().iadd(old, size);
        let scratch_end = b.ins().iadd(scratch, size);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, old_end, scratch);
        let after = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, scratch_end, old);
        let disjoint = b.ins().bor(before, after);
        require(b, disjoint, miss);
        if selective_initialization {
            // The body reads only the captured immutable source views. When
            // selected publication targets the identity source itself, no
            // scratch complement will be read. Keep the complete capacity and
            // bounds/disjointness guards, but omit this dead copy pass.
            let destination = words.read(b, owned.map_or(view, |bank| shadow + bank));
            let different = b.ins().icmp(IntCC::NotEqual, destination, old);
            let initialize = b.create_block();
            let ready = b.create_block();
            b.ins().brif(different, initialize, &[], ready, &[]);
            b.switch_to_block(initialize);
            initialize_scratch(b, old, scratch, bytes, width, &mut loop_bounds)?;
            b.ins().jump(ready, &[]);
            b.switch_to_block(ready);
            whole_output_initialized = Some(different);
        } else {
            initialize_scratch(b, old, scratch, bytes, width, &mut loop_bounds)?;
        }
        Some(old)
    } else {
        None
    };
    let selection = if let Some(domain) = &domain {
        Some(super::numeric_map::selection::Selection::compound(
            b,
            domain,
            mask.as_ref(),
            &captures,
        )?)
    } else {
        mask.as_ref()
            .map(|mask| super::numeric_map::selection::Selection::new(b, mask, &captures))
            .transpose()?
    };
    if record_loops {
        let (_, region_loops) = super::numeric_phase_reductions::emit_region_recorded(
            b,
            &source.region,
            plan,
            first,
            count,
            matrices,
            &captures,
            typed_folds,
            ordered_dots,
            affine_cells,
            Some((scratch, capacity)),
            selection.as_ref(),
            whole_output_initialized,
            source.count,
            miss,
            slots,
        )?;
        loop_bounds.extend(region_loops);
    } else {
        super::numeric_phase_reductions::emit_region_with_selection(
            b,
            &source.region,
            plan,
            first,
            count,
            matrices,
            &captures,
            typed_folds,
            ordered_dots,
            affine_cells,
            Some((scratch, capacity)),
            selection.as_ref(),
            whole_output_initialized,
            miss,
        )?;
    }
    // The complete checked map succeeded. No fallible source operation or
    // helper occurs after the first destination store, so reverse/overlapping
    // source reads observe the entire old vector and failures publish nothing.
    let base = words.read(b, owned.map_or(view, |bank| shadow + bank));
    if let (Some(selection), Some(old)) = (&selection, old) {
        span(b, base, bytes, miss);
        let partial = b.create_block();
        let full = b.create_block();
        let published = b.create_block();
        let current = b.ins().icmp(IntCC::Equal, base, old);
        b.ins().brif(current, partial, &[], full, &[]);
        b.switch_to_block(partial);
        publish_selected(
            b,
            selection,
            scratch,
            base,
            width,
            source.elements,
            &mut loop_bounds,
        )?;
        b.ins().jump(published, &[]);
        b.switch_to_block(full);
        if let Some(initialized) = whole_output_initialized {
            // Recheck after checked evaluation and before any publication.
            // A skipped initialization can never reach complete publication,
            // even if a future body implementation changes its destination.
            require(b, initialized, miss);
        }
        publish_complete(b, scratch, base, width, bytes, &mut loop_bounds)?;
        b.ins().jump(published, &[]);
        b.switch_to_block(published);
        // Observe only the committed path. Reuse the actual selection and
        // publication predicate rather than deriving either from the mask again.
        published_mask(b, selection.count(), current, width, bytes);
    } else {
        publish_complete(b, scratch, base, width, bytes, &mut loop_bounds)?;
    }
    if owned.is_some() {
        words.write(b, view, base);
        let one = b.ins().iconst(types::I64, 1);
        words.write(b, shadow + proof.private_flag(target), one);
    }
    Ok(MapEmission {
        source_selector: mask
            .as_ref()
            .map_or(source.region.header, |mask| mask.selector()),
        mask: mask.map(|mask| {
            (mask.selector(), match mask.axis() {
            crate::native_artifact::program::prepare::numeric_phase::masks::Axis::Row => 0,
            crate::native_artifact::program::prepare::numeric_phase::masks::Axis::Column => 1,
        })
        }),
        guarded_initialization_bytes: (identity.is_some() && selective_initialization)
            .then_some(bytes),
        compound: domain.map(|domain| (domain.base(), domain.description())),
        loop_bounds,
    })
}

/// One common numerical body consumes these already established views.
struct TransactionInputs {
    first: cranelift_codegen::ir::Value,
    count: cranelift_codegen::ir::Value,
    bytes: u32,
    destination: cranelift_codegen::ir::Value,
    destination_end: cranelift_codegen::ir::Value,
    old: cranelift_codegen::ir::Value,
    initialized: cranelift_codegen::ir::Value,
}

/// Original target validation is shared by the ordinary transactional route
/// and the first-use edge. It does not perform a source debit or mutation.
fn checked_transaction_inputs(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    replacement: &Replacement,
    staged_owner: bool,
    miss: Block,
) -> Result<TransactionInputs, NativeCompileError> {
    let source = &replacement.source;
    let target = replacement.target;
    let width = proof.arrays[target].width;
    let view = shadow + proof.view(target);
    let bank = proof
        .map_bank(target)
        .ok_or_else(|| backend("transactional map lacks bank"))?;
    let destination = words.read(b, shadow + bank);
    for (lane, expected) in [
        (1, source.elements),
        (2, source.extents[0]),
        (3, source.extents[1]),
    ] {
        let actual = words.read(b, view + lane);
        let valid = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
        require(b, valid, miss);
    }
    let first = words.read(b, source.first as usize);
    let last = words.read(b, source.last as usize);
    let valid = b.ins().icmp_imm(IntCC::Equal, first, 1);
    require(b, valid, miss);
    let (mut count, overflow) = b.ins().usub_overflow(last, first);
    let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    require(b, good, miss);
    if source.inclusive {
        let one = b.ins().iconst(types::I64, 1);
        let (next, overflow) = b.ins().uadd_overflow(count, one);
        count = next;
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, good, miss);
    }
    let good = b.ins().icmp_imm(IntCC::Equal, count, source.count as i64);
    require(b, good, miss);
    let count = b.ins().iconst(types::I64, source.count as i64);
    let bytes = source
        .elements
        .checked_mul(u64::from(width))
        .and_then(|n| u32::try_from(n).ok())
        .filter(|&n| n > 0 && (staged_owner || !source.requires_private_bank()))
        .ok_or_else(|| backend("transactional map lost bounded geometry"))?;
    span(b, destination, bytes, miss);
    let bytes_word = b.ins().iconst(types::I64, i64::from(bytes));
    let destination_end = b.ins().iadd(destination, bytes_word);
    let old = words.read(b, view);
    span(b, old, bytes, miss);
    let old_end = b.ins().iadd(old, bytes_word);
    let equal = b.ins().icmp(IntCC::Equal, old, destination);
    let before = b
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, old_end, destination);
    let after = b
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, destination_end, old);
    let disjoint = b.ins().bor(before, after);
    let permitted = b.ins().bor(equal, disjoint);
    require(b, permitted, miss);
    // The current view must agree with the bank ownership state. In
    // particular, a first write cannot assume uninitialized bank contents.
    let private = words.read(b, shadow + proof.private_flag(target));
    let is_private = b.ins().icmp_imm(IntCC::NotEqual, private, 0);
    let coherent = b.ins().icmp(IntCC::Equal, is_private, equal);
    require(b, coherent, miss);
    Ok(TransactionInputs {
        first,
        count,
        bytes,
        destination,
        destination_end,
        old,
        initialized: equal,
    })
}

/// Emit the selected same-cell map into an already admitted private bank.
/// The enclosing whole-phase transaction owns rollback of every miss, and the
/// caller has charged this exact source action before entering this routine.
pub(super) fn emit_transactional(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    replacement: &Replacement,
    plan: &Plan,
    mask: &crate::native_artifact::program::prepare::numeric_phase::masks::Mask,
    same_cell: &super::numeric_map_dots::SameCell<'_>,
    dirty: cranelift_frontend::Variable,
    first_use: Option<
        &crate::native_artifact::program::prepare::numeric_transaction::FirstUseMapFacts,
    >,
    typed_folds: bool,
    ordered_dots: bool,
    affine_cells: bool,
    banks: Option<&BankViews>,
    miss: Block,
    slots: Option<&super::numeric_phase_reductions::SourceSlots<'_>>,
) -> Result<MapEmission, NativeCompileError> {
    let source = &replacement.source;
    let mut loop_bounds = Vec::new();
    let target = replacement.target;
    let width = proof.arrays[target].width;
    let view = shadow + proof.view(target);
    let inputs = if let Some(fact) = first_use {
        if fact.target != target
            || fact.first != 1
            || fact.count != source.count
            || fact.elements != source.elements
            || fact.extents != source.extents
            || fact.width != width
            || fact.bytes == 0
        {
            return Err(backend("transactional first-use facts differ from source"));
        }
        let bank = proof
            .map_bank(target)
            .ok_or_else(|| backend("transactional map lacks bank"))?;
        let destination = words.read(b, shadow + bank);
        let old = words.read(b, view);
        let bytes_word = b.ins().iconst(types::I64, i64::from(fact.bytes));
        let destination_end = b.ins().iadd(destination, bytes_word);
        let first = b.ins().iconst(types::I64, fact.first as i64);
        let count = b.ins().iconst(types::I64, fact.count as i64);
        let private = words.read(b, shadow + proof.private_flag(target));
        let initialized = b.ins().icmp_imm(IntCC::NotEqual, private, 0);
        let establish = b.create_block();
        let established = b.create_block();
        b.ins().brif(initialized, established, &[], establish, &[]);
        b.switch_to_block(establish);
        // The first mutation still observes and checks its original owner.
        // Every later private-state setter is this source site's checked success.
        checked_transaction_inputs(b, words, shadow, proof, replacement, false, miss)?;
        b.ins().jump(established, &[]);
        b.switch_to_block(established);
        TransactionInputs {
            first,
            count,
            bytes: fact.bytes,
            destination,
            destination_end,
            old,
            initialized,
        }
    } else {
        checked_transaction_inputs(b, words, shadow, proof, replacement, false, miss)?
    };
    let TransactionInputs {
        first,
        count,
        bytes,
        destination,
        destination_end,
        old,
        initialized,
    } = inputs;
    let (matrices, admitted) = child_views(
        b,
        words,
        shadow,
        plan,
        proof,
        &replacement.arrays,
        &source.region.matrices,
        None,
        banks,
    )?;
    // No distinct current source view may alias a bank that is about to change.
    for (index, &array) in replacement.arrays.iter().enumerate() {
        if array == target {
            continue;
        }
        let [pointer, length, _, _] = matrices[index];
        let nonnull = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
        require(b, nonnull, miss);
        let width = b
            .ins()
            .iconst(types::I64, i64::from(proof.arrays[array].width));
        let (length, overflow) = b.ins().umul_overflow(length, width);
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, good, miss);
        let (end, overflow) = b.ins().uadd_overflow(pointer, length);
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, good, miss);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, end, destination);
        let after = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, destination_end, pointer);
        let good = b.ins().bor(before, after);
        require(b, good, miss);
    }
    // The transaction owns this bank before the first copy/store. Its
    // independent dirty bit must survive even a partial checked map miss.
    let dirty_value = b.ins().iconst(types::I64, 1);
    b.def_var(dirty, dirty_value);
    let initialize = b.create_block();
    let ready = b.create_block();
    b.ins().brif(initialized, ready, &[], initialize, &[]);
    b.switch_to_block(initialize);
    initialize_scratch(b, old, destination, bytes, width, &mut loop_bounds)?;
    b.ins().jump(ready, &[]);
    b.switch_to_block(ready);
    let captures = source
        .region
        .captures
        .iter()
        .map(|&value| (value, words.read(b, value as usize)))
        .collect::<BTreeMap<_, _>>();
    let selection = super::numeric_map::selection::Selection::new(b, mask, &captures)?;
    let capacity = b.ins().iconst(types::I64, i64::from(bytes));
    let initialized = b.ins().iconst(types::I64, 1);
    let (_, cell_loops) = super::numeric_phase_reductions::emit_region_transactional(
        b,
        &source.region,
        plan,
        first,
        count,
        FoldViews {
            words: &matrices,
            admitted: &admitted,
        },
        &captures,
        typed_folds,
        ordered_dots,
        affine_cells,
        Some((destination, capacity)),
        Some(&selection),
        Some(initialized),
        same_cell,
        miss,
        slots,
    )?;
    loop_bounds.extend(cell_loops);
    words.write(b, view, destination);
    let one = b.ins().iconst(types::I64, 1);
    words.write(b, shadow + proof.private_flag(target), one);
    Ok(MapEmission {
        mask: Some((
            mask.selector(),
            match mask.axis() {
                crate::native_artifact::program::prepare::numeric_phase::masks::Axis::Row => 0,
                crate::native_artifact::program::prepare::numeric_phase::masks::Axis::Column => 1,
            },
        )),
        source_selector: mask.selector(),
        guarded_initialization_bytes: Some(bytes),
        compound: None,
        loop_bounds,
    })
}

/// Mark an ordinary speculative publication before its first possible store.
/// Validate the fresh bank span first so rollback can always clear it safely.
pub(super) fn mark_transaction_bank(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    target: usize,
    dirty: cranelift_frontend::Variable,
    miss: Block,
) -> Result<(), NativeCompileError> {
    let bank = proof
        .map_bank(target)
        .ok_or_else(|| backend("transactional map lacks bank"))?;
    let array = &proof.arrays[target];
    let elements = proof
        .map_banks
        .iter()
        .find(|item| item.array == target)
        .ok_or_else(|| backend("transactional map lacks bank geometry"))?
        .elements;
    let bytes = elements
        .checked_mul(u64::from(array.width))
        .and_then(|n| u32::try_from(n).ok())
        .filter(|&n| n > 0 && n <= 65536)
        .ok_or_else(|| backend("transactional bank lost bounded geometry"))?;
    let pointer = words.read(b, shadow + bank);
    span(b, pointer, bytes, miss);
    let one = b.ins().iconst(types::I64, 1);
    b.def_var(dirty, one);
    Ok(())
}

/// Restore a dirtied fresh bank to its exact all-zero allocation state. The
/// caller attributes this bounded loop to the map that dirtied the bank.
pub(super) fn reset_dirty_bank(
    b: &mut FunctionBuilder<'_>,
    pointer: cranelift_codegen::ir::Value,
    dirty: cranelift_frontend::Variable,
    elements: u64,
    width: u8,
) -> Result<(Block, Block, Block, Block), NativeCompileError> {
    let bytes = elements
        .checked_mul(u64::from(width))
        .filter(|&n| n > 0 && n <= 65536)
        .ok_or_else(|| backend("transactional bank reset lost bounded geometry"))?;
    let _ = bytes;
    let clear = b.create_block();
    let header = b.create_block();
    let body = b.create_block();
    let done = b.create_block();
    b.append_block_param(header, types::I64);
    let marked = b.use_var(dirty);
    let marked = b.ins().icmp_imm(IntCC::NotEqual, marked, 0);
    b.ins().brif(marked, clear, &[], done, &[]);
    b.switch_to_block(clear);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(header, &[zero.into()]);
    b.switch_to_block(header);
    let ordinal = b.block_params(header)[0];
    let more = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, ordinal, elements as i64);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let offset = b.ins().imul_imm(ordinal, i64::from(width));
    let address = b.ins().iadd(pointer, offset);
    let zero = b.ins().iconst(cell_type(width)?, 0);
    b.ins().store(MemFlags::new(), zero, address, 0);
    let next = b.ins().iadd_imm(ordinal, 1);
    b.ins().jump(header, &[next.into()]);
    b.switch_to_block(done);
    Ok((clear, header, body, done))
}

fn span(
    b: &mut FunctionBuilder<'_>,
    pointer: cranelift_codegen::ir::Value,
    bytes: u32,
    miss: Block,
) {
    let nonnull = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
    require(b, nonnull, miss);
    let size = b.ins().iconst(types::I64, i64::from(bytes));
    let (_, overflow) = b.ins().uadd_overflow(pointer, size);
    let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    require(b, good, miss);
}
fn cell_type(width: u8) -> Result<cranelift_codegen::ir::Type, NativeCompileError> {
    Ok(match width {
        1 => types::I8,
        2 => types::I16,
        4 => types::I32,
        8 => types::I64,
        _ => return Err(backend("masked map lost its exact cell width")),
    })
}
pub(super) fn initialize_scratch(
    b: &mut FunctionBuilder<'_>,
    source: cranelift_codegen::ir::Value,
    scratch: cranelift_codegen::ir::Value,
    bytes: u32,
    width: u8,
    loops: &mut Vec<super::numeric_transaction::LoopBound>,
) -> Result<(), NativeCompileError> {
    // Same existing full scratch capacity; integer vectors preserve every bit
    // including NaNs and signed zeros. Both complete spans are disjoint.
    let packed = bytes / 16 * 16;
    if packed != 0 {
        let copy = b.create_block();
        let done = b.create_block();
        b.append_block_param(copy, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(copy, &[zero.into()]);
        b.switch_to_block(copy);
        let offset = b.block_params(copy)[0];
        let input = b.ins().iadd(source, offset);
        let output = b.ins().iadd(scratch, offset);
        let bits = b.ins().load(types::I8X16, MemFlags::new(), input, 0);
        b.ins().store(MemFlags::new(), bits, output, 0);
        let next = b.ins().iadd_imm(offset, 16);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, i64::from(packed));
        b.ins().brif(more, copy, &[next.into()], done, &[]);
        loops.push(super::numeric_transaction::LoopBound {
            header: copy,
            latches: [copy].into_iter().collect(),
            maximum: u64::from(packed / 16),
        });
        b.switch_to_block(done);
    }
    for offset in (packed..bytes).step_by(width as usize) {
        let bits = b
            .ins()
            .load(cell_type(width)?, MemFlags::new(), source, offset as i32);
        b.ins().store(MemFlags::new(), bits, scratch, offset as i32);
    }
    Ok(())
}
fn publish_selected(
    b: &mut FunctionBuilder<'_>,
    selection: &super::numeric_map::selection::Selection,
    scratch: cranelift_codegen::ir::Value,
    base: cranelift_codegen::ir::Value,
    width: u8,
    maximum: u64,
    loops: &mut Vec<super::numeric_transaction::LoopBound>,
) -> Result<(), NativeCompileError> {
    let head = b.create_block();
    let body = b.create_block();
    let done = b.create_block();
    b.append_block_param(head, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let ordinal = b.block_params(head)[0];
    let more = b
        .ins()
        .icmp(IntCC::UnsignedLessThan, ordinal, selection.count());
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let index = selection.output_index(b, ordinal);
    let offset = b.ins().imul_imm(index, i64::from(width));
    let input = b.ins().iadd(scratch, offset);
    let output = b.ins().iadd(base, offset);
    let bits = b.ins().load(cell_type(width)?, MemFlags::new(), input, 0);
    b.ins().store(MemFlags::new(), bits, output, 0);
    let next = b.ins().iadd_imm(ordinal, 1);
    b.ins().jump(head, &[next.into()]);
    loops.push(super::numeric_transaction::LoopBound {
        header: head,
        latches: [body].into_iter().collect(),
        maximum,
    });
    b.switch_to_block(done);
    Ok(())
}

/// The selected compact result is already complete in separate scratch.
/// Transfer these disjoint row spans in backing order. All source reads and
/// checks finished before entry, so publication cannot cross a failure edge.
pub(super) fn publish_compact_selected_rows(
    b: &mut FunctionBuilder<'_>,
    selection: &super::numeric_map::selection::Selection,
    scratch: cranelift_codegen::ir::Value,
    base: cranelift_codegen::ir::Value,
    columns: u64,
) {
    let windows = selection.windows(b);
    copy_rectangles(b, scratch, base, columns, windows);
}

/// Copy exactly the initialized row windows. Either an empty row range or
/// an empty column range must issue no loads and no stores.
pub(super) fn copy_rectangles(
    b: &mut FunctionBuilder<'_>,
    scratch: Value,
    base: Value,
    columns: u64,
    windows: impl IntoIterator<Item = ([Value; 2], [Value; 2])>,
) {
    let row_stride = columns as i64 * 8;
    for ([first_column, first_row], [column_count, row_count]) in windows {
        let row_offset = b.ins().imul_imm(first_row, row_stride);
        let column_offset = b.ins().imul_imm(first_column, 8);
        let first = b.ins().iadd(row_offset, column_offset);
        let row_bytes = b.ins().imul_imm(column_count, 8);
        let packed_bytes = b.ins().band_imm(row_bytes, -16);
        let has_vectors = b.ins().icmp_imm(IntCC::NotEqual, packed_bytes, 0);
        let has_tail = b.ins().icmp(IntCC::NotEqual, row_bytes, packed_bytes);
        let rows = b.create_block();
        let vectors = b.create_block();
        let tail = b.create_block();
        let scalar = b.create_block();
        let advance = b.create_block();
        let done = b.create_block();
        b.append_block_param(rows, types::I64);
        b.append_block_param(rows, types::I64);
        b.append_block_param(vectors, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        let any_rows = b.ins().icmp_imm(IntCC::NotEqual, row_count, 0);
        let any_columns = b.ins().icmp_imm(IntCC::NotEqual, column_count, 0);
        let nonempty = b.ins().band(any_rows, any_columns);
        b.ins()
            .brif(nonempty, rows, &[first.into(), row_count.into()], done, &[]);
        b.switch_to_block(rows);
        let row_offset = b.block_params(rows)[0];
        let remaining = b.block_params(rows)[1];
        let source = b.ins().iadd(scratch, row_offset);
        let target = b.ins().iadd(base, row_offset);
        b.ins()
            .brif(has_vectors, vectors, &[zero.into()], tail, &[]);
        b.switch_to_block(vectors);
        let offset = b.block_params(vectors)[0];
        let input = b.ins().iadd(source, offset);
        let output = b.ins().iadd(target, offset);
        let words = b.ins().load(types::I8X16, MemFlags::new(), input, 0);
        b.ins().store(MemFlags::new(), words, output, 0);
        let next = b.ins().iadd_imm(offset, 16);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, packed_bytes);
        b.ins().brif(more, vectors, &[next.into()], tail, &[]);
        b.switch_to_block(tail);
        b.ins().brif(has_tail, scalar, &[], advance, &[]);
        b.switch_to_block(scalar);
        let input = b.ins().iadd(source, packed_bytes);
        let output = b.ins().iadd(target, packed_bytes);
        let word = b.ins().load(types::I64, MemFlags::new(), input, 0);
        b.ins().store(MemFlags::new(), word, output, 0);
        b.ins().jump(advance, &[]);
        b.switch_to_block(advance);
        let next = b.ins().iadd_imm(row_offset, row_stride);
        let remaining = b.ins().iadd_imm(remaining, -1);
        b.ins()
            .brif(remaining, rows, &[next.into(), remaining.into()], done, &[]);
        b.switch_to_block(done);
    }
}

fn publish_complete(
    b: &mut FunctionBuilder<'_>,
    scratch: cranelift_codegen::ir::Value,
    base: cranelift_codegen::ir::Value,
    width: u8,
    bytes: u32,
    loops: &mut Vec<super::numeric_transaction::LoopBound>,
) -> Result<(), NativeCompileError> {
    let copy = b.create_block();
    let done = b.create_block();
    b.append_block_param(copy, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(copy, &[zero.into()]);
    b.switch_to_block(copy);
    let offset = b.block_params(copy)[0];
    let input = b.ins().iadd(scratch, offset);
    let output = b.ins().iadd(base, offset);
    let ty = match width {
        1 => types::I8,
        2 => types::I16,
        4 => types::I32,
        8 => types::I64,
        _ => return Err(backend("phase map lost its typed scalar width")),
    };
    let cell = b.ins().load(ty, MemFlags::new(), input, 0);
    b.ins().store(MemFlags::new(), cell, output, 0);
    let next = b.ins().iadd_imm(offset, i64::from(width));
    let more = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, next, i64::from(bytes));
    b.ins().brif(more, copy, &[next.into()], done, &[]);
    loops.push(super::numeric_transaction::LoopBound {
        header: copy,
        latches: [copy].into_iter().collect(),
        maximum: u64::from(bytes) / u64::from(width),
    });
    b.switch_to_block(done);
    Ok(())
}

/// Each source summary retains its own debit. Only the last use lowers
/// the reduction, after all input and destination guards have succeeded.
pub(super) fn emit_projection_consumers(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    group: &crate::native_artifact::program::prepare::numeric_phase::projection_consumers::ReductionGroup,
    dirty: Option<&BTreeMap<usize, cranelift_frontend::Variable>>,
    defer_residual: bool,
    miss: Block,
) -> Result<MapEmission, NativeCompileError> {
    use super::projection_schedule::{AdmittedProjection, RowDestination};
    use crate::native_artifact::program::prepare::{
        numeric_phase::projection_consumers::Columns,
        readonly_numeric::{ArrayStorage, Operation},
    };
    use cranelift_codegen::ir::types::I64;

    let reduction = &group.reduction;
    let source = |at| match proof.action(at) {
        Some(Operation::Map { replacement }) => Ok(replacement.as_ref()),
        _ => Err(backend("reduction lost its source map")),
    };
    let checked_index = |b: &mut FunctionBuilder<'_>, word, height: u64| {
        let index = words.read(b, word as usize);
        let offset = b.ins().iadd_imm(index, -1);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, offset, height as i64);
        require(b, fits, miss);
        index
    };
    let pivot = match reduction.domain {
        Columns::All => b.ins().iconst(I64, 0),
        Columns::After(word) => checked_index(b, word, reduction.columns),
    };
    // Views inside a phase use [base, elements, rows, columns]. Immutable
    // captures need no speculative bank. A phase-local producer must have
    // actually established its current view before the first read.
    let readable = |b: &mut FunctionBuilder<'_>, root, rows: u64, columns: u64| {
        let view = shadow + proof.view(root);
        let base = words.read(b, view);
        for (lane, n) in [(1, rows * columns), (2, rows), (3, columns)] {
            let actual = words.read(b, view + lane);
            let good = b.ins().icmp_imm(IntCC::Equal, actual, n as i64);
            require(b, good, miss);
        }
        if matches!(proof.arrays[root].storage, ArrayStorage::PhaseLocal { .. }) {
            let bank = words.read(b, shadow + proof.map_bank(root).expect("proved local bank"));
            let same = b.ins().icmp(IntCC::Equal, base, bank);
            require(b, same, miss);
        }
        let bytes = rows * columns * 8;
        let valid = super::numeric_view_admission::span_fits(b, base, bytes);
        require(b, valid, miss);
        [base, b.ins().iadd_imm(base, bytes as i64)]
    };
    let factor = readable(b, reduction.factor, reduction.rows, 1);
    let mut immutable = vec![factor];
    let mut outputs = Vec::new();
    let data = if let Some(update) = &group.mutation {
        let a = checked_transaction_inputs(
            b,
            words,
            shadow,
            proof,
            source(update.site)?,
            dirty.is_none(),
            miss,
        )?;
        let base = a.destination;
        outputs.push((reduction.data, a));
        base
    } else {
        let view = readable(b, reduction.data, reduction.rows, reduction.columns);
        immutable.push(view);
        view[0]
    };
    let mut stores = Vec::new();
    for store in &group.stores {
        let picked = checked_transaction_inputs(
            b,
            words,
            shadow,
            proof,
            source(store.site)?,
            dirty.is_none(),
            miss,
        )?;
        let row = checked_index(b, store.row, store.height);
        let diagonal = store.diagonal.map(|word| {
            let bits = words.read(b, word as usize);
            b.ins().bitcast(types::F64, MemFlags::new(), bits)
        });
        stores.push(RowDestination {
            base: picked.destination,
            row,
            diagonal,
        });
        outputs.push((store.target, picked));
    }
    // A destination must not overwrite another destination's inherited
    // cells, even when that other bank has not yet been initialized.
    let disjoint = |b: &mut FunctionBuilder<'_>, [lo, hi]: [Value; 2], [start, end]: [Value; 2]| {
        let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, hi, start);
        let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, lo);
        let valid = b.ins().bor(before, after);
        require(b, valid, miss);
    };
    for (i, (_, dest)) in outputs.iter().enumerate() {
        let span = [dest.destination, dest.destination_end];
        for &input in &immutable {
            disjoint(b, span, input);
        }
        for (j, (_, other)) in outputs.iter().enumerate() {
            if i < j {
                disjoint(b, span, [other.destination, other.destination_end]);
            }
            if i != j {
                let end = b.ins().iadd_imm(other.old, i64::from(other.bytes));
                disjoint(b, span, [other.old, end]);
            }
        }
    }
    let mut loops = Vec::new();
    let one = b.ins().iconst(I64, 1);
    for (root, picked) in &outputs {
        if let Some(dirty) = dirty {
            b.def_var(dirty[root], one);
        }
        // Large destinations must already be the current staged bank.
        // They never use an unbudgeted scratch copy, even on a guard miss.
        if (defer_residual && *root == reduction.data)
            || u64::from(picked.bytes) > crate::native_artifact::program::prepare::numeric_phase::matrix_maps::SCRATCH_LIMIT
        {
            require(b, picked.initialized, miss);
            continue;
        }
        let copy = b.create_block();
        let initialized = b.create_block();
        b.ins()
            .brif(picked.initialized, initialized, &[], copy, &[]);
        b.switch_to_block(copy);
        initialize_scratch(
            b,
            picked.old,
            picked.destination,
            picked.bytes,
            8,
            &mut loops,
        )?;
        b.ins().jump(initialized, &[]);
        b.switch_to_block(initialized);
    }
    let schedule = AdmittedProjection {
        q: factor[0],
        a: data,
        a_output: None,
        stores,
        pivot,
        rows: reduction.rows,
        columns: reduction.columns,
        q_is_left_operand: reduction.factor_first,
        update: group.mutation.as_ref().map(|m| &m.expression),
    };
    loops.extend(if defer_residual {
        schedule.emit_deferred_residual(b, miss, None)
    } else {
        schedule.emit(b, miss)
    });
    for (root, picked) in outputs {
        words.write(b, shadow + proof.view(root), picked.destination);
        words.write(b, shadow + proof.private_flag(root), one);
    }
    Ok(MapEmission {
        mask: None,
        source_selector: source(group.last)?.source.region.header,
        guarded_initialization_bytes: None,
        compound: None,
        loop_bounds: loops,
    })
}

// Both the metered whole-root transaction and the compact source interval
// supply initialized private destinations. Checked arithmetic can touch these
// banks before returning to ordinary source without exposing any mutation.
fn admitted_projection(
    group: &crate::native_artifact::program::prepare::numeric_phase::projection_consumers::ProjectionConsumers,
    q: Value,
    a: Value,
    a_output: Option<Value>,
    r: Value,
    pivot: Value,
    norm: Value,
) -> super::projection_schedule::AdmittedProjection<'_> {
    super::projection_schedule::AdmittedProjection {
        q,
        a,
        a_output,
        stores: vec![super::projection_schedule::RowDestination {
            base: r,
            row: pivot,
            diagonal: Some(norm),
        }],
        pivot,
        rows: group.rows,
        columns: group.columns,
        q_is_left_operand: group.normalized_is_left_operand,
        update: Some(&group.update),
    }
}

pub(in crate::native_artifact::program) fn emit_compact_projection_consumers(
    b: &mut FunctionBuilder<'_>,
    group: &crate::native_artifact::program::prepare::numeric_phase::projection_consumers::ProjectionConsumers,
    q: Value,
    a: Value,
    a_output: Value,
    r: Value,
    pivot: Value,
    norm: Value,
    miss: Block,
    record: impl FnMut(&mut FunctionBuilder<'_>, Value, bool),
) -> bool {
    admitted_projection(group, q, a, Some(a_output), r, pivot, norm).emit_exclusive(b, miss, record)
}

/// Publish only source-proved identity-mask changes from a completed compact
/// transaction. The previous owner is both exclusive and dead on this edge.
pub(in crate::native_artifact::program) fn publish_compact_mask(
    b: &mut FunctionBuilder<'_>,
    mask: &crate::native_artifact::program::prepare::numeric_phase::masks::Mask,
    captures: &BTreeMap<u32, Value>,
    scratch: Value,
    old: Value,
) -> Result<Value, NativeCompileError> {
    let selected = super::numeric_map::selection::Selection::new(b, mask, captures)?;
    publish_compact_selected_rows(b, &selected, scratch, old, mask.columns());
    Ok(selected.count())
}
