//! Forward compact projection factors through consecutive private summaries.
use super::{column_division::ColumnDivision, transactional_cell};
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    program::{
        codegen::{
            numeric_phase_reductions::source_geometry,
            projection_schedule::{AdmittedProjection, FixedFactors, RowDestination},
        },
        prepare::{
            numeric_phase::{
                masks::{Axis, Comparison},
                projection_consumers::{ProjectionConsumers, exits_with},
            },
            readonly_numeric::{ArrayStorage, Operation, Proof},
        },
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;
use std::collections::BTreeSet;

pub(in crate::native_artifact::program::codegen) struct ProjectionColumn {
    pub(in crate::native_artifact::program::codegen) divide: usize,
    pub(in crate::native_artifact::program::codegen) copy: usize,
    division: ColumnDivision,
    columns: u64,
    data: usize,
    upper: usize,
    normalized: usize,
    pub(in crate::native_artifact::program::codegen) output: usize,
    normalized_is_left: bool,
    update: crate::native_artifact::program::prepare::numeric_phase::pointwise::Pointwise<3>,
}

impl ProjectionColumn {
    pub(in crate::native_artifact::program::codegen) fn derive(
        plan: &Plan,
        proof: &Proof,
        group: &ProjectionConsumers,
        entry: usize,
    ) -> Option<Self> {
        if !AdmittedProjection::fixed_rows_fit(group.rows, group.columns)
            || exits_with(proof, group.normalized)
        {
            return None;
        }
        let map = |site| match proof.action(site)? {
            Operation::Map { replacement } => Some(replacement.as_ref()),
            _ => None,
        };
        let (divide, producer) = proof
            .actions
            .iter()
            .find_map(|(site, action)| match action {
                Operation::Map { replacement } if replacement.target == group.normalized => {
                    Some((*site, replacement.as_ref()))
                }
                _ => None,
            })?;
        let division = ColumnDivision::derive(plan, &producer.source)?;
        if producer.source.after as usize != group.producer
            || producer.arrays.as_slice() != [group.data]
            || division.matrix != 0
            || division.rows != group.rows
            || division.column != group.pivot
            || division.divisor != group.norm
            || !plan.constants().iter().any(|constant| {
                constant.value().get() == producer.source.first
                    && matches!(constant.constant().data(), mech_core::ValueData::U64(1))
            })
        {
            return None;
        }
        let cells = group.rows.checked_mul(group.columns)?;
        let shape = source_geometry(
            plan,
            proof.arrays.get(group.data)?,
            producer.source.region.matrices.first()?,
        )?;
        if shape != [cells, group.rows, group.columns] {
            return None;
        }

        let projection = map(group.producer)?;
        let copy = projection.source.after as usize;
        let store = map(copy)?;
        let (mask, same_cell) = transactional_cell(plan, proof, store)?;
        let read = same_cell.column_copy_source(group.pivot)?;
        if store.source.after as usize != group.row_store
            || map(group.row_store)?.source.after as usize != group.column_update
            || !mask.rectangular()
            || mask.axis() != Axis::Column
            || mask.comparison() != Comparison::Eq
            || mask.bound() != group.pivot
            || [mask.rows(), mask.columns()] != [group.rows, group.columns]
            || store.arrays.get(read).copied() != Some(group.normalized)
            || [group.data, group.upper, group.normalized].contains(&store.target)
        {
            return None;
        }
        // The whole phase owns these separate staged carriers throughout
        // the recurrence. The admitted summaries are their sole writers.
        for (array, extents) in [
            (group.data, [group.rows, group.columns]),
            (store.target, [group.rows, group.columns]),
            (group.upper, [group.columns, group.columns]),
        ] {
            let definition = proof.arrays.get(array)?;
            let bank = proof.map_banks.iter().find(|bank| bank.array == array)?;
            if !matches!(definition.storage, ArrayStorage::TaggedCarrier { .. })
                || !definition.writable
                || definition.appends
                || definition.width != 8
                || bank.extents != extents
                || bank.elements != extents[0].checked_mul(extents[1])?
            {
                return None;
            }
        }
        for (site, action) in &proof.actions {
            let external_use = match action {
                Operation::Map { replacement } => {
                    replacement.arrays.contains(&group.normalized)
                        && ![group.producer, copy, group.column_update].contains(site)
                }
                Operation::Reduce { fold } => fold.arrays.contains(&group.normalized),
                Operation::Read { array, .. }
                | Operation::CellRead { array, .. }
                | Operation::Length { array, .. } => *array == group.normalized,
                _ => false,
            };
            if external_use {
                return None;
            }
        }

        let chain = [
            divide,
            group.producer,
            copy,
            group.row_store,
            group.column_update,
        ];
        let facts = plan.facts();
        for pair in chain.windows(2) {
            let [previous, next] = [pair[0], pair[1]];
            if entry == next || !proof.sites.contains(&next) {
                return None;
            }
            for &other in &proof.sites {
                if other == previous {
                    continue;
                }
                let destinations =
                    if let Some(after) = proof.action(other).and_then(Operation::summary_after) {
                        [Some(after), None]
                    } else {
                        facts.successors(other as u32).ok()?
                    };
                if destinations.contains(&Some(next as u32)) {
                    return None;
                }
            }
        }
        // Each source action is retained for charging and fallback. Their
        // operands must be the same when the fused body reaches the last site.
        let skipped = [producer, projection, store, map(group.row_store)?]
            .into_iter()
            .flat_map(|map| map.source.source_sites())
            .collect::<BTreeSet<_>>();
        for capture in [group.norm, group.pivot] {
            if facts
                .definition_sites(capture)
                .ok()?
                .iter()
                .any(|d| d.site().is_some_and(|site| skipped.contains(&site)))
            {
                return None;
            }
        }
        Some(Self {
            divide,
            copy,
            division,
            columns: group.columns,
            data: group.data,
            upper: group.upper,
            normalized: group.normalized,
            output: store.target,
            normalized_is_left: group.normalized_is_left_operand,
            update: group.update.clone(),
        })
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        miss: Block,
        seed_residual: bool,
        retained_inputs: Option<&[Variable]>,
    ) {
        // Only the admitted shadow phase can call this emitter. Its entry
        // establishes each bank's span and exclusivity before any pivot.
        let bank = |b: &mut FunctionBuilder<'_>, array| {
            words.read(
                b,
                shadow + proof.map_bank(array).expect("private projection bank"),
            )
        };
        let destination = bank(b, self.data);
        let input = if seed_residual {
            // The first pivot can read the original data while writing the
            // destination bank. Later pivots read that same destination.
            words.read(b, shadow + proof.view(self.data))
        } else {
            destination
        };
        let output = bank(b, self.output);
        let upper = bank(b, self.upper);
        let column = words.read(b, self.division.column as usize);
        let divisor = words.read(b, self.division.divisor as usize);
        let column0 = b.ins().iadd_imm(column, -1);
        let offset = b.ins().imul_imm(column0, 8);
        let output_column = b.ins().iadd(output, offset);
        if cfg!(target_arch = "aarch64") && (self.division.rows - 1) * self.columns < 4096 {
            b.func.preserve_value_placement(output_column);
        }
        let stride = self.columns * 8;
        let flags = MemFlags::new();
        let mut factors = Vec::<Value>::new();
        // The division's column guard admits both same-shape banks before
        // this callback can write a row. Neither private owner can escape
        // until the unchanged terminal publication.
        self.division.emit_rows(
            b,
            input,
            self.columns,
            column,
            divisor,
            miss,
            retained_inputs,
            |b, row, value, pair| {
                if pair {
                    let first = b.ins().extractlane(value, 0);
                    let second = b.ins().extractlane(value, 1);
                    b.ins()
                        .store(flags, first, output_column, (row * stride) as i32);
                    b.ins()
                        .store(flags, second, output_column, ((row + 1) * stride) as i32);
                    factors.push(value);
                } else {
                    b.ins()
                        .store(flags, value, output_column, (row * stride) as i32);
                    factors.push(b.ins().splat(types::F64X2, value));
                }
            },
        );
        let norm = b.ins().bitcast(types::F64, flags, divisor);
        let schedule = AdmittedProjection {
            q: bank(b, self.normalized),
            a: input,
            a_output: seed_residual.then_some(destination),
            stores: vec![RowDestination {
                base: upper,
                row: column,
                diagonal: Some(norm),
            }],
            pivot: column,
            rows: self.division.rows,
            columns: self.columns,
            q_is_left_operand: self.normalized_is_left,
            update: Some(&self.update),
        };
        schedule.emit_deferred_residual(b, miss, Some(&FixedFactors::packed(factors)));

        let initialized = b.ins().iconst(types::I64, 1);
        for (array, pointer) in [
            (self.data, destination),
            (self.upper, upper),
            (self.output, output),
        ] {
            words.write(b, shadow + proof.view(array), pointer);
            words.write(b, shadow + proof.private_flag(array), initialized);
        }
    }
}
