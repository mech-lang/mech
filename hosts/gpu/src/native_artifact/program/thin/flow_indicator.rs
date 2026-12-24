//! Lower a matrix of equality indicators as a keyed join over its two axes.
use super::{
    Action, End, Flow, Id, Loop, NativeCollectionResult, NativeStructuralObservation,
    NativeStructuralStep, P, Plan, Read, Result, S, Scalar, Scope, Source, Term, ValueData,
    aggregate_buffer, lines, matrix, width,
};
use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
use cranelift_codegen::ir::InstBuilder;
use mech_engine::native_artifact::{NativeProgramFacts, NativeScalarOp};
use mech_engine::{ComprehensionKind, MatrixBlockRows};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(super) struct Indicator {
    values: Id,
    keys: Id,
    lanes: u64,
    offsets: [u64; 2],
    output: Id,
    continuation: u32,
}

#[derive(Clone, Copy)]
pub(super) struct BroadcastIndicator {
    rows: Id,
    columns: Id,
    mask: Id,
    output: Id,
    continuation: u32,
}

pub(super) struct Indicators {
    pub(super) roots: Vec<Option<Indicator>>,
    pub(super) broadcasts: Vec<Option<BroadcastIndicator>>,
    pub(super) skipped: Vec<bool>,
    pub(super) collections: Vec<bool>,
}

impl Indicators {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let plan = facts.plan();
        let mut regions = Self {
            roots: vec![None; plan.blocks().len()],
            broadcasts: vec![None; plan.blocks().len()],
            skipped: vec![false; plan.blocks().len()],
            collections: vec![false; plan.collections().len()],
        };
        if cfg!(feature = "thin-general") {
            return regions;
        }
        for (id, outer) in plan.collections().iter().enumerate() {
            if let Some((indicator, inner, sites)) = qualify(plan, facts, id as u32) {
                regions.roots[outer.begin() as usize] = Some(indicator);
                regions.collections[id] = true;
                regions.collections[inner as usize] = true;
                for site in sites {
                    regions.skipped[site as usize] = true;
                }
            }
        }
        for (site, _) in plan.blocks().iter().enumerate() {
            if let Some((indicator, skipped)) = broadcast_indicator(plan, facts, site as u32) {
                regions.broadcasts[site] = Some(indicator);
                for skipped in skipped {
                    regions.skipped[skipped as usize] = true;
                }
            }
        }
        regions
    }
}

fn broadcast_indicator(
    plan: &Plan,
    facts: &NativeProgramFacts<'_>,
    compare: u32,
) -> Option<(BroadcastIndicator, BTreeSet<u32>)> {
    use matrix::TextShape::{Column, Row};
    let block = &plan.blocks()[compare as usize];
    let Action::LibraryCall { template, operands, output: mask } = block.action() else {
        return None;
    };
    let &[left, right] = operands.as_ref() else { return None };
    if block.iteration().is_some() || template.primitive() != P::MatrixEqual {
        return None;
    }
    let (rows, columns) = match (matrix::text_shape(schema(plan, left)), matrix::text_shape(schema(plan, right))) {
        (Some(Column), Some(Row)) => (left, right),
        (Some(Row), Some(Column)) => (right, left),
        _ => return None,
    };
    let convert = after(plan, compare)?;
    let Action::LibraryCall { template, operands, output } = plan.blocks()[convert as usize].action() else {
        return None;
    };
    if template.primitive() != P::MatrixConversion
        || operands.as_ref() != [*mask]
        || facts.read_roles(*mask).ok()? != [Read::Action(convert)]
        || !sparse_readers(plan, facts, *output, &mut BTreeSet::new())
    {
        return None;
    }
    let continuation = after(plan, convert)?;
    let skipped = private_region(facts, compare, continuation)?;
    Some((BroadcastIndicator { rows, columns, mask: *mask, output: *output, continuation }, skipped))
}

fn qualify(
    plan: &Plan,
    facts: &NativeProgramFacts<'_>,
    id: u32,
) -> Option<(Indicator, u32, BTreeSet<u32>)> {
    let outer = plan.collections().get(id as usize)?;
    let &[outer_iteration] = outer.generators() else {
        return None;
    };
    let Loop::Collection(outer_loop) = &plan.iterations()[outer_iteration as usize] else {
        return None;
    };
    let Source::Value(keys) = *outer_loop.source() else {
        return None;
    };
    if outer.parent().is_some()
        || !matches!(
            outer.kind(),
            ComprehensionKind::MatrixHorizontalBlocks {
                rows: MatrixBlockRows::InputMatrixElements { .. }
            }
        )
        || !matches!(outer.result(), NativeCollectionResult::Materialized)
        || !matches!(schema(plan, outer.output()), S::Matrix { dimensions, .. }
            if dimensions.iter().all(|dim| matches!(dim, mech_core::DimensionExpr::Parameter(_))))
        || outer_loop.collection() != id
        || !lines(schema(plan, keys))
        || after(plan, outer.begin())? != outer_loop.initialize()
        || after(plan, outer_loop.initialize())? != outer_loop.header()
        || after(plan, outer_loop.latch())? != outer_loop.header()
        || after(plan, outer_loop.exit())? != outer.finish()
        || after(plan, outer.push())? != outer_loop.latch()
        || !sparse_readers(plan, facts, outer.output(), &mut BTreeSet::new())
    {
        return None;
    }
    let begin_inner = after(plan, outer_loop.body())?;
    let Action::CollectionBegin {
        collection: inner_id,
    } = *plan.blocks()[begin_inner as usize].action()
    else {
        return None;
    };
    let inner = &plan.collections()[inner_id as usize];
    let (_, inner_loop) = generator(plan, inner_id)?;
    let Source::Value(values) = *inner_loop.source() else {
        return None;
    };
    if inner.parent_collection() != Some(id)
        || inner_loop.parent() != Some(outer_iteration)
        || inner.begin() != begin_inner
        || after(plan, begin_inner)? != inner_loop.initialize()
        || plan.block_row_source(id) != Some(values)
        || !aggregate_buffer(schema(plan, values))
        || [keys, values].into_iter().any(|value| {
            plan.value_scopes()[value.get() as usize] != (Scope::Immutable { iteration: None })
        })
    {
        return None;
    }

    let record = inner_loop.element()?;
    let key = outer_loop.element()?;
    let lanes = u64::try_from(width(schema(plan, record)).ok()?).ok()?;
    let first = after(plan, inner_loop.body())?;
    let (offset, first_bit, next) = indicator(plan, first, record, key)?;
    let mut offsets = [offset, u64::MAX];
    let (yielded, push) = if next == inner.push() {
        (first_bit, next)
    } else {
        let (offset, second_bit, add) = indicator(plan, next, record, key)?;
        offsets[1] = offset;
        let Action::Scalar(Scalar::Primitive {
            op: NativeScalarOp::F64Add,
            operands,
            output,
        }) = plan.blocks()[add as usize].action()
        else {
            return None;
        };
        if operands.as_ref() != [first_bit, second_bit] {
            return None;
        }
        (*output, after(plan, add)?)
    };
    if push != inner.push() || !pushes(plan, push, inner_id, yielded) {
        return None;
    }
    let transpose = after(plan, inner.finish())?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[transpose as usize].action()
    else {
        return None;
    };
    if template.primitive() != P::MatrixTranspose
        || operands.as_ref() != [inner.output()]
        || after(plan, transpose)? != outer.push()
        || !pushes(plan, outer.push(), id, *output)
    {
        return None;
    }
    let continuation = after(plan, outer.finish())?;
    let sites = private_region(facts, outer.begin(), continuation)?;
    Some((
        Indicator {
            values,
            keys,
            lanes,
            offsets,
            output: outer.output(),
            continuation,
        },
        inner_id,
        sites,
    ))
}

fn schema(plan: &Plan, id: Id) -> &S {
    plan.values()[id.get() as usize].definition().body()
}

fn pushes(plan: &Plan, site: u32, id: u32, item: Id) -> bool {
    matches!(*plan.blocks()[site as usize].action(),
        Action::CollectionPush { collection, value } if collection == id && value == item)
}

fn indicator(plan: &Plan, project: u32, record: Id, key: Id) -> Option<(u64, Id, u32)> {
    let Action::Structural {
        source,
        path,
        observation: NativeStructuralObservation::CanonicalValue,
        output: field,
    } = plan.blocks()[project as usize].action()
    else {
        return None;
    };
    if *source != record {
        return None;
    }
    let mut body = schema(plan, record);
    let mut offset = 0_usize;
    for step in path {
        let (NativeStructuralStep::TupleItem { ordinal }, S::Tuple(fields)) = (*step, body) else {
            return None;
        };
        let (before, after) = fields.split_at_checked(ordinal as usize)?;
        offset = before.iter().try_fold(offset, |offset, field| {
            offset.checked_add(width(field).ok()?)
        })?;
        body = after.first()?;
    }
    if body != &S::String {
        return None;
    }
    let compare = after(plan, project)?;
    let Action::LibraryCall {
        template,
        operands,
        output: bit,
    } = plan.blocks()[compare as usize].action()
    else {
        return None;
    };
    if template.primitive() != P::StringEqual
        || !(operands.as_ref() == [*field, key] || operands.as_ref() == [key, *field])
    {
        return None;
    }
    let start = after(plan, compare)?;
    if let Action::Scalar(Scalar::Primitive { op: NativeScalarOp::BoolToF64, operands, output }) =
        plan.blocks()[start as usize].action()
        && operands.as_ref() == [*bit]
    {
        return Some((offset as u64, *output, after(plan, start)?));
    }
    let (one, one_next) = indicator_arm(plan, start, *bit, true)?;
    let (zero, zero_next) = indicator_arm(plan, start, *bit, false)?;
    (one == zero && one_next == zero_next).then_some((offset as u64, one, one_next))
}

/// Prove the result for each possible comparison outcome. Only branches on
/// this Boolean and empty jumps may precede the constant assignment.
fn indicator_arm(plan: &Plan, mut site: u32, bit: Id, truth: bool) -> Option<(Id, u32)> {
    let expected = f64::from(u8::from(truth)).to_bits();
    for _ in 0..plan.blocks().len() {
        let block = plan.blocks().get(site as usize)?;
        match block.action() {
            Action::Scalar(Scalar::Copy { source, output }) => {
                return matches!(constant(plan, *source)?, ValueData::F64(bits) if bits.bits() == expected)
                    .then_some((*output, after(plan, site)?));
            }
            Action::Scalar(Scalar::None) => {}
            _ => return None,
        }
        site = match block.terminator() {
            Term::Scalar(End::Jump(target)) => target,
            Term::Scalar(End::Branch { condition, yes, no }) if condition == bit => {
                if truth {
                    yes
                } else {
                    no
                }
            }
            Term::Scalar(End::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                let literal = if left == bit {
                    right
                } else if right == bit {
                    left
                } else {
                    return None;
                };
                let ValueData::Bool(value) = constant(plan, literal)? else {
                    return None;
                };
                if *value == truth { yes } else { no }
            }
            _ => return None,
        };
    }
    None
}

fn constant(plan: &Plan, id: Id) -> Option<&ValueData> {
    Some(
        plan.constants()
            .iter()
            .find(|value| value.value() == id)?
            .constant()
            .data(),
    )
}

fn private_region(
    facts: &NativeProgramFacts<'_>,
    begin: u32,
    continuation: u32,
) -> Option<BTreeSet<u32>> {
    let mut sites = BTreeSet::new();
    let mut pending = vec![begin];
    while let Some(site) = pending.pop() {
        if site != continuation && sites.insert(site) {
            pending.extend(facts.successors(site).ok()?.into_iter().flatten());
        }
    }
    sites.remove(&begin);
    for &site in &sites {
        if facts
            .predecessors(site)
            .ok()?
            .iter()
            .any(|from| *from != begin && !sites.contains(from))
        {
            return None;
        }
    }
    Some(sites)
}

fn sparse_readers(
    plan: &Plan,
    facts: &NativeProgramFacts<'_>,
    value: Id,
    checked: &mut BTreeSet<u32>,
) -> bool {
    use mech_core::DimensionExpr::Constant;
    let body = schema(plan, value);
    if !matrix::is_float_matrix(body)
        || !matches!(body, S::Matrix { dimensions, .. } if !dimensions.contains(&Constant(1)))
    {
        return false;
    }
    if !checked.insert(value.get()) {
        return true;
    }
    facts.read_roles(value).is_ok_and(|roles| {
        roles.iter().all(|role| {
            let Read::Action(site) = *role else {
                return false;
            };
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = plan.blocks()[site as usize].action()
            else {
                return false;
            };
            match template.primitive() {
                P::MatrixTranspose | P::MatrixAdd | P::MatrixSubtract | P::MatrixMultiply => {
                    sparse_readers(plan, facts, *output, checked)
                }
                P::MatrixMatmul => true,
                P::MatrixColumns => operands.first() == Some(&value),
                _ => false,
            }
        })
    })
}

impl Flow<'_, '_, '_> {
    pub(super) fn emit_broadcast_indicator(&mut self, indicator: BroadcastIndicator) -> Result<()> {
        let mut arguments = self.text_operand(indicator.rows);
        arguments.extend(self.text_operand(indicator.columns));
        let target = self.new_matrix_value("mech_thin_matrix_broadcast_indicator", &arguments)?;
        self.verify_matrix_axes(indicator.mask, target)?;
        self.verify_matrix_axes(indicator.output, target)?;
        self.write(indicator.output, &[target])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[indicator.continuation as usize], &[]);
        Ok(())
    }

    pub(super) fn emit_indicator(&mut self, indicator: Indicator) -> Result<()> {
        let mut arguments = self.get(indicator.keys);
        let mode = self
            .word_views
            .view(indicator.keys)
            .map_or(0, |view| view.separator + 1);
        arguments.push(self.iconst(mode));
        arguments.push(self.word(indicator.values)?);
        arguments.push(self.iconst(indicator.lanes));
        arguments.extend(indicator.offsets.map(|offset| self.iconst(offset)));
        let target = self.new_matrix_value("mech_thin_matrix_indicator_join", &arguments)?;
        self.write(indicator.output, &[target])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[indicator.continuation as usize], &[]);
        Ok(())
    }
}
