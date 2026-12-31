//! Selected leaf calls on the thin control representation.
use super::{
    Flow, Helper, I64, Id, IntCC, MemFlags, NativeProgramLibraryTemplate, P, Plan, Result, S, Scope, U64,
    Value, ValueData, U128, aggregate_buffer, backend, flat_buffer, lines, shapes, types, wide,
    pair_set, set_buffer, word_set, words, private_rows,
};
use cranelift_codegen::ir::InstBuilder;
use mech_core::DimensionExpr;
use crate::native_artifact::program::prepare::collection_reductions::after;
use mech_engine::native_artifact::{NativeProgramFacts, NativeProgramReadRole};

pub(super) fn open_union_with_empty(plan: &Plan, output: Id, right: Id) -> bool {
    let body = plan.values()[output.get() as usize].definition().body();
    set_buffer(body) && matches!(body, S::Set {
        cardinality: mech_core::CardinalitySpec::Dynamic { upper_bound: None }, ..
    }) && plan.constants().iter().any(|entry| {
        entry.value() == right
            && matches!(entry.constant().data(), ValueData::Set(set) if set.elements().is_empty())
    })
}

/// An inline reverse result is borrowed until the final stdout publication.
fn published_text_only(facts: &NativeProgramFacts<'_>, mut text: Id) -> bool {
    let plan = facts.plan();
    if plan.effects().len() != 1 {
        return false;
    }
    for _ in plan.values() {
        match facts.read_roles(text) {
            Ok([NativeProgramReadRole::Effect(_)]) => return true,
            Ok([NativeProgramReadRole::Action(site)]) => {
                let block = &plan.blocks()[*site as usize];
                let super::Action::Scalar(super::Scalar::Copy { source, output }) = block.action() else {
                    return false;
                };
                if block.iteration().is_some() || *source != text {
                    return false;
                }
                text = *output;
            }
            _ => return false,
        }
    }
    false
}

/// Only one producer may borrow the shared scratch following the line
/// descriptor. Its consumers were checked by published_text_only.
pub(super) fn single_reverse_publication(
    facts: &NativeProgramFacts<'_>,
    ranges: &[Option<super::strings::Endpoints>],
) -> Option<Id> {
    let plan = facts.plan();
    let mut candidates = plan.blocks().iter().filter_map(|block| {
        let super::Action::LibraryCall { template, operands, output } = block.action() else {
            return None;
        };
        let &[_, range] = operands.as_ref() else { return None };
        (block.iteration().is_none()
            && template.primitive() == P::StringRangeAccess
            && matches!(ranges[range.get() as usize], Some(super::strings::Endpoints::Reverse))
            && matches!(facts.definition_sites(output.get()), Ok([_]))
            && published_text_only(facts, *output))
        .then_some(*output)
    });
    let output = candidates.next()?;
    candidates.next().is_none().then_some(output)
}

/// A row or column assembled from scalar cells or single-cell matrices.
pub(super) fn fixed_vector_lanes(
    plan: &super::Plan,
    template: &NativeProgramLibraryTemplate,
    operands: &[Id],
) -> Option<usize> {
    let body = template.output().body();
    let varying_axis = match template.primitive() {
        P::MatrixHorizontal(_) => 1,
        P::MatrixVertical(_) => 0,
        _ => return None,
    };
    let S::Matrix { element, dimensions } = body else {
        return None;
    };
    let mut expected = [super::D::Constant(1), super::D::Constant(1)];
    expected[varying_axis] = super::D::Constant(operands.len() as u64);
    if operands.is_empty()
        || !(words(body) || aggregate_buffer(body))
        || dimensions.as_ref() != expected
        || !operands.iter().all(|id| {
            let body = plan.values()[id.get() as usize].definition().body();
            body == element.as_ref()
                || matches!(body, S::Matrix { element: cell, dimensions }
                    if cell == element && dimensions.as_ref() == [super::D::Constant(1), super::D::Constant(1)])
        })
    {
        return None;
    }
    super::width(element).ok().filter(|lanes| *lanes > 0)
}

/// Word vectors can concatenate their flat buffers when the shared axis
/// is proven to contain one element for every operand.
pub(super) fn word_vector_concat(template: &NativeProgramLibraryTemplate) -> bool {
    let shared_axis = match template.primitive() {
        P::MatrixHorizontal(_) => 0,
        P::MatrixVertical(_) => 1,
        _ => return false,
    };
    // Each block must have the same inline cell layout. In particular,
    // tuples of words concatenate by copying complete cells in lane order.
    fn inline_cell(cell: &S) -> bool {
        match cell {
            &I64 | &U64 => true,
            S::Tuple(fields) => !fields.is_empty() && fields.iter().all(inline_cell),
            _ => false,
        }
    }
    let S::Matrix { element: cell, .. } = template.output().body() else {
        return false;
    };
    if !inline_cell(cell) {
        return false;
    }
    if let [input] = template.inputs()
        && input.body() == template.output().body()
        && wide::is_word_row(input.body(), cell)
    {
        return true;
    }
    let compatible = |body: &S| {
        matches!(body, S::Matrix { element, dimensions }
            if element == cell && dimensions.len() == 2
                && dimensions[shared_axis] == super::D::Constant(1))
    };
    !template.inputs().is_empty()
        && compatible(template.output().body())
        && template.inputs().iter().all(|input| {
            input.body() == cell.as_ref() || compatible(input.body())
        })
}

// The exact singleton is consumed immediately by one generator. Its checked
// element already exists, so passing it directly preserves the iterable visit.
pub(super) fn singleton_cells(facts: &NativeProgramFacts<'_>) -> Vec<Option<Id>> {
    let plan = facts.plan();
    let mut cells = vec![None; plan.values().len()];
    for (site, block) in plan.blocks().iter().enumerate() {
        let super::Action::LibraryCall { template, operands, output } = block.action() else { continue };
        let [cell] = operands.as_ref() else { continue };
        let Ok([NativeProgramReadRole::CollectionSource(iteration)]) = facts.read_roles(*output) else { continue };
        let super::Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else { continue };
        let S::Matrix { element, .. } = template.output().body() else { continue };
        if plan.values()[cell.get() as usize].definition().body() == element.as_ref()
            && after(plan, site as u32) == Some(generator.initialize())
            && fixed_vector_lanes(plan, template, operands).is_some()
        {
            cells[output.get() as usize] = Some(*cell);
        }
    }
    cells
}

#[derive(Clone, Copy)]
pub(super) enum CanonicalSetBuilder {
    Copy { source: Id, reuse_buffer: bool },
    TaggedUnion,
}

#[derive(Clone, Copy)]
pub(super) struct TaggedSetUnion {
    pub(super) keys: Id,
    pub(super) prior: Id,
    pub(super) tag: Id,
    pub(super) tag_first: bool,
}

fn after_empty(plan: &super::Plan, site: u32) -> Option<u32> {
    use super::{Action, Scalar};

    let mut next = after(plan, site)?;
    for _ in plan.blocks() {
        if !matches!(plan.blocks()[next as usize].action(), Action::Scalar(Scalar::None)) {
            return Some(next);
        }
        next = after(plan, next)?;
    }
    None
}

/// A first-only projection can stop after the first tuple when every
/// iteration consists solely of reading a field and appending it. Refuse
/// filters, additional generators and expressions that could still fail.
pub(super) fn projects_row_tag(facts: &NativeProgramFacts<'_>, iteration: u32) -> bool {
    use super::{Action, Loop, NativeStructuralObservation as Observation, NativeStructuralStep as Step, Source};
    let plan = facts.plan();
    let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else { return false };
    let (Source::Value(source), Some(item)) = (generator.source(), generator.element()) else { return false };
    let collection = &plan.collections()[generator.collection() as usize];
    if collection.generators() != [iteration]
        || !super::row_set(plan.values()[source.get() as usize].definition().body())
        || after(plan, collection.push()) != Some(generator.latch())
        || after(plan, generator.latch()) != Some(generator.header())
    {
        return false;
    }
    let Some(site) = after_empty(plan, generator.body()) else { return false };
    let Action::Structural { source, path, observation: Observation::U64, output } =
        plan.blocks()[site as usize].action()
    else { return false };
    *source == item
        && matches!(path.as_ref(), [Step::TupleItem { ordinal: 0 }])
        && after_empty(plan, site) == Some(collection.push())
        && matches!(plan.blocks()[collection.push() as usize].action(),
            Action::CollectionPush { collection, value }
                if *collection == generator.collection() && value == output)
        && matches!(facts.read_roles(*output), Ok([NativeProgramReadRole::Action(reader)]) if *reader == collection.push())
}

/// Preserve canonical order when projecting an existing set directly, or
/// when adding the same field to every element before a single set union.
pub(super) fn canonical_set_builders(
    facts: &NativeProgramFacts<'_>,
    indices: &super::pair_index::Indices,
) -> (Vec<Option<CanonicalSetBuilder>>, Vec<Option<TaggedSetUnion>>) {
    let plan = facts.plan();
    use super::{Action, Loop, NativeCollectionResult, Source};
    use mech_engine::ComprehensionKind;

    let mut builders = vec![None; plan.iterations().len()];
    let mut unions = vec![None; plan.values().len()];
    for (ordinal, collection) in plan.collections().iter().enumerate() {
        let [iteration] = collection.generators() else { continue };
        let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else { continue };
        let (Source::Value(source), Some(item)) = (generator.source(), generator.element()) else { continue };
        let source_kind = plan.values()[source.get() as usize].definition().body();
        let output = plan.values()[collection.output().get() as usize].definition();
        let (S::Set { element: source_element, .. }, S::Set { element, .. }) =
            (source_kind, output.body())
        else { continue };
        if collection.kind() != ComprehensionKind::Set
            || !matches!(collection.result(), NativeCollectionResult::Materialized)
            || !set_buffer(output.body())
            || !matches!(super::word_set_cardinality(output), Ok(None))
            || indices.view(*source).is_some()
            || after(plan, generator.initialize()) != Some(generator.header())
            || after(plan, collection.push()) != Some(generator.latch())
            || after(plan, generator.latch()) != Some(generator.header())
            || after(plan, generator.exit()) != Some(collection.finish())
        {
            continue;
        }
        let Some(body) = after_empty(plan, generator.body()) else { continue };
        let Action::CollectionPush { collection: pushed, value } =
            plan.blocks()[collection.push() as usize].action()
        else { continue };
        if *pushed as usize != ordinal {
            continue;
        }

        if body == collection.push() && *value == item && source_element == element {
            // The source expression still runs before the copy. A fresh
            // pair set can also transfer storage to its sole reader in
            // the same lexical invocation.
            let reuse_buffer = pair_set(output.body())
                && plan.value_scopes()[source.get() as usize]
                    == plan.value_scopes()[collection.output().get() as usize]
                && matches!(facts.read_roles(*source),
                    Ok([NativeProgramReadRole::CollectionSource(reader)]) if reader == iteration)
                && facts.definition_sites(source.get()).is_ok_and(|definitions| {
                    matches!(definitions, [definition] if definition.site().is_some_and(|site|
                        matches!(plan.blocks()[site as usize].action(),
                            Action::LibraryCall { template, .. } if
                                matches!(template.primitive(), P::SetUnion | P::SetDifference))))
                });
            builders[*iteration as usize] =
                Some(CanonicalSetBuilder::Copy { source: *source, reuse_buffer });
            continue;
        }

        if !word_set(source_kind) || !pair_set(output.body())
            || after_empty(plan, body) != Some(collection.push())
        {
            continue;
        }
        let Action::LibraryCall { template, operands, output: pair } = plan.blocks()[body as usize].action()
        else { continue };
        if *pair != *value || template.primitive() != P::CompositePack(2) {
            continue;
        }
        let [left, right] = operands.as_ref() else { continue };
        let (tag, tag_first) = if *left == item { (*right, false) }
            else if *right == item { (*left, true) }
            else { continue };
        let tag_port = &plan.values()[tag.get() as usize];
        let Scope::Immutable { iteration: tag_scope } = plan.value_scopes()[tag.get() as usize]
        else { continue };
        let Ok([tag_definition]) = facts.definition_sites(tag.get()) else { continue };
        if tag_port.definition().body() != &U64
            || !facts.lexical_ancestor(tag_scope, generator.parent())
            || tag_definition.site().is_some_and(|site| {
                facts.strictly_dominates(site, generator.initialize()) != Ok(true)
            })
        {
            continue;
        }

        let result = collection.output();
        let Ok([NativeProgramReadRole::Action(site)]) = facts.read_roles(result) else { continue };
        let Action::LibraryCall { template, operands, output: merged } =
            plan.blocks()[*site as usize].action()
        else { continue };
        if template.primitive() != P::SetUnion
            || !pair_set(template.output().body())
            || after(plan, collection.finish()) != Some(*site)
        {
            continue;
        }
        let [left, right] = operands.as_ref() else { continue };
        let prior = if *left == result { *right } else if *right == result { *left } else { continue };
        if prior == result || !pair_set(plan.values()[prior.get() as usize].definition().body()) {
            continue;
        }
        builders[*iteration as usize] = Some(CanonicalSetBuilder::TaggedUnion);
        unions[merged.get() as usize] = Some(TaggedSetUnion { keys: *source, prior, tag, tag_first });
    }
    (builders, unions)
}

pub(super) fn materializes_word_range(template: &NativeProgramLibraryTemplate) -> bool {
    matches!(
        template.primitive(),
        P::RangeInclusive | P::RangeExclusive | P::RangeIncrementInclusive | P::RangeIncrementExclusive
    ) && (super::super::super::lower::is_open_u64_row(template.output())
        || matches!(template.output().body(), S::Matrix { element, dimensions }
            if element.as_ref() == &U64 && matches!(dimensions.as_ref(),
                [DimensionExpr::Constant(1), DimensionExpr::Constant(_)])))
        && template.inputs().iter().all(|input| input.body() == &U64)
}

impl Flow<'_, '_, '_> {
    // A root (prefix + separator) + suffix needs one allocation. Only
    // postpone the first concatenation when its input is immutable, the
    // separator is a retained literal, and there is exactly one observer.
    // A chain must not defer its interior nodes twice.
    fn deferred_separator(&self, id: Id) -> Option<Id> {
        use super::{Action, Read};
        let [definition] = self.facts.definition_sites(id.get()).ok()? else { return None };
        let site = definition.site()?;
        let [Read::Action(consumer)] = self.facts.read_roles(id).ok()? else { return None };
        let pair = |at: u32| {
            let block = &self.plan.blocks()[at as usize];
            let Action::LibraryCall { template, operands, output } = block.action() else { return None };
            let &[a, b] = operands.as_ref() else { return None };
            let i = output.get() as usize;
            (template.primitive() == P::StringConcat && block.iteration().is_none()
                && self.text_buffers[i].is_none() && !self.line_prefix.elides(*output)
                && !self.text_ops.elides(*output) && !self.reverse_text.elides(*output)
                && self.reverse_text.concat(*output).is_none())
                .then_some((a, b))
        };
        let (prefix, separator) = pair(site)?;
        let (first, second) = pair(*consumer)?;
        if first != id || second == id
            || !matches!(self.constant(separator), Some(ValueData::String(s)) if !s.is_empty())
            || self.plan.value_scopes()[prefix.get() as usize] != (Scope::Immutable { iteration: None })
            || self.facts.definition_sites(prefix.get()).ok()?.iter().any(|d| d.site().and_then(pair).is_some())
        {
            return None;
        }
        Some(separator)
    }

    fn parse_text_word(&mut self, helper: &str, source: Id) -> Result<[Value; 2]> {
        let mut span = self.get(source);
        span.push(self.scratch);
        self.parse_optional_decimal(helper, &span)
    }

    pub(super) fn library(
        &mut self,
        template: &NativeProgramLibraryTemplate,
        operands: &[Id],
        output: Id,
        iteration: Option<u32>,
    ) -> Result<()> {
        if self.text_ops.elides(output) || self.reverse_text.elides(output)
            || self.matrix_histograms[output.get() as usize].is_some()
        {
            return Ok(());
        }
        if self.pair_map_reads.observed[output.get() as usize] {
            return Ok(());
        }
        if let Some(read) = self.pair_map_reads.read_at[output.get() as usize] {
            return self.observe_pair_set(read, operands);
        }
        if let Some(earlier) = self.private_rows.reused_cell(output) {
            return self.copy(earlier, output);
        }
        if self.matrix_library(template.primitive(), operands, output, iteration.is_some())? {
            return Ok(());
        }
        let unsupported = || {
            backend(format!(
                "unsupported thin control operation {:?} returning {:?}",
                template.primitive(),
                template.output().body()
            ))
        };
        let root = iteration.is_none()
            && matches!(
                self.plan.value_scopes()[output.get() as usize],
                Scope::Immutable { iteration: None }
            );
        match (template.primitive(), operands, template.output().body()) {
            (P::TextLines, [text], result) if lines(result) => {
                self.cache_lines(output, *text)?;
                self.copy(*text, output)
            }
            (P::TextSplit, [text], result) if lines(result) => {
                if let Some(view) = self.word_views.view(output) {
                    self.cache_words(view)?;
                    return self.copy(view.input, output);
                }
                if self.split_words.elides(output) {
                    return Ok(());
                }
                let text = self.get(*text);
                self.transform_text("mech_thin_flow_split_words", &text, output)
            }
            (P::TextSplitOnce, [source, separator], S::Option(_)) => {
                let [owner, start, length] = self.get(*source).try_into()
                    .map_err(|_| backend("invalid thin split-once source span"))?;
                let (offset, needle_length, owner, start) =
                    if let Some((offset, needle_length, pointer)) =
                        self.lookup_line_prefix(output, &[owner, start, length])?
                    {
                        (offset, needle_length, self.iconst(u64::MAX), pointer)
                    } else {
                        let [needle, needle_start, needle_length] = self.get(*separator).try_into()
                            .map_err(|_| backend("invalid thin split-once separator span"))?;
                        let offset = self.call("mech_thin_flow_split_once",
                            &[owner, start, length, needle, needle_start, needle_length])?;
                        (offset, needle_length, owner, start)
                    };
                let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, offset, -1);
                self.body.reject(invalid, self.body.failure);
                let found = self.body.b.ins().icmp_imm(IntCC::NotEqual, offset, -2);
                let zero = self.iconst(0);
                let left = self.body.b.ins().select(found, offset, zero);
                let separator = self.body.b.ins().select(found, needle_length, zero);
                let after = self.body.b.ins().iadd(left, separator);
                let right_start = self.body.b.ins().iadd(start, after);
                let right_length = self.body.b.ins().isub(length, after);
                let present = self.body.b.ins().uextend(types::I64, found);
                self.write(output, &[present, owner, start, left, owner, right_start, right_length])
            }
            (P::TextReplace, [source, from, to], S::String) => {
                if self.split_words.elides(output) || self.word_views.replaces(output) {
                    return Ok(());
                }
                let mut spans = self.get(*source);
                spans.extend(self.get(*from));
                spans.extend(self.get(*to));
                self.transform_text("mech_thin_flow_replace", &spans, output)
            }
            (P::NumberFormatRadix, [source, radix], S::String) => {
                let operands = [self.word(*source)?, self.word(*radix)?];
                self.transform_text("mech_thin_flow_format_radix", &operands, output)
            }
            (P::TextJoin | P::TextJoinLines, [text, separator], S::String)
                if root && self.constant(*separator).is_some() =>
            {
                let mut text = self.get(*text);
                text.extend(self.get(*separator));
                let owner = self.call("mech_thin_flow_join_spans", &text)?;
                let missing = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                self.body.reject(missing, self.body.failure);
                self.body.value_slots += 1;
                let text = self.full_text(owner)?;
                self.write(output, &text)
            }
            (op @ (P::StringEqual | P::StringNotEqual), [left, right], S::Bool) => {
                let equal = if let Some(value) = self.compare_ascii_head(*left, *right) {
                    value
                } else if self.constant(*left).is_some() {
                    let value = self.get(*right);
                    self.equal_text_to(&value, *left)?
                } else {
                    let value = self.get(*left);
                    self.equal_text_to(&value, *right)?
                };
                let result = if op == P::StringNotEqual {
                    self.body.b.ins().bxor_imm(equal, 1)
                } else {
                    equal
                };
                self.write(output, &[result])
            }
            (P::StringConcat, [left, right], S::String) => {
                if self.line_prefix.elides(output) {
                    return Ok(());
                }
                if let Some(range) = self.reverse_text.concat(output) {
                    return self.reverse_concat(*left, range, output, root);
                }
                if root && self.deferred_separator(output).is_some() {
                    return self.copy(*left, output);
                }
                let mut spans = self.get(*left);
                spans.extend(self.get(*right));
                let (left_bytes, mut right_bytes) = (spans[2], spans[5]);
                let owner = if let Some(owner) = self.text_buffers[output.get() as usize] {
                    spans.insert(0, owner);
                    let status = self.call("mech_thin_flow_string_concat_into", &spans)?;
                    self.check_status(status);
                    owner
                } else if root {
                    let helper = if let Some(id) = self.deferred_separator(*left) {
                        let literal = self.get(id);
                        spans.push(literal[0]);
                        right_bytes = self.body.b.ins().iadd(right_bytes, literal[2]);
                        "mech_thin_flow_string_concat_separated"
                    } else {
                        "mech_thin_flow_string_concat"
                    };
                    let owner = self.call(helper, &spans)?;
                    let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                    self.body.reject(invalid, self.body.failure);
                    self.body.value_slots += 1;
                    owner
                } else {
                    return Err(backend("thin concatenated text can outlive its iteration"));
                };
                // A successful concatenation checked the byte sum before allocating.
                let bytes = self.body.b.ins().iadd(left_bytes, right_bytes);
                let zero = self.iconst(0);
                self.write(output, &[owner, zero, bytes])
            }
            (op, [input], S::Option(_))
                if super::text_rows::optional_number(op)
                    && self.schema(*input).body() == &S::String =>
            {
                let helper = match op {
                    P::OptionalU64Conversion => "mech_thin_flow_parse_u64",
                    P::OptionalI64Conversion => "mech_thin_flow_parse_i64",
                    P::OptionalF64Conversion => "mech_thin_flow_parse_f64",
                    _ => unreachable!("the selected leaf is an optional number conversion"),
                };
                let [present, value] = self.parse_text_word(helper, *input)?;
                self.write(output, &[present, value])
            }
            (op, [input], kind)
                if super::text_rows::optional_number(op) && aggregate_buffer(kind)
                    && lines(self.schema(*input).body()) =>
            {
                self.parse_text_row(op, *input, output)
            }
            (P::NumberParseU64, [input], S::Option(word)) if word.as_ref() == &U64 => {
                let result = if let Some(view) = self.text_ops.word_suffix(output) {
                    self.parse_last_decimal_word(view)?
                } else if let Some(suffix) = self.text_ops.suffix(output) {
                    self.parse_decimal_suffix(suffix)?
                } else {
                    self.parse_text_word("mech_thin_flow_parse_u64", *input)?
                };
                self.write(output, &result)
            }
            (P::RangeInclusive | P::RangeExclusive | P::RangeIncrementInclusive, _, _)
                if self.string_ranges[output.get() as usize].is_some() =>
            {
                self.emit_string_selector_range(template.primitive(), operands, output)
            }
            (P::StringScalarAccess, [source, position], S::String) => {
                if self.text_ops.is_ascii_head(output) {
                    return self.emit_ascii_head(*source, output);
                }
                let position = self.string_position(*position)?;
                self.string_slice(*source, position, position, output)
            }
            (P::StringRangeAccess, [source, range], S::String)
                if self.string_ranges[range.get() as usize].is_some() =>
            {
                let [first, last] = self
                    .get(*range)
                    .try_into()
                    .map_err(|_| backend("invalid thin string range lanes"))?;
                if matches!(self.string_ranges[range.get() as usize], Some(super::strings::Endpoints::Reverse)) {
                    let mut args = self.get(*source);
                    let inline = self.try_inline_reverse_line(output, &args, first, last);
                    args.extend([first, last]);
                    let (helper, borrowed) =
                        if let Some(target) = self.text_buffers[output.get() as usize] {
                            args.insert(0, target);
                            ("mech_thin_flow_reverse_text", false)
                        } else if root {
                            self.body.value_slots += 1;
                            if published_text_only(self.facts, output) {
                                let slot = self.iconst(self.body.text_builders as u64);
                                self.body.text_builders += 1;
                                args.push(slot);
                                ("mech_thin_flow_reverse_root_text", true)
                            } else {
                                args.insert(0, self.iconst(0));
                                ("mech_thin_flow_reverse_text", false)
                            }
                        } else {
                            return Err(backend("missing private thin reverse text buffer"));
                        };
                    args.push(self.scratch);
                    let owner = self.call(helper, &args)?;
                    let failed = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                    self.body.reject(failed, self.body.failure);
                    let offset = if borrowed {
                        self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0)
                    } else {
                        self.iconst(0)
                    };
                    let size_word = if borrowed { 8 } else { 0 };
                    let bytes = self.body.b.ins()
                        .load(types::I64, MemFlags::trusted(), self.scratch, size_word);
                    if let Some(join) = inline {
                        self.body.b.ins().jump(join, &[owner.into(), offset.into(), bytes.into()]);
                        self.body.b.switch_to_block(join);
                        let words = self.body.b.block_params(join).to_vec();
                        return self.write(output, &words);
                    }
                    return self.write(output, &[owner, offset, bytes]);
                }
                let above_portable = self.body.b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThan,
                    last,
                    mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX as i64,
                );
                self.body.reject(above_portable, self.body.failure);
                self.forward_string_slice(*source, *range, first, last, output)
            }
            (op @ (P::SetContains | P::SetNotContains), [member, set], S::Bool)
                if self.schema(*member).body() == &U64 && word_set(self.schema(*set).body()) =>
            {
                let member = self.word(*member)?;
                let contained = self.query_words(*set, member)?;
                let result = if op == P::SetNotContains {
                    self.body.b.ins().bxor_imm(contained, 1)
                } else {
                    contained
                };
                self.write(output, &[result])
            }
            (op @ (P::SetContains | P::SetNotContains), [member, set], S::Bool)
                if super::maps::pair_key(self.schema(*member).body())
                    && pair_set(self.schema(*set).body()) =>
            {
                let mut args = vec![self.word(*set)?];
                args.extend(self.get(*member));
                let contained = self.call("mech_thin_flow_pair_set_contains", &args)?;
                let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, contained, -1);
                self.body.reject(invalid, self.body.failure);
                let result = if op == P::SetNotContains {
                    self.body.b.ins().bxor_imm(contained, 1)
                } else {
                    contained
                };
                self.write(output, &[result])
            }
            (op @ (P::SetContains | P::SetNotContains), [member, set], S::Bool)
                if super::row_key(self.schema(*member).body()) && super::row_set(self.schema(*set).body()) =>
            {
                let set = self.word(*set)?;
                let args = self.row_key_arguments(set, *member)?;
                let contained = self.call("mech_thin_flow_row_set_contains", &args)?;
                let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, contained, -1);
                self.body.reject(invalid, self.body.failure);
                let result = if op == P::SetNotContains {
                    self.body.b.ins().bxor_imm(contained, 1)
                } else {
                    contained
                };
                self.write(output, &[result])
            }
            (P::SetSize, [input], &U64) if set_buffer(self.schema(*input).body()) => {
                let length = if let Some((_, length)) = self.pair_indices.view(*input) {
                    self.body.b.use_var(length)
                } else {
                    let handle = self.word(*input)?;
                    self.buffer_length(*input, handle)?
                };
                self.write(output, &[length])
            }
            (P::TextByteLength, [input], &U64) => {
                let length = self.get(*input)[2];
                self.write(output, &[length])
            }
            (P::SequenceLength, [input], &U64) => {
                let length = if let Some(count) = self.cached_line_count(*input) {
                    count
                } else if self.lengths[input.get() as usize] {
                    self.word(*input)?
                } else if let Some((_, length)) = self.collection_word_views.read(output)
                    && self.first_elements[input.get() as usize].is_none()
                    && !self.private_rows.has_view(*input)
                    && self.invariant_word_views.view(*input).is_none()
                    && self.stable_word_views[input.get() as usize].is_none()
                {
                    self.body.b.use_var(length)
                } else if flat_buffer(self.schema(*input).body()) {
                    let handle = self.word(*input)?;
                    self.buffer_length(*input, handle)?
                } else if super::matrix::is_text_vector(self.schema(*input).body())
                    || self.schema(*input).body() == &S::String
                {
                    let length = if self.word_views.view(*input).is_some() {
                        let words = self.text_operand(*input);
                        self.call("mech_thin_text_row_count", &words)?
                    } else if super::matrix::is_text_vector(self.schema(*input).body()) {
                        let lanes = self.get(*input);
                        self.call("mech_thin_flow_line_count", &lanes)?
                    } else {
                        self.grapheme_length(*input)?
                    };
                    let bad = self.body.b.ins().icmp_imm(IntCC::Equal, length, -1);
                    self.body.reject(bad, self.body.failure);
                    length
                } else {
                    return Err(unsupported());
                };
                self.write(output, &[length])
            }
            (P::MatrixHorizontal(_) | P::MatrixVertical(_), cells, result)
                if super::matrix::is_text_vector(result) =>
            {
                self.text_row_concat(cells, output)
            }
            (P::MatrixToMapConversion, [pairs], result)
                if super::maps::coordinate_word_entries(self.schema(*pairs).body(), result) =>
            {
                self.coordinate_word_map_from_entries(*pairs, output)
            }
            (P::MatrixToMapConversion, [pairs], result)
                if let Some(lanes) = super::maps::pair_map_set_lanes(result)
                    && super::maps::pair_set_entries(self.schema(*pairs).body()) == Some(lanes) =>
            {
                let target = self.buffer(output)?;
                let source = self.word(*pairs)?;
                let lanes = self.iconst(lanes);
                let status = self.call("mech_thin_flow_index_pair_set_entries", &[target, source, lanes])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::MatrixToMapConversion, [pairs], result)
                if let Some(payload) = super::maps::entries_payload(
                    self.schema(*pairs).body(), result,
                ) =>
            {
                self.map_from_entries(*pairs, output, payload)
            }
            (P::StringHistogram, [source], result)
                if (super::matrix::is_text_vector(self.schema(*source).body())
                    || self.matrix_histograms[source.get() as usize].is_some())
                    && super::maps::payload(result).is_some() =>
            {
                self.text_histogram(*source, output)
            }
            (P::StringMapKeys, [source], result)
                if lines(result) && super::maps::payload(self.schema(*source).body()).is_some() =>
            {
                self.text_map_keys(*source, output)
            }
            (P::MatrixHorizontal(_) | P::MatrixVertical(_), cells, _)
                if fixed_vector_lanes(self.plan, template, cells).is_some() =>
            {
                if self.singleton_cells[output.get() as usize].is_some() {
                    return Ok(());
                }
                let handle = self.buffer(output)?;
                let pointer = self.body.handle(Helper::DataMut, &[handle])?;
                let width = self.buffer_lanes(output)?;
                let mut offset = 0_i32;
                for &value in cells {
                    let lanes = if matches!(self.schema(value).body(), S::Matrix { .. }) {
                        let source = self.word(value)?;
                        let length = self.body.raw(Helper::Length, &[source])?;
                        let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, width);
                        self.body.reject(wrong, self.body.failure);
                        let source = self.body.handle(Helper::Data, &[source])?;
                        let first = self.iconst(0);
                        self.load_buffer_element(source, first, width)
                    } else {
                        self.get(value)
                    };
                    if lanes.len() != width as usize {
                        return Err(backend("thin fixed vector cell lane count differs"));
                    }
                    for lane in lanes {
                        self.body.b.ins().store(MemFlags::new(), lane, pointer, offset);
                        offset = offset.checked_add(size_of::<u64>() as i32)
                            .ok_or_else(|| backend("thin fixed vector offset overflows"))?;
                    }
                }
                self.write(output, &[handle])
            }
            (P::MatrixHorizontal(_) | P::MatrixVertical(_), blocks, _)
                if word_vector_concat(template) =>
            {
                self.concat_word_blocks(blocks, output)
            }
            (P::CompositePack(_), entries, S::Map { key, value, .. })
                if key.as_ref() == &S::String && value.as_ref() == &U64
                    && super::maps::payload(template.output().body()).is_none() =>
            {
                self.literal_map(entries, output)
            }
            (P::EnumPack, [ordinal, payload], S::Enum { variants, .. }) => {
                let Some(ValueData::Index(ordinal)) = self.constant(*ordinal) else {
                    return Err(unsupported());
                };
                let index = ordinal.checked_sub(1).and_then(|index| usize::try_from(index).ok())
                    .ok_or_else(unsupported)?;
                let field = variants.get(index).and_then(|variant| variant.payload.as_ref())
                    .ok_or_else(unsupported)?;
                shapes::validate_move(self.schema(*payload).body(), field)?;
                let lanes = self.get(*payload);
                if lanes.len() != super::width(field)? {
                    return Err(unsupported());
                }
                let mut words = vec![self.iconst(index as u64)];
                words.extend(lanes);
                let zero = self.iconst(0);
                words.resize(self.lanes[output.get() as usize].variables()?.len(), zero);
                self.write(output, &words)
            }
            (P::CompositePack(_), inputs, S::Table { .. }) => {
                self.pack_table_columns(inputs, output)
            }
            (P::RecordFieldAccess, [table, field], _) if matches!(self.schema(*table).body(), S::Table { .. }) => {
                self.project_table_column(*table, *field, output)
            }
            (P::CompositePack(_), entries, S::Tuple(items)) if entries.len() == items.len() => {
                let mut lanes = Vec::new();
                for (&value, field) in entries.iter().zip(items) {
                    shapes::validate_move(self.schema(value).body(), field)?;
                    lanes.extend(self.get(value));
                }
                self.write(output, &lanes)
            }
            (P::MapNew, [], body) if super::maps::payload(body).is_some() => {
                self.empty_map(output)
            }
            (P::MapInsert, [source, key, value], body)
                if let Some(payload) = super::maps::payload(body) =>
            {
                shapes::validate_move(self.schema(*source).body(), body)?;
                self.insert_map(*source, *key, *value, output, payload)
            }
            (P::MapReplace, [source, value, key], body) if super::maps::coordinate_word_map(body) => {
                self.replace_coordinate_word(*source, *key, *value, output)
            }
            (P::MapContainsKey, [map, key], S::Bool)
                if super::maps::coordinate_word_map(self.schema(*map).body()) =>
            {
                self.observe_coordinate_word(*map, *key, output, true)
            }
            (P::MapKeyAccess, [map, key], &U64) if super::maps::coordinate_word_map(self.schema(*map).body()) => {
                self.observe_coordinate_word(*map, *key, output, false)
            }
            (P::MapReplace, [source, set, key], body)
                if let Some(lanes) = super::maps::pair_map_set_lanes(body) =>
            {
                let source = self.word(*source)?;
                let target = if self.private_maps.updates(output) {
                    source
                } else {
                    self.buffer(output)?
                };
                let mut args = vec![target, source];
                args.extend(self.get(*key));
                args.extend([self.word(*set)?, self.iconst(lanes)]);
                let status = self.call("mech_thin_flow_replace_pair_set", &args)?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::MapContainsKey, [source, key], S::Bool)
                if super::maps::pair_map_set_lanes(self.schema(*source).body()).is_some() =>
            {
                let mut args = vec![self.word(*source)?];
                args.extend(self.get(*key));
                let found = self.call("mech_thin_flow_pair_set_has_key", &args)?;
                let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, found, -1);
                self.body.reject(invalid, self.body.failure);
                self.write(output, &[found])
            }
            (P::MapKeyAccess, [source, key], value)
                if let Some(_) = super::maps::pair_map_set_lanes(self.schema(*source).body())
                    && set_buffer(value) =>
            {
                let target = self.buffer(output)?;
                let mut args = vec![target, self.word(*source)?];
                args.extend(self.get(*key));
                let status = self.call("mech_thin_flow_read_pair_set", &args)?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::MapContainsKey, [source, key], S::Bool)
                if super::maps::payload(self.schema(*source).body()).is_some() =>
            {
                self.contains_map_key(*source, *key, output)
            }
            (P::MapKeyAccess, [source, key], _)
                if let Some(payload) = super::maps::payload(self.schema(*source).body()) =>
            {
                self.read_map(*source, *key, output, payload)
            }
            (P::MapKeyAccess, [source, key], &U64) if self.schema(*key).body() == &S::String => {
                self.map_key(*source, *key, output)
            }
            (P::MatrixScalarAccess, [row, index], S::String)
                if super::matrix::is_text_vector(self.schema(*row).body()) =>
            {
                if self.asserted_row_access(*row, output)?
                    || self.cached_line(*row, *index, output)?
                    || self.cached_line_word(*row, *index, output)?
                    || self.cached_word(*row, *index, output)?
                {
                    return Ok(());
                }
                let mut lanes = self.get(*row);
                lanes.push(self.string_position(*index)?);
                let helper = if let Some(view) = self.word_views.view(*row) {
                    lanes.push(self.iconst(view.separator));
                    "mech_thin_flow_word_at"
                } else {
                    "mech_thin_flow_line_at"
                };
                lanes.push(self.scratch);
                let status = self.call(helper, &lanes)?;
                self.check_status(status);
                let selected = [0, 8, 16].map(|offset| {
                    self.body.b.ins().load(types::I64, MemFlags::new(), self.scratch, offset)
                });
                self.write(output, &selected)
            }
            (P::MatrixIndexedReplace, [row, value, index], _) if private_rows::is_replace(template) => {
                self.replace_word(*row, *index, *value, output)
            }
            (P::MatrixScalarAccess, [row, index], element)
                if aggregate_buffer(self.schema(*row).body())
                    || (*element == U128 && wide::is_word_row(self.schema(*row).body(), element)) =>
            {
                let handle = self.word(*row)?;
                let length = self.buffer_length(*row, handle)?;
                // positional_index checks this exact buffer extent. No call
                // between the check and the load can change the row.
                let position = self.positional_index(*index, length)?;
                let pointer = if let Some((data, _)) = self.invariant_word_views.view(*row)
                    .or(self.stable_word_views[row.get() as usize])
                {
                    self.body.b.use_var(data)
                } else {
                    self.body.handle(Helper::Data, &[handle])?
                };
                let lanes = self.load_buffer_element(pointer, position, self.buffer_lanes(*row)?);
                self.write(output, &lanes)
            }
            (P::SequenceValueSortIndices, [row, direction], result)
                if words(result)
                    && matches!(result, S::Matrix { element, .. } if element.as_ref() == &S::Index)
                    && words(self.schema(*row).body())
                    && matches!(self.schema(*row).body(), S::Matrix { element, .. } if element.as_ref() == &U64) =>
            {
                let handle = self.word(*row)?;
                let output_handle = self.buffer(output)?;
                let Some(ValueData::Enum(direction_value)) = self.constant(*direction) else {
                    return Err(unsupported());
                };
                let S::Enum { variants, .. } = self.schema(*direction).body() else {
                    return Err(unsupported());
                };
                let direction = match variants
                    .get(direction_value.ordinal() as usize)
                    .map(|variant| variant.name.as_str())
                {
                    Some("asc") => self.iconst(0),
                    Some("desc") => self.iconst(1),
                    _ => return Err(unsupported()),
                };
                let status =
                    self.call("mech_thin_flow_sort", &[output_handle, handle, direction])?;
                self.check_status(status);
                self.write(output, &[output_handle])
            }
            (P::MatrixRangeAccess, [row, index], result)
                if super::matrix::is_text_vector(result)
                    && super::matrix::is_text_vector(self.schema(*row).body())
                    && matches!(self.schema(*index).body(), S::Matrix { element, .. }
                        if element.as_ref() == &S::Index || element.as_ref() == &U64) =>
            {
                self.gather_text_row(*row, *index, output)
            }
            (P::MatrixRangeAccess | P::MatrixColumns, [row, index], result)
                if words(result)
                    && (words(self.schema(*row).body())
                        || wide::is_flat_word_matrix(self.schema(*row).body(), &U64))
                    && matches!(self.schema(*index).body(), S::Matrix { element, .. }
                        if element.as_ref() == &S::Index || element.as_ref() == &U64) =>
            {
                let handle = self.word(*row)?;
                let indices = self.word(*index)?;
                let output_handle = self.buffer(output)?;
                let status =
                    self.call("mech_thin_flow_gather", &[output_handle, handle, indices])?;
                self.check_status(status);
                self.write(output, &[output_handle])
            }
            (operation, bounds, _) if materializes_word_range(template) => {
                let target = self.buffer(output)?;
                let (first, step, last) = match bounds {
                    [first, last] => (self.word(*first)?, self.iconst(1), self.word(*last)?),
                    [first, step, last] => (self.word(*first)?, self.word(*step)?, self.word(*last)?),
                    _ => return Err(unsupported()),
                };
                let inclusive = self.iconst(u64::from(matches!(
                    operation,
                    P::RangeInclusive | P::RangeIncrementInclusive
                )));
                let status = self.call(
                    "mech_thin_flow_range",
                    &[target, first, step, last, inclusive],
                )?;
                self.check_status(status);
                if let S::Matrix { dimensions, .. } = template.output().body()
                    && let [_, DimensionExpr::Constant(expected)] = dimensions.as_ref()
                {
                    let count = self.body.raw(Helper::Length, &[target])?;
                    let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, count, *expected as i64);
                    self.body.reject(wrong, self.body.failure);
                }
                self.write(output, &[target])
            }
            (P::MatrixToSetConversion, [source], body)
                if pair_set(body)
                    && aggregate_buffer(self.schema(*source).body())
                    && matches!(self.schema(*source).body(), S::Matrix { element, .. }
                        if super::maps::pair_key(element)) =>
            {
                // A pair occupies two consecutive words. Sort whole records in
                // the destination so the input retains its order and duplicates.
                let expected = super::word_set_cardinality(template.output())?;
                let source = self.word(*source)?;
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_copy_words", &[target, source])?;
                self.check_status(status);
                self.deduplicate_set(output, target)?;
                if let Some(count) = expected {
                    let words = count.checked_mul(2)
                        .ok_or_else(|| backend("thin pair set extent overflows"))?;
                    let length = self.body.raw(Helper::Length, &[target])?;
                    let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, words as i64);
                    self.body.reject(wrong, self.body.failure);
                }
                self.write(output, &[target])
            }
            (P::MatrixToSetConversion, [source], body)
                if word_set(body) && wide::is_flat_word_matrix(self.schema(*source).body(), &U64) =>
            {
                let count = super::word_set_cardinality(template.output())?;
                let source = self.word(*source)?;
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_unique_words", &[target, source])?;
                self.check_status(status);
                if let Some(count) = count {
                    let length = self.body.raw(Helper::Length, &[target])?;
                    let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, count as i64);
                    self.body.reject(wrong, self.body.failure);
                }
                self.write(output, &[target])
            }
            (P::SetUnion, [_, _], _) if self.pair_text.union_source(output).is_some() => {
                let source = self.pair_text.union_source(output).expect("proved thin input label union");
                self.copy(source, output)
            }
            (P::SetUnion, [_, _], _) if self.pair_indices.union_at(output).is_some() => {
                let query = self.pair_indices.union_at(output).expect("proved thin pair union");
                self.query_pair_index(query, output)?;
                if self.pair_indices.view(output).is_none() {
                    let handle = self.buffer(output)?;
                    self.write(output, &[handle])?;
                }
                Ok(())
            }
            (P::SetUnion, [_, _], _) if self.seen_sets.union(output).is_some() => {
                let membership = self.seen_sets.union(output).expect("proved thin membership update");
                self.copy(membership, output)
            }
            (P::SetDifference, [input, _], _) if self.seen_sets.difference(output).is_some() => {
                let edit = self.seen_sets.difference(output).expect("proved thin membership difference");
                let target = self.buffer(output)?;
                if edit.producer.is_none() {
                    let source = self.word(*input)?;
                    let length = self.body.raw(Helper::Length, &[source])?;
                    let pointer = self.body.handle(Helper::Data, &[source])?;
                    let zero = self.iconst(0);
                    let status = self.body.raw(Helper::Truncate, &[target, zero])?;
                    self.check_status(status);
                    let membership = self.word(edit.membership)?;
                    let status = self.call("mech_thin_flow_push_unseen", &[target, membership, pointer, length])?;
                    self.check_status(status);
                }
                self.write(output, &[target])
            }
            (P::SetExtentConversion, [source], _) => self.copy(*source, output),
            (P::SetPack(_), elements, body) if set_buffer(body) => {
                let target = self.buffer(output)?;
                let zero = self.iconst(0);
                let status = self.body.raw(Helper::Truncate, &[target, zero])?;
                self.check_status(status);
                let pair = pair_set(body);
                let row = super::row_set(body);
                for &element in elements {
                    let lanes = self.get(element);
                    let status = if row {
                        let args = self.row_key_arguments(target, element)?;
                        self.call("mech_thin_flow_push_row_key", &args)?
                    } else if pair {
                        if lanes.len() != 2 {
                            return Err(unsupported());
                        }
                        self.body.b.ins().store(MemFlags::new(), lanes[0], self.scratch, 0);
                        self.body.b.ins().store(MemFlags::new(), lanes[1], self.scratch, 8);
                        let count = self.iconst(2);
                        self.call("mech_thin_flow_push_lanes", &[target, self.scratch, count])?
                    } else {
                        let word = self.word(element)?;
                        self.call("mech_thin_flow_push", &[target, word])?
                    };
                    self.check_status(status);
                }
                if elements.len() > 1 {
                    self.deduplicate_set(output, target)?;
                }
                if let Some(expected) = super::word_set_cardinality(template.output())? {
                    let length = self.buffer_length(output, target)?;
                    let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, expected as i64);
                    self.body.reject(wrong, self.body.failure);
                }
                self.write(output, &[target])
            }
            (P::SetSubset, [left, right], S::Bool)
                if word_set(self.schema(*left).body()) && word_set(self.schema(*right).body()) =>
            {
                let left = self.word(*left)?;
                let result = if self.constant(*right).is_some_and(|data| {
                    matches!(data, ValueData::Set(set) if set.elements().is_empty())
                }) {
                    let count = self.body.raw(Helper::Length, &[left])?;
                    let empty = self.body.b.ins().icmp_imm(IntCC::Equal, count, 0);
                    self.body.b.ins().uextend(types::I64, empty)
                } else {
                    let right = self.word(*right)?;
                    let subset = self.call("mech_thin_flow_word_subset", &[left, right])?;
                    let invalid = self.body.b.ins().icmp_imm(IntCC::UnsignedGreaterThan, subset, 1);
                    self.body.reject(invalid, self.body.failure);
                    subset
                };
                self.write(output, &[result])
            }
            (P::SetSubset, [left, right], S::Bool)
                if super::row_set(self.schema(*left).body()) && super::row_set(self.schema(*right).body()) =>
            {
                let left = self.word(*left)?;
                let right = self.word(*right)?;
                let subset = self.call("mech_thin_flow_row_set_subset", &[left, right])?;
                let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, subset, -1);
                self.body.reject(invalid, self.body.failure);
                self.write(output, &[subset])
            }
            (P::SetIntersection, [left, right], body)
                if word_set(body)
                    && word_set(self.schema(*left).body())
                    && word_set(self.schema(*right).body()) =>
            {
                let left = self.word(*left)?;
                let right = self.word(*right)?;
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_intersect_words", &[target, left, right])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::SetUnion, [_, _], _) if self.tagged_set_unions[output.get() as usize].is_some() => {
                let join = self.tagged_set_unions[output.get() as usize].expect("proved tagged set union");
                let target = self.buffer(output)?;
                let prior = self.word(join.prior)?;
                let keys = self.word(join.keys)?;
                let tag = self.word(join.tag)?;
                let tag_first = self.iconst(u64::from(join.tag_first));
                let status = self.call("mech_thin_flow_merge_tagged_pairs", &[target, prior, keys, tag, tag_first])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::SetUnion, [left, right], _)
                if open_union_with_empty(self.plan, output, *right) =>
            {
                // An open result can share the original buffer and its live
                // cardinality when the other operand contributes nothing.
                self.copy(*left, output)
            }
            (op @ (P::SetUnion | P::SetDifference | P::SetIntersection), [left, right], body)
                if super::row_set(body)
                    && super::row_set(self.schema(*left).body())
                    && super::row_set(self.schema(*right).body()) =>
            {
                let left = self.word(*left)?;
                let right = self.word(*right)?;
                let target = self.buffer(output)?;
                let operation = self.iconst(match op {
                    P::SetUnion => 1,
                    P::SetIntersection => 2,
                    _ => 0,
                });
                let status = self.call("mech_thin_flow_merge_row_sets", &[target, left, right, operation])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (op @ (P::SetUnion | P::SetDifference), [left, right], body)
                if pair_set(body)
                    && pair_set(self.schema(*left).body())
                    && pair_set(self.schema(*right).body()) =>
            {
                let left = self.word(*left)?;
                let right = self.word(*right)?;
                let target = self.buffer(output)?;
                let union = self.iconst(u64::from(op == P::SetUnion));
                let status = self.call("mech_thin_flow_merge_pair_sets", &[target, left, right, union])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (op @ (P::SetUnion | P::SetDifference), [left, right], body)
                if word_set(body)
                    && word_set(self.schema(*left).body())
                    && word_set(self.schema(*right).body()) =>
            {
                let left = self.word(*left)?;
                let right = self.word(*right)?;
                let target = self.buffer(output)?;
                let union = self.iconst(u64::from(op == P::SetUnion));
                let status = self.call("mech_thin_flow_merge_sets", &[target, left, right, union])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::MatrixConversion, [source], result)
                if shapes::open_words(result)
                    && crate::native_artifact::program::opens_row(
                        template,
                        self.schema(*source),
                        self.schema(output),
                    ) =>
            {
                self.copy(*source, output)
            }
            (P::MatrixConversion, [source], _)
                if wide::is_widening_conversion(template) =>
            {
                let source = self.word(*source)?;
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_widen_u64", &[target, source])?;
                self.check_status(status);
                self.write(output, &[target])
            }
            (P::Sum, [row], &U128)
                if wide::is_flat_word_matrix(self.schema(*row).body(), &U128) =>
            {
                let result = self.sum_wide(*row)?;
                self.write(output, &result)
            }
            (P::ScalarTextConversion, [wide], S::String)
                if root && self.schema(*wide).body() == &U128 =>
            {
                let words = self.get(*wide);
                let owner = self.call("mech_thin_flow_text_u128", &words)?;
                let missing = self.body.b.ins().icmp_imm(IntCC::Equal, owner, 0);
                self.body.reject(missing, self.body.failure);
                self.body.value_slots += 1;
                let text = self.full_text(owner)?;
                self.write(output, &text)
            }
            (P::Sum, [row], kind @ (&U64 | &I64))
                if wide::is_flat_word_matrix(self.schema(*row).body(), kind) =>
            {
                let accumulated = if let Some(overflow) = self.sum_overflow[row.get() as usize] {
                    let bad = self.body.b.use_var(overflow);
                    self.body.reject(bad, self.body.overflow);
                    self.word(*row)?
                } else {
                    self.sum_words(*row, kind == &I64)?
                };
                self.write(output, &[accumulated])
            }
            (P::ScalarTextConversion, [word], S::String)
                if self.schema(*word).body() == &S::FloatingPoint(mech_core::FloatWidth::W64) =>
            {
                let value = self.word(*word)?;
                self.transform_text("mech_thin_flow_format_f64", &[value], output)
            }
            (P::ScalarTextConversion, [word], S::String) if self.schema(*word).body() == &S::Bool => {
                // The selected literal lives in the object and outlives every iteration.
                let value = self.word(*word)?;
                let yes = self.body.b.ins().icmp_imm(IntCC::NotEqual, value, 0);
                let base = self.body.static_data(b"falsetrue".to_vec(), 1)?;
                let truth = self.body.b.ins().iadd_imm(base, 5);
                let data = self.body.b.ins().select(yes, truth, base);
                let four = self.iconst(4);
                let five = self.iconst(5);
                let size = self.body.b.ins().select(yes, four, five);
                let owner = self.iconst(u64::MAX);
                self.write(output, &[owner, data, size])
            }
            (P::ScalarTextConversion, [word], S::String) if self.schema(*word).body() == &I64 => {
                if self.decimal_effect_words[output.get() as usize].is_some() {
                    return Ok(());
                }
                let value = self.word(*word)?;
                self.transform_text("mech_thin_flow_format_i64", &[value], output)
            }
            (P::ScalarTextConversion, [word], S::String) if self.schema(*word).body() == &U64 => {
                if self.decimal_effect_words[output.get() as usize].is_some() {
                    return Ok(());
                }
                let value = self.word(*word)?;
                let owner = if let Some(owner) = self.text_buffers[output.get() as usize] {
                    let status = self.call("mech_thin_flow_format_u64", &[owner, value])?;
                    self.check_status(status);
                    owner
                } else if root {
                    self.body.handle(Helper::Text, &[value])?
                } else {
                    return Err(unsupported());
                };
                let text = self.full_text(owner)?;
                self.write(output, &text)
            }
            _ => Err(unsupported()),
        }
    }

    pub(super) fn transform_text(&mut self, helper: &str, input: &[Value], output: Id) -> Result<()> {
        let owner = self.text_buffers[output.get() as usize]
            .ok_or_else(|| backend("missing private thin text buffer"))?;
        self.transform_text_into(owner, helper, input, output)
    }

    fn transform_text_into(
        &mut self, owner: Value, helper: &str, input: &[Value], output: Id,
    ) -> Result<()> {
        let mut operands = Vec::with_capacity(input.len() + 1);
        operands.push(owner);
        operands.extend_from_slice(input);
        let status = self.call(helper, &operands)?;
        self.check_status(status);
        let text = self.full_text(owner)?;
        self.write(output, &text)
    }

    pub(super) fn constant(&self, id: Id) -> Option<&ValueData> {
        self.plan
            .constants()
            .iter()
            .find(|entry| entry.value() == id)
            .map(|entry| entry.constant().data())
    }

    fn literal_map(&mut self, entries: &[Id], output: Id) -> Result<()> {
        let (pairs, remainder) = entries.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(backend("invalid thin literal map"));
        }
        // One entry per ASCII byte and one for the CRLF grapheme.
        // Presence is independent of every U64 value.
        let mut table = [0_u64; 258];
        for &[key, value] in pairs {
            let (Some(ValueData::String(key)), Some(ValueData::U64(value))) =
                (self.constant(key), self.constant(value))
            else {
                return Err(backend(
                    "thin maps require constant ASCII keys and U64 values",
                ));
            };
            let code = match key.as_bytes() {
                [byte] if byte.is_ascii() => usize::from(*byte),
                b"\r\n" => 128,
                _ => return Err(backend("thin map key is outside the ASCII grapheme table")),
            };
            let offset = code * 2;
            if table[offset] != 0 {
                return Err(backend("duplicate key in thin literal map"));
            }
            table[offset] = 1;
            table[offset + 1] = *value;
        }
        let bytes = table.into_iter().flat_map(u64::to_ne_bytes).collect();
        let pointer = self.body.static_data(bytes, 8)?;
        self.write(output, &[pointer])
    }

    fn map_key(&mut self, source: Id, key: Id, output: Id) -> Result<()> {
        let span = self.get(key);
        let code = self.call("mech_thin_flow_ascii_key", &span)?;
        let unsupported = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThan, code, 128);
        self.body.reject(unsupported, self.body.failure);
        let base = self.word(source)?;
        let offset = self.body.b.ins().ishl_imm(code, 4);
        let address = self.body.b.ins().iadd(base, offset);
        let present = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::new(), address, 0);
        let absent = self.body.b.ins().icmp_imm(IntCC::Equal, present, 0);
        self.body.reject(absent, self.body.failure);
        let value = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::new(), address, 8);
        self.write(output, &[value])
    }

    pub(super) fn matrix_word(&mut self, row: Id, index: Id, output: Id) -> Result<Value> {
        if let Some(first) = self.first_elements[row.get() as usize] {
            let length = self.word(row)?;
            self.positional_index(index, length)?;
            return Ok(self.body.b.use_var(first));
        }
        if let Some((pointer, length)) = self.private_row(row) {
            let position = self.matrix_axis(index, length)?;
            return Ok(self.native_word_at(pointer, position));
        }
        if let Some((pointer, length)) = self.invariant_word_views.view(row)
            .or(self.stable_word_views[row.get() as usize])
        {
            let pointer = self.body.b.use_var(pointer);
            let length = self.body.b.use_var(length);
            if self.ascii_byte_rows[row.get() as usize] {
                let position = if self.constant(index).is_some() {
                    self.positional_index(index, length)?
                } else {
                    self.matrix_axis(index, length)?
                };
                let address = self.body.b.ins().iadd(pointer, position);
                let byte = self.body.b.ins().load(types::I8, MemFlags::new(), address, 0);
                return Ok(self.body.b.ins().uextend(types::I64, byte));
            }
            let position = self.matrix_axis(index, length)?;
            return Ok(self.native_word_at(pointer, position));
        }
        if let Some((pointer, length)) = self.collection_word_views.read(output) {
            let pointer = self.body.b.use_var(pointer);
            let length = self.body.b.use_var(length);
            let position = self.matrix_axis(index, length)?;
            return Ok(self.native_word_at(pointer, position));
        }
        let handle = self.word(row)?;
        let length = self.body.raw(Helper::Length, &[handle])?;
        let index = self.matrix_axis(index, length)?;
        let pointer = self.body.handle(Helper::Data, &[handle])?;
        Ok(self.native_word_at(pointer, index))
    }

    fn replace_word(&mut self, row: Id, index: Id, value: Id, output: Id) -> Result<()> {
        let source = self.word(row)?;
        let value = self.word(value)?;
        let (handle, pointer, position) = if self.private_rows.has_update(row, output) {
            let (pointer, length) = self.private_row(row).expect("proved thin private row");
            (source, pointer, self.positional_index(index, length)?)
        } else {
            let length = self.body.raw(Helper::Length, &[source])?;
            let position = self.positional_index(index, length)?;
            let handle = if self.private_rows.root_update(output) {
                source
            } else {
                let target = self.buffer(output)?;
                let status = self.call("mech_thin_flow_copy_words", &[target, source])?;
                self.check_status(status);
                target
            };
            (handle, self.body.handle(Helper::DataMut, &[handle])?, position)
        };
        let bytes = self.body.b.ins().ishl_imm(position, 3);
        let address = self.body.b.ins().iadd(pointer, bytes);
        self.body.b.ins().store(MemFlags::new(), value, address, 0);
        self.write(output, &[handle])
    }

    fn positional_index(&mut self, index: Id, length: Value) -> Result<Value> {
        let (position, from_end) = if let Some(value) = self.constant(index) {
            let position = mech_core::selector::signed_positional_ordinal(value)
                .map_err(|_| backend("unsupported thin constant ordinal"))?;
            (self.iconst(position.unsigned_abs()), position < 0)
        } else if self.schema(index).body() == &S::Index || self.schema(index).body() == &U64 {
            (self.word(index)?, false)
        } else {
            return Err(backend("unsupported thin dynamic ordinal"));
        };
        let zero_based = self.unsigned_position(position, length);
        Ok(if from_end {
            self.body.b.ins().isub(length, position)
        } else {
            zero_based
        })
    }

    /// A freshly filled vector can donate its allocation at its sole read.
    /// Follow identity copies through a match, requiring a private builder
    /// in this same invocation on *every* arm. Retained aliases, captured
    /// values and loop carriers must keep their original storage.
    pub(super) fn can_take_prefix(&self, prefix: Id, output: Id) -> Option<Vec<u32>> {
        let mut builders = Vec::new();
        let [definition] = self.facts.definition_sites(output.get()).ok()? else { return None };
        let scope = self.plan.value_scopes()[output.get() as usize];
        let Scope::Immutable { .. } = scope else { return None };
        let mut pending = vec![(prefix, definition.site()?)];
        let mut visited = std::collections::BTreeSet::new();
        while let Some((row, reader)) = pending.pop() {
            let i = row.get() as usize;
            if !visited.insert(i) || self.plan.value_scopes()[i] != scope
                || !self.result_buffers[i].is_empty() || self.rotating_buffers[i].is_some()
                || self.facts.read_roles(row).ok()? != [NativeProgramReadRole::Action(reader)]
            {
                return None;
            }
            let mut produced = false;
            for def in self.facts.definition_sites(row.get()).ok()? {
                if def.role() == super::Producer::CollectionBuilder { continue; }
                let site = def.site()?;
                match self.plan.blocks()[site as usize].action() {
                    super::Action::Scalar(super::Scalar::Copy { source, .. }) => pending.push((*source, site)),
                    super::Action::CollectionFinish { collection }
                        if def.role() == super::Producer::MaterializedCollection =>
                    {
                        self.full_row_writes[*collection as usize]?;
                        builders.push(*collection);
                        let handle = self.buffers[i]?;
                        if self.buffers.iter().filter(|&&h| h == Some(handle)).count() != 1 {
                            return None;
                        }
                    }
                    _ => return None,
                }
                produced = true;
            }
            if !produced { return None; }
        }
        Some(builders)
    }

    fn concat_word_blocks(&mut self, blocks: &[Id], output: Id) -> Result<()> {
        let target = self.buffer(output)?;
        if let [row, suffix @ ..] = blocks
            && !suffix.is_empty()
            && matches!(self.schema(*row).body(), S::Matrix { .. })
            && suffix.iter().all(|&id| !matches!(self.schema(id).body(), S::Matrix { .. }))
        {
            let source = self.word(*row)?;
            let mut cells = Vec::new();
            for &cell in suffix {
                cells.extend(self.get(cell));
            }
            if self.bank_append(output, &cells, None)? { return Ok(()); }
            let (data, count) = self.body.array(&cells)?;
            let take = self.iconst(u64::from(self.can_take_prefix(*row, output).is_some()));
            let status = self.call("mech_thin_flow_extend_words", &[target, source, data, count, take])?;
            self.check_status(status);
        } else if blocks.iter().all(|&id| matches!(self.schema(id).body(), S::Matrix { .. })) {
            let handles = blocks.iter().map(|&id| self.word(id)).collect::<Result<Vec<_>>>()?;
            let (handles, count) = self.body.array(&handles)?;
            let status = self.call("mech_thin_flow_concat_words", &[target, handles, count])?;
            self.check_status(status);
        } else {
            // Borrow row storage and put literal or computed cells directly on
            // the stack. Check every source before clearing the destination.
            let mut spans = Vec::with_capacity(blocks.len());
            for &id in blocks {
                spans.push(if matches!(self.schema(id).body(), S::Matrix { .. }) {
                    let source = self.word(id)?;
                    let alias = self.body.b.ins().icmp(IntCC::Equal, source, target);
                    self.body.reject(alias, self.body.failure);
                    let data = self.body.handle(Helper::Data, &[source])?;
                    let count = self.body.raw(Helper::Length, &[source])?;
                    (data, count)
                } else {
                    let cell = self.get(id);
                    self.body.array(&cell)?
                });
            }
            let zero = self.iconst(0);
            let status = self.body.raw(Helper::Truncate, &[target, zero])?;
            self.check_status(status);
            for (data, count) in spans {
                let status = self.call("mech_thin_flow_push_lanes", &[target, data, count])?;
                self.check_status(status);
            }
        }
        self.write(output, &[target])
    }

    fn sum_words(&mut self, row: Id, signed: bool) -> Result<Value> {
        let handle = self.word(row)?;
        let length = self.body.raw(Helper::Length, &[handle])?;
        let pointer = self.body.handle(Helper::Data, &[handle])?;
        let test = self.body.b.create_block();
        let element = self.body.b.create_block();
        let done = self.body.b.create_block();
        let index = self.body.b.append_block_param(test, types::I64);
        let sum = self.body.b.append_block_param(test, types::I64);
        let output = self.body.b.append_block_param(done, types::I64);
        let zero = self.iconst(0);
        self.body.b.ins().jump(test, &[zero.into(), zero.into()]);
        self.body.b.switch_to_block(test);
        let more = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, index, length);
        self.body
            .b
            .ins()
            .brif(more, element, &[], done, &[sum.into()]);
        self.body.b.switch_to_block(element);
        let value = self.native_word_at(pointer, index);
        let (sum, overflow) = if signed {
            self.body.b.ins().sadd_overflow(sum, value)
        } else {
            self.body.b.ins().uadd_overflow(sum, value)
        };
        self.body.reject(overflow, self.body.overflow);
        let next = self.body.b.ins().iadd_imm(index, 1);
        self.body.b.ins().jump(test, &[next.into(), sum.into()]);
        self.body.b.switch_to_block(done);
        Ok(output)
    }
}
