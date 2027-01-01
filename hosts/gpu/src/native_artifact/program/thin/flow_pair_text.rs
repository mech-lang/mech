//! Batch a nested word-pair projection from borrowed String rows.
use super::{
    Action, Id, Loop, NativeCollectionResult, NativeStructuralObservation as Observation,
    NativeStructuralStep as Field, P, Plan, S, Source, U64, aggregate_buffer, split_words,
};
use super::{End, Scalar, Term};
use crate::native_artifact::program::prepare::collection_reductions::after;
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::NativeCollectionLoop;

// Pair parser flags share the delimiter word with the linked text helpers.
pub(super) const SKIP_INVALID_PAIRS: u64 = 1 << 19;

#[derive(Clone, Copy)]
pub(super) enum Input {
    Ready,
    FoldedPairs {
        lines: Id,
        line_separator: u8,
        item_separator: u8,
        labels: Id,
        include_targets: bool,
        skip_invalid: bool,
    },
    SplitLines {
        lines: Id,
        separator: u8,
    },
    ParsePairs {
        rows: Id,
        separator: u8,
        skip_invalid: bool,
    },
}

pub(super) fn derive(facts: &NativeProgramFacts<'_>, splits: &split_words::Splits) -> Batches {
    let plan = facts.plan();
    let mut inputs = vec![None; plan.iterations().len()];
    if cfg!(feature = "thin-general") {
        return combine_batches(facts, inputs);
    }
    for (id, collection) in plan.collections().iter().enumerate() {
        let generators = collection.generators();
        let (outer_id, inner_id, filters) = match *generators {
            [outer, inner] => (outer, inner, None),
            [outer, left, inner, right] => (outer, inner, Some([left, right])),
            _ => continue,
        };
        let Some(outer) = generator(plan, outer_id) else { continue };
        let Some(inner) = generator(plan, inner_id) else { continue };
        inputs[outer_id as usize] = splits
            .generator(inner_id)
            .and_then(|split| input(plan, id as u32, outer, inner, filters, split))
            .or_else(|| {
                if filters.is_none() {
                    split_lines(facts, id as u32, outer, inner)
                } else {
                    None
                }
            });
    }
    combine_batches(facts, inputs)
}

fn generator(plan: &Plan, id: u32) -> Option<&NativeCollectionLoop> {
    match &plan.iterations()[id as usize] {
        Loop::Collection(generator) => Some(generator),
        _ => None,
    }
}

fn input(
    plan: &Plan,
    id: u32,
    outer: &NativeCollectionLoop,
    inner: &NativeCollectionLoop,
    filters: Option<[u32; 2]>,
    split: split_words::Split,
) -> Option<Input> {
    let collection = &plan.collections()[id as usize];
    let (left_filter, right_filter) = match filters {
        Some([left, right]) => (Some(generator(plan, left)?), Some(generator(plan, right)?)),
        None => (None, None),
    };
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
        || after(plan, inner.exit())? != left_filter.unwrap_or(outer).latch()
        || after(plan, collection.push())? != right_filter.unwrap_or(inner).latch()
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
    let (parsed_left, a) = parse_binding(plan, parse_left_at, left, left_filter, outer.latch())?;
    let replace = after(plan, parsed_left)?;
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
    let (parsed_right, b) =
        parse_binding(plan, parse_right_at, inner.element()?, right_filter, inner.latch())?;
    let pack = after(plan, parsed_right)?;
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
        skip_invalid: filters.is_some(),
    })
}

fn split_lines(
    facts: &NativeProgramFacts<'_>,
    id: u32,
    outer: &NativeCollectionLoop,
    inner: &NativeCollectionLoop,
) -> Option<Input> {
    let plan = facts.plan();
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
        || !line_root(facts, *lines)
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

fn line_root(facts: &NativeProgramFacts<'_>, lines: Id) -> bool {
    let plan = facts.plan();
    let Ok([definition]) = facts.definition_sites(lines.get()) else {
        return false;
    };
    let Some(site) = definition.site() else {
        return false;
    };
    matches!(plan.blocks()[site as usize].action(),
        Action::LibraryCall { template, .. } if template.primitive() == P::TextLines)
}

use super::{Read, word_set, word_set_cardinality};
use mech_engine::native_artifact::NativeProgramFacts;

pub(super) struct Batches {
    pub(super) inputs: Vec<Option<Input>>,
    discarded: Vec<bool>,
    prebuilt: Vec<bool>,
    unions: Vec<Option<Id>>,
}

impl Batches {
    pub(super) fn discards(&self, value: Id) -> bool {
        self.discarded[value.get() as usize]
    }

    pub(super) fn prebuilds(&self, value: Id) -> bool {
        self.prebuilt[value.get() as usize]
    }

    pub(super) fn union_source(&self, value: Id) -> Option<Id> {
        self.unions[value.get() as usize]
    }
}

fn combine_batches(facts: &NativeProgramFacts<'_>, inputs: Vec<Option<Input>>) -> Batches {
    let plan = facts.plan();
    let mut batches = Batches {
        inputs,
        discarded: vec![false; plan.values().len()],
        prebuilt: vec![false; plan.values().len()],
        unions: vec![None; plan.values().len()],
    };
    let unrestricted = |value: Id| {
        matches!(
            word_set_cardinality(plan.values()[value.get() as usize].definition()),
            Ok(None)
        )
    };
    for split_id in 0..batches.inputs.len() {
        let Some(Input::SplitLines {
            lines,
            separator: line_separator,
        }) = batches.inputs[split_id]
        else {
            continue;
        };
        let Loop::Collection(split) = &plan.iterations()[split_id] else {
            continue;
        };
        let rows = &plan.collections()[split.collection() as usize];
        let Ok(
            [
                Read::CollectionSource(first),
                Read::CollectionSource(second),
            ],
        ) = facts.read_roles(rows.output())
        else {
            continue;
        };
        for (parse_id, labels_id) in [(*first, *second), (*second, *first)] {
            let Some(Input::ParsePairs {
                rows: parsed_rows,
                separator: item_separator,
                skip_invalid,
            }) = batches.inputs[parse_id as usize]
            else {
                continue;
            };
            if parsed_rows != rows.output() || batches.inputs[labels_id as usize].is_some() {
                continue;
            }
            let (Loop::Collection(parse), Loop::Collection(labels)) = (
                &plan.iterations()[parse_id as usize],
                &plan.iterations()[labels_id as usize],
            ) else {
                continue;
            };
            let pairs = &plan.collections()[parse.collection() as usize];
            let origins = &plan.collections()[labels.collection() as usize];
            if pairs.parent().is_some()
                || origins.parent().is_some()
                || rows.parent().is_some()
                || super::super::super::lower::only_length_is_used(plan, pairs.output())
                || !unrestricted(origins.output())
                || !reads_origins(plan, labels, rows.output(), skip_invalid)
                || facts.strictly_dominates(rows.finish(), parse.initialize()) != Ok(true)
                || facts.strictly_dominates(pairs.finish(), origins.begin()) != Ok(true)
            {
                continue;
            }

            let mut include_targets = false;
            if let Some((target_iteration, targets, union)) =
                matching_target_union(facts, origins.output(), pairs.output(), &unrestricted)
            {
                batches.inputs[target_iteration as usize] = Some(Input::Ready);
                batches.discarded[targets.get() as usize] = true;
                batches.unions[union.get() as usize] = Some(origins.output());
                include_targets = true;
            }
            batches.inputs[split_id] = Some(Input::Ready);
            batches.inputs[parse_id as usize] = Some(Input::FoldedPairs {
                lines,
                line_separator,
                item_separator,
                labels: origins.output(),
                include_targets,
                skip_invalid,
            });
            batches.inputs[labels_id as usize] = Some(Input::Ready);
            batches.discarded[rows.output().get() as usize] = true;
            batches.prebuilt[origins.output().get() as usize] = true;
            break;
        }
    }
    batches
}

fn reads_origins(plan: &Plan, outer: &NativeCollectionLoop, rows: Id, skip_invalid: bool) -> bool {
    let collection = &plan.collections()[outer.collection() as usize];
    let filter = match collection.generators() {
        [_] if !skip_invalid => None,
        [_, filter] if skip_invalid => {
            let Some(filter) = generator(plan, *filter) else { return false };
            Some(filter)
        }
        _ => return false,
    };
    let exact = || {
        let tuple = outer.element()?;
        let left_at = after(plan, outer.body())?;
        let left = field(plan, left_at, tuple, 0)?;
        let right_at = after(plan, left_at)?;
        field(plan, right_at, tuple, 1)?;
        let parse_at = after(plan, right_at)?;
        let (parsed, word) = parse_binding(plan, parse_at, left, filter, outer.latch())?;
        Some(
            after(plan, parsed)? == collection.push()
                && matches!(plan.blocks()[collection.push() as usize].action(),
                Action::CollectionPush { collection, value }
                    if *collection == outer.collection() && *value == word),
        )
    };
    collection.kind() == ComprehensionKind::Set
        && matches!(collection.result(), NativeCollectionResult::Materialized)
        && matches!(outer.source(), Source::Value(source) if *source == rows)
        && after(plan, collection.begin()) == Some(outer.initialize())
        && after(plan, outer.initialize()) == Some(outer.header())
        && after(plan, outer.latch()) == Some(outer.header())
        && after(plan, outer.exit()) == Some(collection.finish())
        && after(plan, collection.push()) == Some(filter.unwrap_or(outer).latch())
        && exact() == Some(true)
}

fn matching_target_union(
    facts: &NativeProgramFacts<'_>,
    origins: Id,
    pairs: Id,
    unrestricted: &impl Fn(Id) -> bool,
) -> Option<(u32, Id, Id)> {
    let plan = facts.plan();
    let [Read::Action(union_site)] = facts.read_roles(origins).ok()? else {
        return None;
    };
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[*union_site as usize].action()
    else {
        return None;
    };
    let targets = match operands.as_ref() {
        [a, b] if *a == origins => *b,
        [a, b] if *b == origins => *a,
        _ => return None,
    };
    if template.primitive() != P::SetUnion
        || !word_set(template.output().body())
        || !unrestricted(targets)
        || facts.read_roles(targets).ok()? != [Read::Action(*union_site)]
    {
        return None;
    }
    let candidate = plan
        .collections()
        .iter()
        .find(|item| item.output() == targets)?;
    let &[iterator] = candidate.generators() else {
        return None;
    };
    let Loop::Collection(generator) = &plan.iterations()[iterator as usize] else {
        return None;
    };
    if candidate.kind() != ComprehensionKind::Set
        || candidate.parent().is_some()
        || !matches!(candidate.result(), NativeCollectionResult::Materialized)
        || !matches!(generator.source(), Source::Value(source) if *source == pairs)
        || after(plan, candidate.begin())? != generator.initialize()
        || after(plan, generator.initialize())? != generator.header()
        || after(plan, generator.latch())? != generator.header()
        || after(plan, generator.exit())? != candidate.finish()
        || after(plan, candidate.push())? != generator.latch()
    {
        return None;
    }
    let pair = generator.element()?;
    let left_at = after(plan, generator.body())?;
    field(plan, left_at, pair, 0)?;
    let right_at = after(plan, left_at)?;
    let right = field(plan, right_at, pair, 1)?;
    if after(plan, right_at)? != candidate.push()
        || !matches!(plan.blocks()[candidate.push() as usize].action(),
            Action::CollectionPush { collection, value }
                if *collection == generator.collection() && *value == right)
    {
        return None;
    }
    Some((iterator, targets, *output))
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
    (*source == tuple && matches!(observation, Observation::CanonicalValue | Observation::U64)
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

// A typed generator over one piece of text performs a decimal conversion,
// then discards the absent value. Recognize both converting the singleton
// row and packing the result of a scalar conversion or parse-u64.
fn parse_binding(
    plan: &Plan,
    site: u32,
    text: Id,
    filter: Option<&NativeCollectionLoop>,
    exit: u32,
) -> Option<(u32, Id)> {
    let Some(filter) = filter else {
        return Some((site, parse(plan, site, text)?));
    };
    let next = after(plan, site)?;
    let word_row = |site, scalar| {
        let Action::LibraryCall { template, operands, output } =
            plan.blocks()[site as usize].action()
        else { return None };
        (template.primitive() == P::MatrixHorizontal(1) && operands.as_ref() == [scalar])
            .then_some(*output)
    };
    let decimal_conversion = |site, text, scalar| {
        let Action::LibraryCall { template, operands, output } =
            plan.blocks()[site as usize].action()
        else { return None };
        let primitive = template.primitive();
        (operands.as_ref() == [text]
            && (primitive == P::OptionalU64Conversion
                || scalar && primitive == P::NumberParseU64))
            .then_some(*output)
    };
    let row = if let Some(row) = word_row(site, text) {
        decimal_conversion(next, row, false)?
    } else {
        word_row(next, decimal_conversion(site, text, true)?)?
    };
    if !matches!(filter.source(), Source::Value(source) if *source == row)
        || after(plan, next)? != filter.initialize()
        || after(plan, filter.initialize())? != filter.header()
        || after(plan, filter.latch())? != filter.header()
        || after(plan, filter.exit())? != exit
    {
        return None;
    }
    let option = filter.element()?;
    let test = after(plan, filter.body())?;
    let block = &plan.blocks()[test as usize];
    let Action::Structural { source, path, observation, output } = block.action()
    else { return None };
    let Term::Scalar(End::Branch { condition, yes, no }) = block.terminator()
    else { return None };
    if *source != option || !path.is_empty() || condition != *output || no != filter.latch()
        || !matches!(observation, Observation::OptionPresent)
    {
        return None;
    }
    let payload = if matches!(plan.blocks()[yes as usize].action(), Action::Scalar(Scalar::None)) {
        after(plan, yes)?
    } else {
        yes
    };
    let Action::Structural { source, path, observation, output } =
        plan.blocks()[payload as usize].action()
    else { return None };
    (*source == option
        && matches!(path.as_ref(), [Field::OptionPayload {}])
        && matches!(observation, Observation::U64 | Observation::CanonicalValue)
        && plan.values()[output.get() as usize].definition().body() == &U64)
        .then_some((payload, *output))
}

#[derive(Clone, Copy)]
pub(super) struct GraphText {
    pub(super) input: Id,
    pub(super) delimiters: u64,
}

impl Batches {
    /// The row split and decimal pair comprehension feed only the symmetric
    /// graph builder. A fused reader can eliminate both temporary matrices.
    pub(super) fn private_graph_input(&self, facts: &NativeProgramFacts<'_>, edges: Id, graph: u32) -> Option<(u32, GraphText)> {
        let plan = facts.plan();
        let link_rows = plan.collections().iter().find(|row| row.output() == edges)?;
        let [parser, ..] = link_rows.generators() else { return None; };
        let Input::ParsePairs { rows, separator: word_separator, skip_invalid } =
            self.inputs[*parser as usize]?
        else { return None; };
        let line_rows = plan.collections().iter().find(|row| row.output() == rows)?;
        let [splitter, _] = line_rows.generators() else { return None; };
        let Input::SplitLines { lines, separator: line_separator } = self.inputs[*splitter as usize]? else { return None; };
        if after(plan, line_rows.finish())? != link_rows.begin()
            || after(plan, link_rows.finish())? != graph
            || facts.read_roles(rows).ok()? != [Read::CollectionSource(*parser)]
        {
            return None;
        }
        let [view] = facts.definition_sites(lines.get()).ok()? else { return None; };
        let Action::LibraryCall { template, operands, .. } = plan.blocks()[view.site()? as usize].action() else { return None; };
        let [text] = operands.as_ref() else { return None; };
        let [source] = facts.definition_sites(text.get()).ok()? else { return None; };
        if template.primitive() != P::TextLines
            || facts.read_roles(lines).ok()? != [Read::CollectionSource(*splitter)]
            || source.site().is_some_and(|site| facts.strictly_dominates(site, line_rows.begin()) != Ok(true))
            || plan.activation_boundary().is_some_and(|site| (line_rows.begin()..graph).contains(&site))
        {
            return None;
        }
        let next_projection = |begin| {
            let Action::CollectionBegin { collection } = plan.blocks().get(begin as usize)?.action() else { return None; };
            let projection = plan.collections().get(*collection as usize)?;
            let [iterator] = projection.generators() else { return None; };
            Some((*iterator, after(plan, projection.finish())?))
        };
        let (forward, reversed_begin) = next_projection(graph)?;
        let (reversed, _) = next_projection(reversed_begin)?;
        let [Read::CollectionSource(a), Read::CollectionSource(b)] = facts.read_roles(edges).ok()? else { return None; };
        if [*a, *b] != [forward, reversed] && [*b, *a] != [forward, reversed] { return None; }
        let delimiters = u64::from(line_separator) | (u64::from(word_separator) << 8)
            | (u64::from(skip_invalid) * SKIP_INVALID_PAIRS);
        Some((line_rows.begin(), GraphText { input: *text, delimiters }))
    }
}
