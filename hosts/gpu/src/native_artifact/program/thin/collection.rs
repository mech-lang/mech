//! Select one-generator collections from the validated native plan. The thin
//! entry owns the control flow and the host owns only text and buffer storage.
use super::{
    Arg, Element, Lower, Step, Value,
    collection_reductions::{
        Operation, Region, after, generator, identity_source, string_word_lookup,
    },
    u64_body, vector,
};
use crate::native_artifact::program::thin::{
    JoinedLines, LoopArg, LoopStep, RangeResult, RangeRow, TextSource, WordRange,
};
use mech_core::{SchemaBody, ValueData};
use mech_engine::native_artifact::NativeProgramFacts;
use mech_engine::native_artifact::{
    NativeCollectionLoop, NativeCollectionPrimitive as P, NativeCollectionSource,
    NativeIterationAction as A, NativeIterationTerminator as T, NativeMatchAction as Scalar,
    NativeMatchTerminator as End, NativeMatchValue as V, NativeProgramArtifactPlan as Plan,
    NativeProgramReadRole as Read, NativeScalarKind, NativeScalarOp,
};
use std::collections::BTreeMap;

fn simple_setup(
    plan: &Plan,
    collection: u32,
    iteration: u32,
    generator: &NativeCollectionLoop,
    range_prepare: Option<u32>,
) -> Option<()> {
    if generator.parent().is_some() {
        return None;
    }
    let mut at = plan.collections()[collection as usize].begin();
    let mut prepared = range_prepare.is_none();
    for _ in 0..plan.blocks().len() {
        let T::Scalar(End::Jump(next)) = plan.blocks().get(at as usize)?.terminator() else {
            return None;
        };
        at = next;
        if Some(at) == plan.activation_boundary() {
            return None;
        }
        let block = plan.blocks().get(at as usize)?;
        match block.action() {
            A::Initialize { iteration: owner }
                if *owner == iteration && at == generator.initialize() =>
            {
                return prepared.then_some(());
            }
            A::PrepareU64Range { iteration: owner }
                if !prepared && *owner == iteration && Some(at) == range_prepare =>
            {
                prepared = true;
            }
            A::Scalar(Scalar::None) if block.iteration().is_none() => {}
            _ => return None,
        }
    }
    None
}

pub(super) fn length_consumer(plan: &Plan, producer: V) -> bool {
    let facts = plan.facts();
    let Ok(roles) = facts.read_roles(producer) else {
        return false;
    };
    let [Read::Action(consumer)] = roles else {
        return false;
    };
    matches!(
        plan.blocks()[*consumer as usize].action(),
        A::LibraryCall { template, operands, .. }
            if template.primitive() == P::SequenceLength && operands.as_ref() == [producer]
    )
}

fn first_consumer(plan: &Plan, producer: V) -> bool {
    let facts = plan.facts();
    let Ok([Read::Action(consumer)]) = facts.read_roles(producer) else {
        return false;
    };
    let A::LibraryCall {
        template, operands, ..
    } = plan.blocks()[*consumer as usize].action()
    else {
        return false;
    };
    let [words, index] = operands.as_ref() else {
        return false;
    };
    template.primitive() == P::MatrixScalarAccess
        && template.output().body() == &u64_body()
        && *words == producer
        && plan.constants().iter().any(|constant| {
            constant.value() == *index
                && mech_core::canonical_positional_ordinal(constant.constant().data()) == Ok(1)
        })
}

fn map_projection(plan: &Plan, id: u32) -> Option<(u32, V, V)> {
    let (iteration, generator) = generator(plan, id)?;
    simple_setup(plan, id, iteration, generator, None)?;
    let (text, map) = string_word_lookup(plan, id, generator)?;
    Some((iteration, text, map))
}

pub(super) struct AsciiProjection {
    pub(super) source: V,
    pub(super) steps: [Option<u32>; 3],
    joined: JoinedLines,
}

fn library_definition<'a>(
    plan: &'a Plan,
    facts: &NativeProgramFacts<'_>,
    value: V,
) -> Option<(u32, P, &'a [V])> {
    let [definition] = facts.definition_sites(value.get()).ok()? else {
        return None;
    };
    let site = definition.site()?;
    if definition.iteration().is_some() {
        return None;
    }
    let A::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    (*output == value).then_some((site, template.primitive(), operands.as_ref()))
}

fn literal_string<'a>(plan: &'a Plan, facts: &NativeProgramFacts<'_>, value: V) -> Option<&'a str> {
    use mech_engine::native_artifact::NativeProgramProducerRole;
    let [definition] = facts.definition_sites(value.get()).ok()? else {
        return None;
    };
    if definition.role() != NativeProgramProducerRole::Constant {
        return None;
    }
    let constant = plan
        .constants()
        .iter()
        .find(|constant| constant.value() == value)?;
    match constant.constant().data() {
        ValueData::String(text) => Some(text),
        _ => None,
    }
}

/// Joining lines with an empty separator removes every LF and CRLF. On that
/// text, including an ASCII affix without LF, each ASCII byte is a complete
/// grapheme if the whole lookup succeeds. A non-ASCII grapheme cannot match.
/// A private affix can be removed even when other consumers read the join.
/// Keep the original producers for those consumers.
pub(super) fn joined_ascii_projection(
    plan: &Plan,
    facts: &NativeProgramFacts<'_>,
    id: u32,
) -> Option<AsciiProjection> {
    let (iteration, text, map) = map_projection(plan, id)?;
    if facts.read_roles(text).ok()? != [Read::CollectionSource(iteration)] {
        return None;
    }
    let (_, P::CompositePack(width), entries) = library_definition(plan, facts, map)? else {
        return None;
    };
    let (pairs, remainder) = entries.as_chunks::<2>();
    if width != entries.len()
        || !remainder.is_empty()
        || !pairs.iter().all(|[key, _]| {
            literal_string(plan, facts, *key).is_some_and(|s| s.len() == 1 && s.is_ascii())
        })
    {
        return None;
    }

    let (site, operation, operands) = library_definition(plan, facts, text)?;
    let (concat, join, affix, append, private_join) = if operation == P::StringConcat {
        let [left, right] = operands else {
            return None;
        };
        let (joined, literal, append) = match literal_string(plan, facts, *left) {
            Some(prefix) => (*right, prefix, false),
            None => (*left, literal_string(plan, facts, *right)?, true),
        };
        if !literal.is_ascii() || literal.contains('\n') {
            return None;
        }
        (
            Some(site),
            library_definition(plan, facts, joined)?,
            literal,
            append,
            facts.read_roles(joined).ok()? == [Read::Action(site)],
        )
    } else {
        (None, (site, operation, operands), "", false, true)
    };
    let (join, primitive, [input, separator]) = join else {
        return None;
    };
    if !literal_string(plan, facts, *separator)?.is_empty() {
        return None;
    }
    let (lines, source) = match primitive {
        P::TextJoin if facts.read_roles(*input).ok()? == [Read::Action(join)]
            && vector(
                plan.values()[input.get() as usize].definition(),
                &SchemaBody::String,
                None,
                false,
            ) =>
        {
            let (lines, P::TextLines, [source]) = library_definition(plan, facts, *input)? else {
                return None;
            };
            (Some(lines), *source)
        }
        P::TextJoinLines => (None, *input),
        _ => return None,
    };
    Some(AsciiProjection {
        source,
        steps: if private_join { [lines, Some(join), concat] } else { [None, None, concat] },
        joined: JoinedLines {
            affix: affix.into(),
            append,
        },
    })
}

/// A folded projection reads the original source directly. Only the remaining
/// consumers need to accept a view instead of materialized text.
pub(super) fn can_use_joined_view(plan: &Plan, value: V, elided: &[bool]) -> bool {
    plan.facts().read_roles(value).is_ok_and(|uses| {
        uses.iter().all(|role| match *role {
            Read::Action(site) if elided.get(site as usize) == Some(&true) => true,
            Read::Action(site) => matches!(
                plan.blocks()[site as usize].action(),
                A::LibraryCall { template, operands, .. }
                    if matches!(template.primitive(), P::SequenceLength | P::GraphemeSetConversion)
                        && operands.as_ref() == [value]
            ),
            Read::CollectionSource(iteration) => {
                let Some(mech_engine::native_artifact::NativeControlLoop::Collection(g)) =
                    plan.iterations().get(iteration as usize)
                else {
                    return false;
                };
                identity_source(plan, g.collection()) == Some(value)
            }
            _ => false,
        })
    })
}

impl Lower<'_> {
    pub(super) fn adjacent_count(&mut self, region: &Region) -> Option<Value> {
        let Operation::AdjacentWords(comparison) = region.operation else {
            return None;
        };
        let plan = self.plan;
        let collection = &plan.collections()[region.collection as usize];
        if !length_consumer(plan, collection.output()) {
            return None;
        }
        let (_, generator) = generator(plan, region.collection)?;
        let NativeCollectionSource::U64Range(range) = generator.source() else {
            return None;
        };
        let [first, length] = *range.operands();
        if range.template().primitive() != P::RangeInclusive
            || range.before_collection_begin()
            || self.unsigned(&self.get(first).ok()?)? != Arg::Literal(1)
        {
            return None;
        }
        let (_, P::SequenceLength, [source]) = library_definition(plan, &plan.facts(), length)?
        else {
            return None;
        };
        if *source != region.keys {
            return None;
        }
        let Value::Vector(words, Element::U64, _) = self.get(*source).ok()? else {
            return None;
        };
        let length = self.unsigned(&self.get(length).ok()?)?;
        Some(Value::LengthOnly(self.step(Step::AdjacentCount {
            words,
            length,
            comparison,
        })))
    }

    pub(super) fn map_graphemes(
        &mut self,
        id: u32,
        joined: Option<AsciiProjection>,
    ) -> Option<Arg> {
        let (_, input, map) = map_projection(self.plan, id)?;
        let Value::Text(text) = self.get(joined.as_ref().map_or(input, |p| p.source)).ok()? else {
            return None;
        };
        let Value::StringMap(map) = self.get(map).ok()? else {
            return None;
        };
        Some(self.step(Step::MapGraphemes {
            text,
            map,
            joined: joined.map(|p| p.joined),
        }))
    }

    pub(super) fn filter_range(&mut self, id: u32) -> Option<Value> {
        let plan = self.plan;
        let (iteration, generator) = generator(plan, id)?;
        let collection = &plan.collections()[id as usize];
        let NativeCollectionSource::U64Range(range) = generator.source() else {
            return None;
        };
        let inclusive = match range.template().primitive() {
            P::RangeInclusive => true,
            P::RangeExclusive => false,
            _ => return None,
        };
        if range.before_collection_begin()
            || !vector(range.template().output(), &u64_body(), None, false)
        {
            return None;
        }
        simple_setup(plan, id, iteration, generator, Some(range.prepare()))?;
        let [first, last] = *range.operands();
        let first = self.unsigned(&self.get(first).ok()?)?;
        let last = self.unsigned(&self.get(last).ok()?)?;
        let mut locals = BTreeMap::from([(generator.element()?.get(), LoopArg::Ordinal)]);
        let mut rows = Vec::new();
        let mut capture_row = |words| {
            rows.iter()
                .position(|row| row == &words)
                .unwrap_or_else(|| {
                    rows.push(words);
                    rows.len() - 1
                })
        };
        let facts = plan.facts();
        let mut grapheme_selector = None;
        let mut steps = Vec::new();
        let mut at = generator.body();
        for _ in 0..plan.blocks().len() {
            let block = plan.blocks().get(at as usize)?;
            if block.iteration() != Some(iteration) || at == generator.latch() {
                return None;
            }
            let arg = |value: V| self.loop_arg(&locals, value);
            let operation = match block.action() {
                A::CollectionElement { iteration: owner }
                    if *owner == iteration && at == generator.body() =>
                {
                    None
                }
                A::Scalar(Scalar::None) => None,
                A::Scalar(Scalar::Copy { source, output }) => {
                    let value = arg(*source)?;
                    locals.insert(output.get(), value);
                    None
                }
                A::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let (inputs, result) = op.signature();
                    let supported =
                        |kind| matches!(kind, NativeScalarKind::U64 | NativeScalarKind::Bool);
                    if !supported(result) || !inputs.iter().copied().all(supported) {
                        return None;
                    }
                    let operands = operands.iter().copied().map(arg).collect::<Option<_>>()?;
                    Some((*output, LoopStep::Scalar(*op, operands)))
                }
                A::LibraryCall {
                    template,
                    operands,
                    output,
                } if template.primitive() == P::MatrixScalarAccess
                    && template.output().body() == &u64_body() =>
                {
                    let [row, index] = operands.as_ref() else {
                        return None;
                    };
                    if plan.values()[index.get() as usize].scalar_kind()
                        != Some(NativeScalarKind::U64)
                    {
                        return None;
                    }
                    let Value::Vector(words, Element::U64, _) = self.get(*row).ok()? else {
                        return None;
                    };
                    let index = arg(*index)?;
                    let row = capture_row(RangeRow::Words(words));
                    Some((*output, LoopStep::Read { row, index }))
                }
                A::LibraryCall {
                    template,
                    operands,
                    output,
                } if template.primitive() == P::StringScalarAccess
                    && template.output().body() == &SchemaBody::String =>
                {
                    let [text, index] = operands.as_ref() else {
                        return None;
                    };
                    if plan.values()[index.get() as usize].scalar_kind()
                        != Some(NativeScalarKind::U64)
                    {
                        return None;
                    }
                    // The combined read must check the same index on the same path.
                    let [Read::Action(consumer)] = facts.read_roles(*output).ok()? else {
                        return None;
                    };
                    if after(plan, at)? != *consumer
                        || !matches!(plan.blocks()[*consumer as usize].action(),
                            A::LibraryCall { template, operands, .. }
                                if matches!(template.primitive(), P::SetContains | P::SetNotContains)
                                    && operands.first() == Some(output))
                    {
                        return None;
                    }
                    let index = arg(*index)?;
                    let text = self.get(*text).ok()?;
                    grapheme_selector = Some((*output, text, index));
                    None
                }
                A::LibraryCall {
                    template,
                    operands,
                    output,
                } if matches!(template.primitive(), P::SetContains | P::SetNotContains)
                    && template.output().body() == &SchemaBody::Bool =>
                {
                    let [member, set] = operands.as_ref() else {
                        return None;
                    };
                    let negated = template.primitive() == P::SetNotContains;
                    let operation = match self.get(*set).ok()? {
                        Value::Set(words)
                            if plan.values()[member.get() as usize].scalar_kind()
                                == Some(NativeScalarKind::U64) =>
                        {
                            LoopStep::SetContains {
                                row: capture_row(RangeRow::Words(words)),
                                member: arg(*member)?,
                                negated,
                            }
                        }
                        Value::GraphemeSet(text) => {
                            let (selected, probes, index) = grapheme_selector.take()?;
                            if selected != *member {
                                return None;
                            }
                            let row = if let TextSource::JoinedLines(source) = text
                                && let Some(ValueData::String(literal)) = self.constant(&probes)
                                && literal.len() < u64::BITS as usize
                                && literal.is_ascii()
                                && !literal.as_bytes().contains(&b'\r')
                            {
                                RangeRow::JoinedAsciiBits {
                                    source,
                                    probes: literal.as_bytes().to_vec().into_boxed_slice(),
                                    ascii_source: false,
                                }
                            } else {
                                let probes = self.text(&probes)?;
                                RangeRow::GraphemeMembership { text, probes }
                            };
                            let row = capture_row(row);
                            let read = LoopStep::Read { row, index };
                            if negated {
                                let flag = LoopArg::Local(steps.len());
                                steps.push(read);
                                LoopStep::Scalar(NativeScalarOp::BoolNot, vec![flag])
                            } else {
                                read
                            }
                        }
                        _ => return None,
                    };
                    Some((*output, operation))
                }
                A::CollectionPush {
                    collection: owner,
                    value,
                } if *owner == id && at == collection.push() => {
                    let yielded = arg(*value)?;
                    let output = collection.output();
                    let result = if length_consumer(plan, output) {
                        RangeResult::Length
                    } else if first_consumer(plan, output) {
                        RangeResult::First
                    } else {
                        RangeResult::All
                    };
                    let handle = self.step(Step::FilterRange(WordRange {
                        first,
                        last,
                        inclusive,
                        result,
                        rows,
                        steps,
                        yielded,
                    }));
                    return Some(match result {
                        RangeResult::Length => Value::LengthOnly(handle),
                        RangeResult::First => Value::FirstOnly(handle),
                        RangeResult::All => Value::Vector(handle, Element::U64, None),
                    });
                }
                _ => return None,
            };
            if let Some((output, operation)) = operation {
                locals.insert(output.get(), LoopArg::Local(steps.len()));
                steps.push(operation);
            }
            at = match block.terminator() {
                T::Scalar(End::Jump(next)) => next,
                T::Scalar(End::Branch { condition, yes, no })
                    if (yes == generator.latch()) ^ (no == generator.latch()) =>
                {
                    let expected = no == generator.latch();
                    steps.push(LoopStep::Guard {
                        condition: self.loop_arg(&locals, condition)?,
                        expected,
                    });
                    if expected { yes } else { no }
                }
                _ => return None,
            };
        }
        None
    }

    fn loop_arg(&self, locals: &BTreeMap<u32, LoopArg>, value: V) -> Option<LoopArg> {
        if let Some(&local) = locals.get(&value.get()) {
            return Some(local);
        }
        let capture = self.get(value).ok()?;
        let word = self
            .unsigned(&capture)
            .or_else(|| match self.constant(&capture)? {
                ValueData::Bool(flag) => Some(Arg::Literal(u64::from(*flag))),
                _ => None,
            })?;
        Some(LoopArg::Capture(word))
    }
}
