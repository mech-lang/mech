//! Source-closed ordered reductions over two row-major slices. The compact
//! caller owns the same current checked views through the private numeric phase.
use super::{fold_count, require};
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::{
    codegen::{
        numeric_map::fixed_geometry, numeric_map_dots::paired_terms,
        numeric_product_epilogues::finite,
    },
    compact::PrivatePhase,
    prepare::{
        numeric_maps::dots::{Dot, Expr},
        numeric_phase::Fold,
        readonly_numeric::{ArrayStorage, Operation, Proof},
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeProgramArtifactPlan;
use std::collections::BTreeMap;

/// Collect exact view requirements for fixed carriers and immutable captures.
/// Incompatible requirements keep their existing checks at the fold.
pub(in crate::native_artifact) fn fixed_row_fold_spans(
    plan: &NativeProgramArtifactPlan,
    proof: &Proof,
) -> BTreeMap<usize, [u64; 3]> {
    let mut spans = BTreeMap::<usize, Option<[u64; 3]>>::new();
    for (_, action) in &proof.actions {
        let Operation::Reduce { fold } = action else {
            continue;
        };
        let Some(rows) = Rows::derive(plan, fold) else {
            continue;
        };
        for (&array, shape) in fold.arrays.iter().zip(rows.matrices) {
            let storage = &proof.arrays[array];
            let fixed_carrier = storage.writable
                && !storage.appends
                && matches!(storage.storage, ArrayStorage::TaggedCarrier { .. })
                && proof.map_bank(array).is_none();
            if shape[0] == 0 || !(fixed_carrier || storage.immutable_capture()) {
                continue;
            }
            spans
                .entry(array)
                .and_modify(|old| {
                    if *old != Some(shape) {
                        *old = None;
                    }
                })
                .or_insert(Some(shape));
        }
    }
    spans
        .into_iter()
        .filter_map(|(array, shape)| Some((array, shape?)))
        .collect()
}

#[derive(Clone, Copy)]
enum Row {
    Capture(u32),
    Constant(u64),
    Vector,
}

pub(in crate::native_artifact::program::codegen) struct Rows {
    matrices: Vec<[u64; 3]>,
    operands: [(usize, Row); 2],
    prefix: Option<Prefix>,
}

/// A literal one-based start permits one positive count bound for both
/// physical spans and any advancing row selected by the same endpoint.
struct Prefix {
    first: u64,
    maximum: u64,
}

impl Prefix {
    fn derive(
        plan: &NativeProgramArtifactPlan,
        fold: &Fold,
        matrices: &[[u64; 3]],
        operands: [(usize, Row); 2],
    ) -> Option<Self> {
        let source = &fold.source;
        let first = plan.constants().iter().find_map(|constant| {
            if constant.value().get() != source.first {
                return None;
            }
            match constant.constant().data() {
                mech_core::ValueData::U64(value) => Some(*value),
                _ => None,
            }
        })?;
        let first0 = first.checked_sub(1)?;
        let mut maximum = source.maximum;
        for (index, row) in operands {
            let [cells, rows, columns] = matrices[index];
            let extent = if matches!(row, Row::Vector) {
                cells
            } else {
                columns
            };
            maximum = maximum.min(extent.checked_sub(first0)?);
            if matches!(row, Row::Capture(id) if id == source.last) {
                let row_limit = rows
                    .checked_sub(first)?
                    .checked_add(u64::from(source.inclusive))?;
                maximum = maximum.min(row_limit);
            }
        }
        if maximum == 0 || (source.constant_count && maximum != source.maximum) {
            return None;
        }
        Some(Self { first, maximum })
    }
}

impl Rows {
    /// The exclusive end also names the advancing operand row. Both operands
    /// read the same fixed private bank, and the other row is stationary.
    pub(in crate::native_artifact::program::codegen) fn neighboring_prefix(
        &self,
        fold: &Fold,
    ) -> Option<(usize, [u64; 3], u32, bool)> {
        let [(left, Row::Capture(a)), (right, Row::Capture(c))] = self.operands else {
            return None;
        };
        let end = fold.source.last;
        let (stationary, shared_is_left) = match (a == end, c == end) {
            (true, false) => (c, false),
            (false, true) => (a, true),
            _ => return None,
        };
        let array = *fold.arrays.get(left)?;
        let shape = self.matrices[left];
        (fold.arrays.get(right) == Some(&array) && self.matrices[right] == shape).then_some((
            array,
            shape,
            stationary,
            shared_is_left,
        ))
    }

    /// One operand is the solved vector, and the other is the current
    /// coefficient row. The same exclusive endpoint selects that row.
    pub(in crate::native_artifact::program::codegen) fn solution_prefix(
        &self,
        fold: &Fold,
    ) -> Option<([(usize, [u64; 3]); 2], bool)> {
        let (matrix, solution, solution_is_left) = match self.operands {
            [(matrix, Row::Capture(row)), (solution, Row::Vector)] if row == fold.source.last => {
                (matrix, solution, false)
            }
            [(solution, Row::Vector), (matrix, Row::Capture(row))] if row == fold.source.last => {
                (matrix, solution, true)
            }
            _ => return None,
        };
        let actual = [matrix, solution].map(|at| (fold.arrays[at], self.matrices[at]));
        (actual[0].0 != actual[1].0).then_some((actual, solution_is_left))
    }

    pub(in crate::native_artifact::program::codegen) fn derive(
        plan: &NativeProgramArtifactPlan,
        fold: &Fold,
    ) -> Option<Self> {
        let region = &fold.source.region;
        let dot = Dot::derive(plan, region, None)?;
        let operand = |index: usize| {
            let operand = &dot.operands[index];
            let row = match operand.indices.as_slice() {
                [index] if matches!(index.expr, Expr::Coordinate(0)) => Row::Vector,
                [row, column] if matches!(column.expr, Expr::Coordinate(0)) => match row.expr {
                    Expr::Capture(value) => Row::Capture(value),
                    Expr::Constant(value) => Row::Constant(value),
                    _ => return None,
                },
                _ => return None,
            };
            Some((operand.matrix, row))
        };
        let operands = [operand(0)?, operand(1)?];
        let matrices = region
            .matrices
            .iter()
            .enumerate()
            .map(|(index, matrix)| {
                if !operands.iter().any(|&(base, _)| base == index) || matrix.width != 8 {
                    return None;
                }
                let ty = plan.values().get(matrix.value as usize)?;
                let geometry = fixed_geometry(ty.definition().body())?;
                (geometry[0] <= isize::MAX as u64 / 8).then_some(geometry)
            })
            .collect::<Option<Vec<_>>>()?;
        if matrices.len() != fold.arrays.len()
            || operands.iter().any(|&(matrix, row)| {
                let [_, rows, columns] = matrices[matrix];
                matches!(row, Row::Vector) && rows != 1 && columns != 1
            })
        {
            return None;
        }
        let prefix = Prefix::derive(plan, fold, &matrices, operands);
        Some(Self {
            matrices,
            operands,
            prefix,
        })
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        fold: &Fold,
        private: &PrivatePhase,
        miss: Block,
    ) {
        let source = &fold.source;
        let last = words.read(b, source.last as usize);
        let (first0, count) = if let Some(prefix) = &self.prefix {
            // A positive count is count0 + 1. The fixed spans bound the
            // complete accepted endpoint interval below unsigned wraparound.
            let offset = -(prefix.first as i64) - i64::from(!source.inclusive);
            let count0 = b.ins().iadd_imm(last, offset);
            let good = if source.constant_count {
                b.ins()
                    .icmp_imm(IntCC::Equal, count0, (prefix.maximum - 1) as i64)
            } else {
                b.ins()
                    .icmp_imm(IntCC::UnsignedLessThan, count0, prefix.maximum as i64)
            };
            require(b, good, miss);
            let count = if source.constant_count {
                b.ins().iconst(types::I64, prefix.maximum as i64)
            } else {
                b.ins().iadd_imm(count0, 1)
            };
            (b.ins().iconst(types::I64, (prefix.first - 1) as i64), count)
        } else {
            let first = words.read(b, source.first as usize);
            let count = fold_count(b, source, first, last, miss);
            (b.ins().iadd_imm(first, -1), count)
        };
        let mut data = Vec::new();
        for (matrix, (&root, &shape)) in fold.arrays.iter().zip(&self.matrices).enumerate() {
            let [cells, rows, columns] = shape;
            let base = shadow + proof.view(root);
            let ptr = words.read(b, base);
            // Only the entry guard on this exact private phase may supply
            // the span. The current row and reached prefix still vary.
            if !private.admits_row_fold_span(proof, root, shape) {
                for (lane, expected) in [(1, cells), (2, rows), (3, columns)] {
                    let actual = words.read(b, base + lane);
                    let exact = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
                    require(b, exact, miss);
                }
                let live = b.ins().icmp_imm(IntCC::NotEqual, ptr, 0);
                require(b, live, miss);
                let bytes = b.ins().iconst(types::I64, (cells * 8) as i64);
                let (_, wraps) = b.ins().uadd_overflow(ptr, bytes);
                let valid = b.ins().icmp_imm(IntCC::Equal, wraps, 0);
                require(b, valid, miss);
            }
            if self.prefix.is_none() {
                // count is positive. The subtraction is issued only after first0
                // fits, also rejecting the underflow of a one-based zero start.
                let row_selected = self
                    .operands
                    .iter()
                    .any(|&(base, row)| base == matrix && !matches!(row, Row::Vector));
                let extent = if row_selected { columns } else { cells } as i64;
                let valid = b.ins().icmp_imm(IntCC::UnsignedLessThan, first0, extent);
                require(b, valid, miss);
                let available = b.ins().irsub_imm(first0, extent);
                let fits = b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, count, available);
                require(b, fits, miss);
            }
            data.push(ptr);
        }
        let spans = self.operands.map(|(matrix, row)| {
            let [_, rows, columns] = self.matrices[matrix];
            let row_role = row;
            let row = match row_role {
                Row::Capture(id) => words.read(b, id as usize),
                Row::Constant(value) => b.ins().iconst(types::I64, value as i64),
                Row::Vector => {
                    let bytes = b.ins().imul_imm(first0, 8);
                    return b.ins().iadd(data[matrix], bytes);
                }
            };
            let row0 = b.ins().iadd_imm(row, -1);
            let endpoint_row = matches!(row_role, Row::Capture(id) if id == source.last);
            if self.prefix.is_none() || !endpoint_row {
                let fits = b.ins().icmp_imm(IntCC::UnsignedLessThan, row0, rows as i64);
                require(b, fits, miss);
            }
            let row_base = b.ins().imul_imm(row0, columns as i64);
            let index = b.ins().iadd(row_base, first0);
            let bytes = b.ins().imul_imm(index, 8);
            b.ins().iadd(data[matrix], bytes)
        });
        let value = if self
            .prefix
            .as_ref()
            .is_some_and(|prefix| prefix.maximum >= 16)
        {
            paired_terms::emit_contiguous_groups(b, spans[0], spans[1], count)
        } else {
            paired_terms::emit_contiguous(b, spans[0], spans[1], count, true)
        };
        // A nonfinite multiply or partial sum cannot become finite through the
        // remaining additions. The consuming phase replays the unchanged source
        // before the fold to recover its exact status and error origin.
        finite(b, value, false, miss);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), value);
        words.write(
            b,
            source
                .region
                .reduction
                .as_ref()
                .expect("proved reduction")
                .scalar as usize,
            bits,
        );
    }
}
