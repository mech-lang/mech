//! A total scalar selection over the completed reduction feeds a scalar
//! broadcast. Prove the source path and every eliminated use before emission.
use super::{Kernel, Operation, PreparedNativeProgram, Recipe};
use crate::native_artifact::program::{
    codegen::numeric_product_epilogues::{CompactReducedOperand, CompactReductionTail},
    compact::layout::Layout,
    prepare::{
        numeric_maps::{Region, immutable_before},
        numeric_product_epilogues::Candidate,
    },
};
use crate::native_artifact::{codegen::common::ssa_words::Words, compiler::f64_unary};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;
use mech_core::ValueData;
use mech_engine::{
    ComprehensionKind,
    native_artifact::{
        NativeCollectionResult as ResultKind, NativeCollectionSource as CollectionSource,
        NativeControlLoop as Loop, NativeIterationAction as Action,
        NativeIterationTerminator as Terminator, NativeMatchAction as Scalar,
        NativeMatchTerminator as Term, NativeMatchValue as Source, NativeProgramFacts as Facts,
        NativeProgramReadRole as Read, NativeScalarKind as Kind, NativeScalarOp as Op,
    },
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Cell {
    Reduced,
    Word(Source),
}
impl Cell {
    fn value(
        self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
    ) -> CompactReducedOperand {
        match self {
            Self::Reduced => CompactReducedOperand::Cell,
            Self::Word(value) => CompactReducedOperand::Scalar(read_f64(b, words, layout, value)),
        }
    }
}

#[derive(Clone, Copy)]
enum Known {
    Flag(bool),
    Cell(Cell),
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Comparison {
    op: Op,
    operands: [Cell; 2],
}

fn kind(facts: &Facts<'_>, value: Source) -> Option<Kind> {
    facts
        .plan()
        .values()
        .get(value.get() as usize)?
        .scalar_kind()
}

fn root_float(facts: &Facts<'_>, entry: u32, value: Source) -> bool {
    kind(facts, value) == Some(Kind::F64) && immutable_before(facts, value, entry, None) == Ok(true)
}

/// Traverse the two outcomes of the sole typed comparison. The only
/// selected effects must be one F64 push, either of the input or of an
/// already available scalar. An unreachable exhaustiveness reject is fine.
fn outcome(
    facts: &Facts<'_>,
    region: &Region,
    loop_body: u32,
    latch: u32,
    entry: u32,
    comparison_holds: bool,
) -> Option<(Comparison, Cell)> {
    let plan = facts.plan();
    let mut values = BTreeMap::from([(region.element, Known::Cell(Cell::Reduced))]);
    for constant in plan.constants() {
        if let ValueData::Bool(value) = constant.constant().data() {
            values.insert(constant.value().get(), Known::Flag(*value));
        }
    }
    let read = |values: &BTreeMap<_, _>, source: Source| {
        values
            .get(&source.get())
            .copied()
            .or_else(|| root_float(facts, entry, source).then_some(Known::Cell(Cell::Word(source))))
    };
    let flag = |values: &BTreeMap<_, _>, source| match read(values, source)? {
        Known::Flag(value) => Some(value),
        _ => None,
    };
    let cell = |values: &BTreeMap<_, _>, source| match read(values, source)? {
        Known::Cell(value) => Some(value),
        _ => None,
    };
    let mut site = loop_body;
    let mut visited = BTreeSet::new();
    let mut comparison = None;
    let mut result = None;
    while site != latch {
        if !region.body.contains(&site) || !visited.insert(site) {
            return None;
        }
        let block = plan.blocks().get(site as usize)?;
        match block.action() {
            Action::CollectionElement { iteration }
                if *iteration == region.iteration && site == loop_body => {}
            Action::Scalar(Scalar::None) => {}
            Action::Scalar(Scalar::Copy { source, output }) => {
                values.insert(output.get(), read(&values, *source)?);
            }
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) if comparison.is_none()
                && matches!(
                    op,
                    Op::F64Eq | Op::F64Ne | Op::F64Lt | Op::F64Le | Op::F64Gt | Op::F64Ge
                ) =>
            {
                let [left, right] = operands.as_ref() else {
                    return None;
                };
                comparison = Some(Comparison {
                    op: *op,
                    operands: [cell(&values, *left)?, cell(&values, *right)?],
                });
                values.insert(output.get(), Known::Flag(comparison_holds));
            }
            Action::CollectionPush { collection, value }
                if *collection == region.collection
                    && value.get() == region.result
                    && result.is_none() =>
            {
                result = Some(cell(&values, *value)?);
            }
            _ => return None,
        }
        site = match block.terminator() {
            Terminator::Scalar(Term::Jump(next)) => next,
            Terminator::Scalar(Term::Branch { condition, yes, no }) => {
                if flag(&values, condition)? { yes } else { no }
            }
            Terminator::Scalar(Term::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                if flag(&values, left)? == flag(&values, right)? {
                    yes
                } else {
                    no
                }
            }
            _ => return None,
        };
    }
    Some((comparison?, result?))
}

fn jump(facts: &Facts<'_>, site: u32) -> Option<u32> {
    let Terminator::Scalar(Term::Jump(next)) =
        facts.plan().blocks().get(site as usize)?.terminator()
    else {
        return None;
    };
    Some(next)
}

fn skip_empty(facts: &Facts<'_>, mut site: u32, sites: &mut BTreeSet<u32>) -> Option<u32> {
    while matches!(
        facts.plan().blocks().get(site as usize)?.action(),
        Action::Scalar(Scalar::None)
    ) {
        if !sites.insert(site) || facts.plan().blocks()[site as usize].iteration().is_some() {
            return None;
        }
        site = jump(facts, site)?;
    }
    Some(site)
}

fn read_f64(b: &mut FunctionBuilder<'_>, words: &Words, layout: &Layout, value: Source) -> Value {
    let raw = words.read(b, layout.slot(value.get()));
    b.ins().bitcast(types::F64, MemFlags::new(), raw)
}

#[derive(Clone)]
pub(super) struct Tail {
    pub(super) exit: usize,
    pub(super) store: usize,
    pub(super) output: Source,
    pub(super) operation: Operation,
    pub(super) sites: BTreeSet<u32>,
    comparison: Comparison,
    arms: [Cell; 2],
    scalar: Source,
    unary: Option<Op>,
    scalar_first: bool,
}

impl Tail {
    pub(super) fn derive(
        prepared: &PreparedNativeProgram,
        recipe: &Candidate,
        actions: &[Recipe],
    ) -> Option<Self> {
        let plan = prepared.plan();
        if recipe.parent.is_some() {
            return None;
        }
        let facts = plan.facts();
        let begin = recipe.resume;
        let Action::CollectionBegin { collection } = plan.blocks().get(begin as usize)?.action()
        else {
            return None;
        };
        let definition = plan.collections().get(*collection as usize)?;
        let [iteration] = definition.generators() else {
            return None;
        };
        let Loop::Collection(generator) = plan.iterations().get(*iteration as usize)? else {
            return None;
        };
        let region = prepared
            .metadata()
            .numeric_maps
            .at_header(generator.header() as usize)?;
        if definition.kind() != ComprehensionKind::Matrix
            || definition.parent().is_some()
            || definition.parent_collection().is_some()
            || !matches!(definition.result(), ResultKind::Materialized)
            || region.collection != *collection
            || region.iteration != *iteration
            || region.output != definition.output().get()
            || region.input_width != 8
            || region.output_width != 8
            || region.range
            || region.rectangle.is_some()
            || region.reduction.is_some()
            || !region.nested.is_empty()
            || !region.matrices.is_empty()
            || !region.reads.is_empty()
            || !matches!(generator.source(), CollectionSource::Value(source) if *source == recipe.output)
            || facts.read_roles(recipe.output).ok()? != [Read::CollectionSource(*iteration)]
        {
            return None;
        }
        let (comparison, yes) = outcome(
            &facts,
            region,
            generator.body(),
            generator.latch(),
            recipe.entry,
            true,
        )?;
        let (other, no) = outcome(
            &facts,
            region,
            generator.body(),
            generator.latch(),
            recipe.entry,
            false,
        )?;
        if comparison != other {
            return None;
        }

        let mut sites: BTreeSet<_> = region.sites.iter().copied().collect();
        sites.extend([
            begin,
            generator.initialize(),
            generator.exit(),
            definition.finish(),
        ]);
        if skip_empty(&facts, jump(&facts, begin)?, &mut sites)? != generator.initialize()
            || jump(&facts, generator.initialize())? != generator.header()
        {
            return None;
        }
        // The loop exit itself is part of the collection. Follow its empty
        // path without requiring it to be new in the region inventory.
        let mut site = generator.exit();
        if site != definition.finish() {
            if !matches!(
                plan.blocks()[site as usize].action(),
                Action::Scalar(Scalar::None)
            ) || skip_empty(&facts, jump(&facts, site)?, &mut sites)? != definition.finish()
            {
                return None;
            }
        }
        site = skip_empty(&facts, jump(&facts, definition.finish())?, &mut sites)?;
        let scalar_seed = if let Action::Scalar(Scalar::Primitive {
            op,
            operands,
            output,
        }) = plan.blocks().get(site as usize)?.action()
        {
            let [source] = operands.as_ref() else {
                return None;
            };
            if !matches!(op, Op::F64Sqrt | Op::F64Neg) || kind(&facts, *output) != Some(Kind::F64) {
                return None;
            }
            sites.insert(site);
            site = skip_empty(&facts, jump(&facts, site)?, &mut sites)?;
            Some((*source, *op, *output))
        } else {
            None
        };
        let Recipe::Numeric {
            operation,
            operands,
            output,
        } = actions.get(site as usize)?
        else {
            return None;
        };
        let Kernel::Elementwise(_) = operation.kernel else {
            return None;
        };
        let [left, right] = operands.as_ref() else {
            return None;
        };
        let mapped = definition.output();
        let (coefficient, scalar_first) = match (*left == mapped, *right == mapped) {
            (true, false) => (*right, false),
            (false, true) => (*left, true),
            _ => return None,
        };
        if facts.read_roles(mapped).ok()? != [Read::Action(site)] {
            return None;
        }
        let (scalar, unary) = match scalar_seed {
            Some((source, op, result))
                if result == coefficient
                    && facts.read_roles(result).ok()? == [Read::Action(site)] =>
            {
                (source, Some(op))
            }
            Some(_) => return None,
            None => (coefficient, None),
        };
        if !root_float(&facts, recipe.entry, scalar) {
            return None;
        }
        sites.insert(site);
        for &inside in &sites {
            if plan.activation_boundary() == Some(inside)
                || facts.predecessors(inside).ok()?.iter().any(|&before| {
                    !sites.contains(&before) && (inside != begin || before != recipe.end)
                })
            {
                return None;
            }
        }
        let exit = jump(&facts, site)?;
        if sites.contains(&exit) {
            return None;
        }
        Some(Self {
            exit: exit as usize,
            store: site as usize,
            output: *output,
            operation: *operation,
            sites,
            comparison,
            arms: [yes, no],
            scalar,
            unary,
            scalar_first,
        })
    }

    pub(super) fn available_before(&self, facts: &Facts<'_>, entry: u32) -> bool {
        let available = |value: Source| {
            facts
                .definition_sites(value.get())
                .is_ok_and(|sites| sites.len() == 1)
                && root_float(facts, entry, value)
        };
        available(self.scalar)
            && self
                .comparison
                .operands
                .into_iter()
                .chain(self.arms)
                .all(|cell| match cell {
                    Cell::Reduced => true,
                    Cell::Word(value) => available(value),
                })
    }

    pub(super) fn bind(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
    ) -> CompactReductionTail {
        let scalar = read_f64(b, words, layout, self.scalar);
        let scalar = self.unary.map_or(scalar, |op| {
            let value = f64_unary(b, op, scalar);
            if op == Op::F64Sqrt {
                b.func.preserve_value_placement(value);
            }
            value
        });
        let Kernel::Elementwise(operation) = self.operation.kernel else {
            unreachable!("proved scalar broadcast");
        };
        CompactReductionTail {
            comparison: self.comparison.op,
            compared: self
                .comparison
                .operands
                .map(|cell| cell.value(b, words, layout)),
            arms: self.arms.map(|cell| cell.value(b, words, layout)),
            operation,
            scalar,
            scalar_first: self.scalar_first,
        }
    }
}
