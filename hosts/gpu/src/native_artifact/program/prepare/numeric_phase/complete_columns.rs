//! Write coverage for private projection banks on a complete column traversal.
use super::{Forest, fixed_state::Source, flow::Flow, projection_consumers::ProjectionConsumers};
use crate::native_artifact::program::prepare::{
    numeric_plan::Operation,
    readonly_numeric::{ArrayStorage, Proof},
};
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeProgramFacts,
    NativeScalarAggregates, NativeScalarOp as Op, NativeTailLoop,
};

/// This proof is usable only with the direct full-height column store.
/// The adapter checks the current first column and the original loop limit.
#[derive(Clone, Copy)]
pub(in crate::native_artifact) struct CompleteColumns {
    pub orthogonal: usize,
    pub residual: usize,
    pub upper: Option<usize>,
    pub counter_field: usize,
    pub limit: u32,
    pub tag: u32,
    pub columns: u64,
    pub validates_residual: bool,
    pub normalization_fold: Option<usize>,
}

impl CompleteColumns {
    pub fn derive(
        facts: &NativeProgramFacts<'_>,
        frames: &NativeBufferFrames,
        aggregates: &NativeScalarAggregates,
        tail: &NativeTailLoop,
        proof: &Proof,
        group: &ProjectionConsumers,
        copy: usize,
        bank: usize,
        terminal: usize,
        residual_fold: Option<usize>,
    ) -> Option<Self> {
        let plan = facts.plan();
        let carrier_field = |array: usize| match proof.arrays.get(array)?.storage {
            ArrayStorage::TaggedCarrier { value, field } if value == tail.carrier().get() => {
                Some(field)
            }
            _ => None,
        };
        let field = carrier_field(bank)?;
        let residual_field = carrier_field(group.data)?;
        let Operation::Map {
            replacement: residual,
        } = proof.action(group.column_update)?
        else {
            return None;
        };
        if residual.target != group.data {
            return None;
        }
        let Operation::Map { replacement } = proof.action(copy)? else {
            return None;
        };
        // The selected store replaces one column. The identity paths in its
        // source map are never read by that emitter. A different reader of
        // this bank could observe a column whose store is still pending.
        if replacement.target != bank
            || proof.actions.iter().any(|(site, action)| match action {
                Operation::Map { replacement } => {
                    *site != copy
                        && (replacement.target == bank || replacement.arrays.contains(&bank))
                }
                Operation::Reduce { fold } => fold.arrays.contains(&bank),
                Operation::Read { array, .. } | Operation::CellRead { array, .. } => *array == bank,
                _ => false,
            })
        {
            return None;
        }

        let forest = Forest::derive(plan, tail).ok()?;
        let [loop_] = forest.loops.as_slice() else {
            return None;
        };
        let source = Source {
            facts,
            frames,
            tail,
            iteration: loop_.iteration,
        };
        let flow = Flow {
            plan,
            facts,
            frames,
            aggregates,
            forest: &forest,
            loop_,
        };
        let seeds = source.constructors(tail.seed())?;
        let [seed] = seeds.as_slice() else {
            return None;
        };
        let tag = seed.tag?;
        let states = source.constructors(tail.next())?;
        let [first, second] = states.as_slice() else {
            return None;
        };
        let (next, finished) = if first.tag == Some(tag) {
            (first, second)
        } else {
            (second, first)
        };
        let finished_tag = finished.tag?;
        if next.tag != Some(tag) || finished_tag == tag {
            return None;
        }

        let mut guards = proof.sites.iter().filter_map(|&site| {
            let block = plan.blocks().get(site)?;
            let Action::Scalar(Scalar::Primitive {
                op: Op::U64Le,
                operands,
                output,
            }) = block.action()
            else {
                return None;
            };
            let [pivot, limit] = operands.as_ref() else {
                return None;
            };
            let Term::Scalar(Branch::Branch { condition, yes, no }) = block.terminator() else {
                return None;
            };
            (pivot.get() == group.pivot && *output == condition && yes != no).then_some((
                site,
                *pivot,
                *limit,
                condition.get(),
            ))
        });
        let (guard, pivot, limit, predicate) = guards.next()?;
        if guards.next().is_some() || !plan.inputs().iter().any(|input| input.value() == limit) {
            return None;
        }

        let counter_field = source.carrier_field(aggregates, pivot, Some(tag))?;
        let (Op::U64Add, increment) =
            source.primitive(source.field(next.payload, counter_field)?)?
        else {
            return None;
        };
        let [previous, one] = increment.as_slice() else {
            return None;
        };
        if *previous != pivot
            || source.constant(*one) != Some(1)
            || source.constant(source.field(seed.payload, counter_field)?) != Some(1)
            || [
                (field, replacement.source.output),
                (residual_field, residual.source.output),
            ]
            .into_iter()
            .any(|(field, output)| {
                source.field(next.payload, field).map(|value| value.get()) != Some(output)
                    || source
                        .field(finished.payload, field)
                        .and_then(|value| source.carrier_field(aggregates, value, Some(tag)))
                        != Some(field)
            })
        {
            return None;
        }

        let recurring = Some(u64::from(tag));
        let reaches = |target, avoid, active| {
            flow.reaches_with(target, avoid, recurring, Some((predicate, active)))
        };
        let writer = group.column_update;
        // In the recurring variant there is no successful route around the
        // checked writer on the active edge. The stopping edge exports the
        // same bank after exactly the ordered columns governed by the limit.
        if flow.reaches(loop_.latch, Some((guard, usize::MAX)), recurring)
            || !reaches(writer, None, true)
            || !reaches(next.site, None, true)
            || !reaches(loop_.latch, None, true)
            || reaches(loop_.latch, Some((writer, usize::MAX)), true)
            || reaches(finished.site, None, true)
            || reaches(terminal, None, true)
            || reaches(loop_.exit, None, true)
            || !reaches(finished.site, None, false)
            || !reaches(loop_.latch, None, false)
            || reaches(next.site, None, false)
            || reaches(writer, None, false)
            || reaches(terminal, None, false)
            || reaches(loop_.exit, None, false)
            || !flow.reaches(terminal, None, Some(u64::from(finished_tag)))
            || flow.reaches(loop_.latch, None, Some(u64::from(finished_tag)))
        {
            return None;
        }
        // An ordered sum of squares can finish finite only if every reached
        // cell was finite. The writer only replaces columns after this pivot,
        // so the checked column stays finite through the terminal export.
        let validates_residual = residual_fold.is_some_and(|fold| {
            reaches(fold, None, true)
                && !reaches(fold, None, false)
                && !reaches(writer, Some((fold, usize::MAX)), true)
                && !proof.actions.iter().any(|(site, action)| match action {
                    Operation::Map { replacement } => {
                        replacement.target == group.data && *site != writer
                    }
                    Operation::Write { array, .. }
                    | Operation::CellWrite { array, .. }
                    | Operation::Append { array, .. }
                    | Operation::AppendLeBytes { array, .. } => *array == group.data,
                    _ => false,
                })
        });
        let norm = (|| {
            let fold_site = residual_fold?;
            let Operation::Reduce { fold } = proof.action(fold_site)? else {
                return None;
            };
            let sum = fold.source.region.reduction.as_ref()?.scalar;
            let [definition] = facts.definition_sites(group.norm).ok()? else {
                return None;
            };
            let sqrt_site = definition.site()? as usize;
            let Action::Scalar(Scalar::Primitive {
                op: Op::F64Sqrt,
                operands,
                output,
            }) = plan.blocks().get(sqrt_site)?.action()
            else {
                return None;
            };
            let [input] = operands.as_ref() else {
                return None;
            };
            (output.get() == group.norm && input.get() == sum).then_some((fold_site, sqrt_site))
        })();
        let normalization_fold = norm
            .filter(|&(fold, sqrt)| {
                validates_residual
                    && reaches(sqrt, None, true)
                    && !reaches(sqrt, Some((fold, usize::MAX)), true)
                    && !reaches(writer, Some((sqrt, usize::MAX)), true)
            })
            .map(|(fold, _)| fold);
        // The fused row store writes the diagonal and every cell after it.
        // A complete pass can leave those cells uninitialized on entry only
        // when all reached consumers use that writer's unchanged row mask.
        let upper = (|| {
            let upper = group.upper;
            let field = carrier_field(upper)?;
            let Operation::Map { replacement } = proof.action(group.row_store)? else {
                return None;
            };
            if replacement.target != upper
                || source.field(next.payload, field)?.get() != replacement.source.output
                || source.carrier_field(
                    aggregates,
                    source.field(finished.payload, field)?,
                    Some(tag),
                ) != Some(field)
                || !reaches(group.row_store, None, true)
                || reaches(group.row_store, None, false)
                || reaches(loop_.latch, Some((group.row_store, usize::MAX)), true)
                || proof.actions.iter().any(|(site, action)| match action {
                    Operation::Map { replacement } => {
                        *site != group.row_store
                            && (replacement.target == upper || replacement.arrays.contains(&upper))
                    }
                    Operation::Reduce { fold } => fold.arrays.contains(&upper),
                    Operation::Read { array, .. }
                    | Operation::CellRead { array, .. }
                    | Operation::Write { array, .. }
                    | Operation::CellWrite { array, .. }
                    | Operation::Append { array, .. }
                    | Operation::AppendLeBytes { array, .. } => *array == upper,
                    _ => false,
                })
            {
                return None;
            }
            Some(upper)
        })();
        Some(Self {
            orthogonal: bank,
            residual: group.data,
            upper,
            counter_field,
            limit: limit.get(),
            tag,
            columns: group.columns,
            validates_residual,
            normalization_fold,
        })
    }
}
