//! Batch a nested word-pair projection from borrowed String rows.
use super::{
    Action, Id, Loop, NativeCollectionResult, NativeStructuralObservation as Observation,
    NativeStructuralStep as Field, P, Plan, S, Source, U64, aggregate_buffer, split_words,
};
use super::{End, Scalar, Term};
use crate::native_artifact::program::prepare::collection_reductions::after;
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::NativeCollectionLoop;

#[derive(Clone, Copy)]
pub(super) enum Input {
    SplitLines { lines: Id, separator: u8 },
    ParsePairs { rows: Id, separator: u8 },
}

pub(super) fn derive(plan: &Plan, splits: &split_words::Splits) -> Vec<Option<Input>> {
    let mut inputs = vec![None; plan.iterations().len()];
    for (id, collection) in plan.collections().iter().enumerate() {
        let &[outer_id, inner_id] = collection.generators() else {
            continue;
        };
        let (Loop::Collection(outer), Loop::Collection(inner)) = (
            &plan.iterations()[outer_id as usize],
            &plan.iterations()[inner_id as usize],
        ) else {
            continue;
        };
        inputs[outer_id as usize] = splits
            .generator(inner_id)
            .and_then(|split| input(plan, id as u32, outer, inner, split))
            .or_else(|| split_lines(plan, id as u32, outer, inner));
    }
    inputs
}

fn input(
    plan: &Plan,
    id: u32,
    outer: &NativeCollectionLoop,
    inner: &NativeCollectionLoop,
    split: split_words::Split,
) -> Option<Input> {
    let collection = &plan.collections()[id as usize];
    let schema = |value: Id| plan.values()[value.get() as usize].definition().body();
    let Source::Value(rows) = outer.source() else {
        return None;
    };
    if collection.kind() != ComprehensionKind::Matrix
        || !matches!(collection.result(), NativeCollectionResult::Materialized)
        || !tuple_row(schema(*rows), &S::String)
        || !tuple_row(schema(collection.output()), &U64)
        || after(plan, collection.begin())? != outer.initialize()
        || after(plan, outer.initialize())? != outer.header()
        || after(plan, inner.initialize())? != inner.header()
        || after(plan, outer.latch())? != outer.header()
        || after(plan, inner.latch())? != inner.header()
        || after(plan, outer.exit())? != collection.finish()
        || after(plan, inner.exit())? != outer.latch()
        || after(plan, collection.push())? != inner.latch()
    {
        return None;
    }
    let element = outer.element()?;
    let left_site = after(plan, outer.body())?;
    let left = field(plan, left_site, element, 0)?;
    let right_site = after(plan, left_site)?;
    let right = field(plan, right_site, element, 1)?;
    if right != split.input {
        return None;
    }
    let parse_left_at = after(plan, right_site)?;
    let a = parse(plan, parse_left_at, left)?;
    let replace = after(plan, parse_left_at)?;
    if !matches!(plan.blocks()[replace as usize].action(),
        Action::LibraryCall { template, operands, .. }
            if template.primitive() == P::TextReplace && operands.first() == Some(&right))
    {
        return None;
    }
    let split_at = after(plan, replace)?;
    if after(plan, split_at)? != inner.initialize()
        || !matches!(plan.blocks()[split_at as usize].action(),
            Action::LibraryCall { template, .. } if template.primitive() == P::TextSplit)
    {
        return None;
    }
    let parse_right_at = after(plan, inner.body())?;
    let b = parse(plan, parse_right_at, inner.element()?)?;
    let pack = after(plan, parse_right_at)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[pack as usize].action()
    else {
        return None;
    };
    if template.primitive() != P::CompositePack(2)
        || operands.as_ref() != [a, b]
        || after(plan, pack)? != collection.push()
        || !matches!(plan.blocks()[collection.push() as usize].action(),
            Action::CollectionPush { collection, value } if *collection == id && value == output)
    {
        return None;
    }
    Some(Input::ParsePairs {
        rows: *rows,
        separator: split.separator,
    })
}

fn split_lines(
    plan: &Plan,
    id: u32,
    outer: &NativeCollectionLoop,
    inner: &NativeCollectionLoop,
) -> Option<Input> {
    let collection = &plan.collections()[id as usize];
    let Source::Value(lines) = outer.source() else {
        return None;
    };
    if collection.kind() != ComprehensionKind::Matrix
        || !matches!(collection.result(), NativeCollectionResult::Materialized)
        || !super::lines(plan.values()[lines.get() as usize].definition().body())
        || !tuple_row(
            plan.values()[collection.output().get() as usize]
                .definition()
                .body(),
            &S::String,
        )
        || !line_root(plan, *lines)
        || after(plan, outer.initialize())? != outer.header()
        || after(plan, inner.initialize())? != inner.header()
        || after(plan, outer.latch())? != outer.header()
        || after(plan, inner.latch())? != inner.header()
        || after(plan, outer.exit())? != collection.finish()
        || after(plan, inner.exit())? != outer.latch()
        || after(plan, collection.push())? != inner.latch()
    {
        return None;
    }
    let split = after(plan, outer.body())?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[split as usize].action()
    else {
        return None;
    };
    let &[line, separator] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != P::TextSplitOnce || Some(line) != outer.element() {
        return None;
    }
    let separator = plan
        .constants()
        .iter()
        .find(|constant| constant.value() == separator)?;
    let super::ValueData::String(separator) = separator.constant().data() else {
        return None;
    };
    let &[separator] = separator.as_bytes() else {
        return None;
    };
    if !separator.is_ascii() {
        return None;
    }
    let pack = after(plan, split)?;
    let Action::LibraryCall {
        template,
        operands,
        output: vector,
    } = plan.blocks()[pack as usize].action()
    else {
        return None;
    };
    if template.primitive() != P::MatrixHorizontal(1)
        || operands.as_ref() != [*output]
        || !matches!(inner.source(), Source::Value(source) if source == vector)
        || after(plan, pack)? != inner.initialize()
    {
        return None;
    }
    let present = after(plan, inner.body())?;
    let Action::Structural {
        source,
        path,
        observation,
        output,
    } = plan.blocks()[present as usize].action()
    else {
        return None;
    };
    let Term::Scalar(End::Branch { condition, yes, no }) =
        plan.blocks()[present as usize].terminator()
    else {
        return None;
    };
    if Some(*source) != inner.element()
        || !path.is_empty()
        || !matches!(observation, Observation::OptionPresent)
        || condition != *output
        || no != inner.latch()
    {
        return None;
    }
    let payload = if matches!(
        plan.blocks()[yes as usize].action(),
        Action::Scalar(Scalar::None)
    ) {
        after(plan, yes)?
    } else {
        yes
    };
    let Action::Structural {
        source: option,
        path,
        observation,
        output,
    } = plan.blocks()[payload as usize].action()
    else {
        return None;
    };
    if option != source
        || !matches!(path.as_ref(), [Field::OptionPayload {}])
        || !matches!(observation, Observation::CanonicalValue)
        || after(plan, payload)? != collection.push()
        || !matches!(plan.blocks()[collection.push() as usize].action(),
            Action::CollectionPush { collection, value } if *collection == id && value == output)
    {
        return None;
    }
    Some(Input::SplitLines {
        lines: *lines,
        separator,
    })
}

fn line_root(plan: &Plan, lines: Id) -> bool {
    let facts = plan.facts();
    let Ok([definition]) = facts.definition_sites(lines.get()) else {
        return false;
    };
    let Some(site) = definition.site() else {
        return false;
    };
    matches!(plan.blocks()[site as usize].action(),
        Action::LibraryCall { template, .. } if template.primitive() == P::TextLines)
}

fn tuple_row(body: &S, item: &S) -> bool {
    aggregate_buffer(body)
        && matches!(body, S::Matrix { element, .. }
        if matches!(element.as_ref(), S::Tuple(fields) if matches!(fields.as_ref(), [a, b] if a == item && b == item)))
}

fn field(plan: &Plan, site: u32, tuple: Id, ordinal: u32) -> Option<Id> {
    let Action::Structural {
        source,
        path,
        observation,
        output,
    } = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    (*source == tuple && matches!(observation, Observation::CanonicalValue)
        && matches!(path.as_ref(), [Field::TupleItem { ordinal: selected }] if *selected == ordinal))
        .then_some(*output)
}

fn parse(plan: &Plan, site: u32, text: Id) -> Option<Id> {
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    (template.primitive() == P::NumberParseU64
        && operands.as_ref() == [text]
        && template.output().body() == &U64)
        .then_some(*output)
}
