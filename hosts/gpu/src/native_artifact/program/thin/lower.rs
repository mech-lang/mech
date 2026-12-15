//! Select typed operations along the root CFG. A collection may replace a
//! source subgraph only when its complete single-generator/reduction proof holds.
use super::{Arg, Helper as H, Step, TextSource};
use std::collections::BTreeMap;
use std::sync::Arc;

#[path = "collection.rs"]
mod collection;
use crate::native_artifact::program::prepare::collection_reductions::{self, Operation};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use mech_core::{
    CardinalitySpec, DimensionExpr as D, IntegerWidth, ResourceDelivery, ResourceIntent, Schema,
    SchemaBody as S, ValueData,
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as P, NativeCollectionSource, NativeControlLoop,
    NativeIterationAction as A, NativeIterationTerminator as T, NativeMatchAction as Scalar,
    NativeMatchTerminator as End, NativeMatchValue as V, NativeProgramArtifactPlan as Plan,
    NativeRotatedSquareCount, NativeScalarOp as Op, NativeSquareCount,
};
use mech_engine::resident::collection_reductions::{CountKeyKind, unrestricted_row};

type Result<T> = std::result::Result<T, NativeCompileError>;

#[derive(Clone, Copy, PartialEq)]
enum Element {
    U64,
    Index,
    Selector,
}

#[derive(Clone)]
enum Value {
    Constant(usize),
    Scalar(Arg),
    Text(Arg),
    DecimalOutput(Arg),
    Lines(Arg),
    JoinedLines(Arg),
    StringMap(Arc<[(Box<str>, u64)]>),
    Options(Arg),
    Graphemes(TextSource),
    GraphemeSet(TextSource),
    Set(Arg),
    Vector(Arg, Element, Option<u64>),
    LengthOnly(Arg),
    PackedTreeGrid(Arg),
    FirstOnly(Arg),
    Table(Arg, Vec<u64>),
    Key(u64, bool),
    Keys(Vec<(u64, bool)>),
}

struct Lower<'a> {
    plan: &'a Plan,
    values: Vec<Option<Value>>,
    steps: Vec<Step>,
}

fn u64_body() -> S {
    S::UnsignedInteger(IntegerWidth::W64)
}

fn varying(schema: &Schema, extent: &D) -> bool {
    matches!((schema.dimension_parameters(), extent), ([length], D::Parameter(id))
        if id.get() == 0 && length.lower_bound() == &D::Constant(0) && length.upper_bound().is_none())
}

fn vector(schema: &Schema, element: &S, length: Option<u64>, column: bool) -> bool {
    let S::Matrix {
        element: item,
        dimensions,
    } = schema.body()
    else {
        return false;
    };
    if item.as_ref() != element {
        return false;
    }
    let [a, b] = dimensions.as_ref() else {
        return false;
    };
    let (one, extent) = if column { (b, a) } else { (a, b) };
    one == &D::Constant(1)
        && match length {
            Some(n) => extent == &D::Constant(n) && schema.dimension_parameters().is_empty(),
            None => varying(schema, extent),
        }
}

pub(super) fn is_open_u64_row(schema: &Schema) -> bool {
    vector(schema, &u64_body(), None, false)
}

pub(super) fn only_length_is_used(plan: &Plan, output: V) -> bool {
    collection::length_consumer(plan, output)
}

impl Lower<'_> {
    pub(super) fn square_count(&mut self, proof: &NativeSquareCount) -> Option<Value> {
        let Value::Lines(text) = self.get(proof.rows()).ok()? else {
            return None;
        };
        Some(Value::LengthOnly(self.step(Step::SquareCount {
            text,
            needle: proof.needle(),
        })))
    }

    fn get(&self, slot: V) -> Result<Value> {
        self.values
            .get(slot.get() as usize)
            .and_then(Clone::clone)
            .ok_or_else(|| {
                backend(format!(
                    "thin source value {} has no supported definition",
                    slot.get()
                ))
            })
    }
    fn set(&mut self, v: V, value: Value) {
        self.values[v.get() as usize] = Some(value);
    }
    fn step(&mut self, step: Step) -> Arg {
        let index = self.steps.len();
        self.steps.push(step);
        Arg::Register(index)
    }
    fn call(&mut self, helper: H, args: &[Arg]) -> Arg {
        self.step(Step::Call(helper, args.to_vec()))
    }
    fn constant(&self, value: &Value) -> Option<&ValueData> {
        let Value::Constant(n) = value else {
            return None;
        };
        Some(self.plan.constants()[*n].constant().data())
    }
    fn unsigned(&self, value: &Value) -> Option<Arg> {
        if let Value::Scalar(a) = value {
            return Some(*a);
        }
        match self.constant(value)? {
            ValueData::U64(n) => Some(Arg::Literal(*n)),
            _ => None,
        }
    }
    fn text(&mut self, value: &Value) -> Option<Arg> {
        match value {
            Value::Text(text) => Some(*text),
            _ => {
                let ValueData::String(text) = self.constant(value)? else {
                    return None;
                };
                Some(self.step(Step::LiteralText(text.clone())))
            }
        }
    }
    fn ordinal(&self, value: &Value) -> Option<u64> {
        mech_core::canonical_positional_ordinal(self.constant(value)?).ok()
    }
    fn signed_position(&mut self, value: &Value) -> Result<Arg> {
        if let Some(constant) = self.constant(value) {
            // Zero is never a valid ordinal or increment. Let the executing
            // selector reject an ill-formed constant at its ordinary call site.
            let signed = mech_core::selector::signed_positional_ordinal(constant).unwrap_or(0);
            return Ok(Arg::Literal(signed as u64));
        }
        let position = self
            .unsigned(value)
            .ok_or_else(|| backend("unsupported thin positional value"))?;
        Ok(self.step(Step::UnsignedPosition(position)))
    }
    fn range_endpoint(&self, value: &Value) -> Option<u64> {
        let n = self.ordinal(value)?;
        match self.constant(value)? {
            ValueData::F64(bits) if bits.to_f64() == n as f64 => Some(n),
            ValueData::U64(_) => Some(n),
            _ => None,
        }
    }
    fn library(&mut self, op: P, operands: &[V], output: V, elided: &[bool]) -> Result<Value> {
        let args = operands
            .iter()
            .map(|&v| self.get(v))
            .collect::<Result<Vec<_>>>()?;
        let schema = self.plan.values()[output.get() as usize].definition();
        let unsupported = || {
            backend(format!(
                "unsupported thin operation {op:?} returning {:?}",
                schema.body()
            ))
        };
        let v = match (op, args.as_slice(), schema.body()) {
            (P::TextLines, [Value::Text(s)], _) if vector(schema, &S::String, None, false) => {
                Value::Lines(*s)
            }
            (P::TextJoin | P::TextJoinLines, [source, separator], S::String) => {
                let source = match (op, source) {
                    (P::TextJoin, Value::Lines(text)) => *text,
                    (P::TextJoinLines, source) => self.text(source).ok_or_else(unsupported)?,
                    _ => return Err(unsupported()),
                };
                if matches!(self.constant(separator), Some(ValueData::String(s)) if s.is_empty())
                    && collection::can_use_joined_view(self.plan, output, elided)
                {
                    Value::JoinedLines(source)
                } else {
                    let separator = self.text(separator).ok_or_else(unsupported)?;
                    Value::Text(self.call(H::JoinText, &[source, separator]))
                }
            }
            (P::StringConcat, [left, right], S::String) => {
                let left = self.text(left).ok_or_else(unsupported)?;
                let right = self.text(right).ok_or_else(unsupported)?;
                Value::Text(self.call(H::ConcatText, &[left, right]))
            }
            (
                P::CompositePack(width),
                entries,
                S::Map {
                    key,
                    value,
                    cardinality: CardinalitySpec::Exact(D::Constant(count)),
                },
            ) if key.as_ref() == &S::String
                && value.as_ref() == &u64_body()
                && schema.dimension_parameters().is_empty()
                && width == entries.len()
                && width % 2 == 0
                && (width / 2) as u64 == *count =>
            {
                let mut map = Vec::with_capacity(width / 2);
                for entry in entries.chunks_exact(2) {
                    let [key, value] = entry else {
                        unreachable!("map pairs have exactly two operands");
                    };
                    let (Some(ValueData::String(key)), Some(ValueData::U64(value))) =
                        (self.constant(key), self.constant(value))
                    else {
                        return Err(unsupported());
                    };
                    map.push((key.clone(), *value));
                }
                map.sort_unstable_by(|left, right| left.0.cmp(&right.0));
                if map.windows(2).any(|pair| pair[0].0 == pair[1].0) {
                    return Err(backend("duplicate key in thin literal map"));
                }
                Value::StringMap(map.into())
            }
            (P::OptionalU64Conversion, [Value::Lines(lines)], _)
                if vector(schema, &S::Option(Box::new(u64_body())), None, false) =>
            {
                Value::Options(*lines)
            }
            (
                P::MatrixToSetConversion,
                [Value::Vector(seq, Element::U64, _)],
                S::Set {
                    element,
                    cardinality: CardinalitySpec::Exact(n),
                },
            ) if element.as_ref() == &u64_body() && varying(schema, n) => {
                Value::Set(self.call(H::Unique, &[*seq]))
            }
            (
                P::MatrixToSetConversion,
                [Value::Graphemes(text)],
                S::Set {
                    element,
                    cardinality: CardinalitySpec::Exact(n),
                },
            ) if element.as_ref() == &S::String && varying(schema, n) => Value::GraphemeSet(*text),
            (
                primitive @ (P::GraphemeSetConversion | P::JoinedGraphemeSetConversion),
                [input],
                S::Set {
                    element,
                    cardinality: CardinalitySpec::Exact(n),
                },
            ) if element.as_ref() == &S::String && varying(schema, n) => {
                let text = match (primitive, input) {
                    (_, Value::JoinedLines(lines)) => TextSource::JoinedLines(*lines),
                    (P::JoinedGraphemeSetConversion, input) => {
                        TextSource::JoinedLines(self.text(input).ok_or_else(unsupported)?)
                    }
                    (_, input) => TextSource::Text(self.text(input).ok_or_else(unsupported)?),
                };
                Value::GraphemeSet(text)
            }
            (P::CompositePack(2), [id, direction], S::Tuple(_)) => {
                let (Some(ValueData::Id(field)), Some(ValueData::Enum(dir))) =
                    (self.constant(id), self.constant(direction))
                else {
                    return Err(unsupported());
                };
                if dir.payload().is_some() || dir.ordinal() > 1 {
                    return Err(unsupported());
                }
                Value::Key(*field, dir.ordinal() == 1)
            }
            (P::MatrixHorizontal(width), items, S::Matrix { element, .. })
                if width == items.len()
                    && vector(schema, element, Some(width as u64), false)
                    && collection::length_consumer(self.plan, output)
                    && operands.iter().all(|operand| {
                        let entry = self.plan.values()[operand.get() as usize].definition();
                        entry.body() == element.as_ref() && entry.dimension_parameters().is_empty()
                    }) =>
            {
                Value::LengthOnly(Arg::Literal(width as u64))
            }
            (P::MatrixHorizontal(_), items, S::Matrix { element, .. })
                if vector(schema, element, Some(items.len() as u64), false) =>
            {
                Value::Keys(
                    items
                        .iter()
                        .map(|v| match v {
                            Value::Key(k, d) => Ok((*k, *d)),
                            _ => Err(unsupported()),
                        })
                        .collect::<Result<_>>()?,
                )
            }
            (P::JoinedLength, [value], body)
                if *body == u64_body() && schema.dimension_parameters().is_empty() =>
            {
                let source = self.text(value).ok_or_else(unsupported)?;
                Value::Scalar(self.call(H::JoinedTextLength, &[source]))
            }
            (P::JoinedFirstPosition, [source, order], body)
                if *body == u64_body() && schema.dimension_parameters().is_empty() =>
            {
                let Some(ValueData::String(order)) = self.constant(order) else {
                    return Err(unsupported());
                };
                let probes = mech_engine::intrinsics::text_graphemes::joined_position_probes(order)
                    .ok_or_else(unsupported)?.into();
                let text = self.text(source).ok_or_else(unsupported)?;
                Value::Scalar(self.step(Step::JoinedFirstPosition { text, probes }))
            }
            (P::SequenceLength, [value], body)
                if *body == u64_body() && schema.dimension_parameters().is_empty() =>
            {
                let length = if let Some(ValueData::Matrix(matrix)) = self.constant(value) {
                    Arg::Literal(matrix.elements().len() as u64)
                } else if let Some(ValueData::String(text)) = self.constant(value)
                    && text.is_ascii()
                {
                    let pairs = text
                        .as_bytes()
                        .windows(2)
                        .filter(|pair| *pair == b"\r\n")
                        .count();
                    Arg::Literal((text.len() - pairs) as u64)
                } else {
                    match value {
                        Value::LengthOnly(length) => *length,
                        Value::Vector(words, _, _) => self.call(H::Length, &[*words]),
                        Value::Lines(lines) | Value::Options(lines) => {
                            self.call(H::LineLength, &[*lines])
                        }
                        Value::JoinedLines(lines) => self.call(H::JoinedTextLength, &[*lines]),
                        _ => {
                            let text = self.text(value).ok_or_else(unsupported)?;
                            self.call(H::TextLength, &[text])
                        }
                    }
                };
                Value::Scalar(length)
            }
            (
                op @ (P::SelectorRangeInclusive
                | P::SelectorRangeExclusive
                | P::SelectorRangeIncrementInclusive
                | P::SelectorRangeIncrementExclusive),
                [Value::Vector(words, _, known), axis, bounds @ ..],
                S::Matrix { dimensions, .. },
            ) => {
                let Some(ValueData::U64(axis @ 0..=2)) = self.constant(axis) else {
                    return Err(unsupported());
                };
                let S::Matrix {
                    dimensions: base, ..
                } = self.plan.values()[operands[0].get() as usize]
                    .definition()
                    .body()
                else {
                    return Err(unsupported());
                };
                let upper = match *axis {
                    0 => *known,
                    // Every admitted base is a row or column vector. Its only
                    // dynamic axis therefore has the same extent as its buffer.
                    n => match base[(n - 1) as usize] {
                        D::Constant(n) => Some(n),
                        _ => None,
                    },
                }
                .map(Arg::Literal)
                .unwrap_or_else(|| self.call(H::Length, &[*words]));
                let (first, step, last) = match bounds {
                    [first, last] => (first, None, last),
                    [first, step, last] => (first, Some(step), last),
                    _ => return Err(unsupported()),
                };
                // The ordinary all-positive range generates numbers before
                // converting them to positions. Use the normalized integer ABI
                // only when a known relative endpoint proves that route applies.
                let relative = [first, last].into_iter().any(|value| {
                    self.constant(value).is_some_and(|c| {
                        mech_core::selector::signed_positional_ordinal(c).is_ok_and(|n| n < 0)
                    })
                });
                if !relative {
                    return Err(unsupported());
                }
                let inclusive = matches!(
                    op,
                    P::SelectorRangeInclusive | P::SelectorRangeIncrementInclusive
                );
                let flags = u64::from(inclusive) + 2 * u64::from(step.is_some());
                let length = match dimensions.get(1) {
                    Some(D::Constant(n)) => Some(*n),
                    _ => None,
                };
                if !vector(schema, &u64_body(), length, false) {
                    return Err(unsupported());
                }
                let first = self.signed_position(first)?;
                let step = step
                    .map(|s| self.signed_position(s))
                    .transpose()?
                    .unwrap_or(Arg::Literal(0));
                let last = self.signed_position(last)?;
                let out = self.step(Step::SelectorRange {
                    args: [upper, first, step, last, Arg::Literal(flags)],
                    length,
                });
                Value::Vector(out, Element::U64, length)
            }
            (P::RangeInclusive, [lo, hi], _) if vector(schema, &u64_body(), None, false) => {
                let first = self.unsigned(lo).ok_or_else(unsupported)?;
                let last = self.unsigned(hi).ok_or_else(unsupported)?;
                Value::Vector(
                    self.step(Step::U64Range(first, last)),
                    Element::Selector,
                    None,
                )
            }
            (P::RangeInclusive, [lo, hi], S::Matrix { element, .. }) => {
                let first = self.range_endpoint(lo).ok_or_else(unsupported)?;
                let last = self.range_endpoint(hi).ok_or_else(unsupported)?;
                let size = last
                    .checked_sub(first)
                    .and_then(|n| n.checked_add(1))
                    .ok_or_else(unsupported)?;
                if !vector(schema, element, Some(size), false) {
                    return Err(unsupported());
                }
                Value::Vector(
                    self.call(H::Range, &[Arg::Literal(first), Arg::Literal(last)]),
                    Element::Selector,
                    Some(size),
                )
            }
            (
                P::CompositePack(width),
                columns,
                S::Table {
                    columns: fields,
                    rows: CardinalitySpec::Exact(n),
                },
            ) if width == fields.len()
                && width == columns.len()
                && width > 0
                && varying(schema, n) =>
            {
                let mut handles = Vec::with_capacity(width);
                for (field, column) in fields.iter().zip(columns) {
                    let Value::Vector(h, Element::U64, _) = column else {
                        return Err(unsupported());
                    };
                    if field.schema != u64_body() {
                        return Err(unsupported());
                    }
                    handles.push(*h);
                }
                Value::Table(
                    self.step(Step::Table(handles)),
                    fields
                        .iter()
                        .map(|f| mech_core::hash_str(&f.name))
                        .collect(),
                )
            }
            (P::TableSortIndices, [Value::Table(table, fields), Value::Keys(keys)], _)
                if vector(schema, &S::Index, None, false) =>
            {
                let criteria = keys
                    .iter()
                    .map(|(key, desc)| {
                        let mut ids = fields.iter().enumerate().filter(|(_, f)| *f == key);
                        let (ordinal, _) = ids.next().ok_or_else(unsupported)?;
                        if ids.next().is_some() {
                            return Err(unsupported());
                        }
                        Ok((ordinal as u64) * 2 + u64::from(*desc))
                    })
                    .collect::<Result<Vec<_>>>()?;
                Value::Vector(
                    self.step(Step::Sort(*table, criteria, None)),
                    Element::Index,
                    None,
                )
            }
            (
                P::MatrixRangeAccess,
                [
                    Value::Vector(source, kind, _),
                    Value::Vector(indices, _, length),
                ],
                _,
            ) if matches!(kind, Element::U64 | Element::Index)
                && vector(
                    schema,
                    &if *kind == Element::U64 {
                        u64_body()
                    } else {
                        S::Index
                    },
                    *length,
                    true,
                ) =>
            {
                Value::Vector(self.call(H::Gather, &[*source, *indices]), *kind, *length)
            }
            (P::MatrixScalarAccess, [Value::FirstOnly(summary), index], body)
                if *body == u64_body() && self.ordinal(index) == Some(1) =>
            {
                Value::Scalar(self.step(Step::SelectedFirst(*summary)))
            }
            (P::MatrixScalarAccess, [Value::Vector(words, Element::U64, _), index], body)
                if *body == u64_body()
                    && mech_core::is_positional_selector_schema(
                        self.plan.values()[operands[1].get() as usize]
                            .definition()
                            .body(),
                    ) =>
            {
                let index = if let Some(value) = self.constant(index) {
                    match mech_core::selector::signed_positional_ordinal(value).unwrap_or(0) {
                        n if n < 0 => self.step(Step::FromEnd(*words, n.unsigned_abs())),
                        n => Arg::Literal(n as u64),
                    }
                } else {
                    self.unsigned(index).ok_or_else(unsupported)?
                };
                Value::Scalar(self.step(Step::At(*words, index)))
            }
            (P::ScalarTextConversion, [v], S::String) => {
                let word = self.unsigned(v).ok_or_else(unsupported)?;
                if self.plan.facts().read_roles(output).is_ok_and(|roles| {
                    roles.iter().all(|role| {
                        matches!(
                            role,
                            mech_engine::native_artifact::NativeProgramReadRole::Effect(_)
                        )
                    })
                }) {
                    Value::DecimalOutput(word)
                } else {
                    Value::Text(self.call(H::Text, &[word]))
                }
            }
            _ => return Err(unsupported()),
        };
        Ok(v)
    }
}

pub(super) fn stdin_observation(plan: &Plan) -> Result<V> {
    let [input] = plan.observations() else {
        return Err(backend("thin programs require one stdin text observation"));
    };
    let read = input.request();
    if !plan.inputs().is_empty()
        || plan.resource_requirements().len() != 2
        || (
            read.base_uri.as_str(),
            read.path.as_str(),
            read.operation.as_str(),
            read.intent,
            read.delivery,
        ) != (
            "cli://cli/stdin",
            "text",
            "read",
            ResourceIntent::Read,
            ResourceDelivery::Live,
        )
        || input.ty().definition().body() != &S::String
        || plan.effects().is_empty()
        || !plan.effects().iter().all(|output| {
            let write = output.request();
            (
                write.base_uri.as_str(),
                write.path.as_str(),
                write.operation.as_str(),
                write.intent,
                write.delivery,
            ) == (
                "cli://cli/stdout",
                "line",
                "write",
                ResourceIntent::Send,
                ResourceDelivery::Snapshot,
            ) && output.ty().definition().body() == &S::String
        })
    {
        return Err(backend(
            "unsupported thin program inputs, effects or resources",
        ));
    }
    Ok(input.value())
}

pub(super) fn derive(plan: &Plan) -> Result<Vec<Step>> {
    let input = stdin_observation(plan)?;
    let mut lower = Lower {
        plan,
        values: vec![None; plan.values().len()],
        steps: Vec::new(),
    };
    for (i, c) in plan.constants().iter().enumerate() {
        lower.set(c.value(), Value::Constant(i));
    }
    let regions = collection_reductions::derive(plan);
    let facts = plan.facts();
    let mut joined_projections = BTreeMap::new();
    let mut square_counts = BTreeMap::new();
    let mut tree_grids = BTreeMap::new();
    let mut rotated_counts = BTreeMap::new();
    let mut elided_steps = vec![false; plan.blocks().len()];
    for id in 0..plan.collections().len() as u32 {
        if cfg!(feature = "thin-general") {
            continue;
        }
        if let Some(count) = NativeSquareCount::prove(plan, &facts, id) {
            if let Some(site) = count.elided_height() {
                elided_steps[site as usize] = true;
            }
            square_counts.insert(id, count);
        }
        if let Some(count) = NativeRotatedSquareCount::prove(plan, &facts, id) {
            if let Some(site) = count.elided_height() {
                elided_steps[site as usize] = true;
            }
            tree_grids.insert(count.coordinates(), (count.rows(), count.needle()));
            rotated_counts.insert(id, count.keys());
        }
        if let Some(projection) = collection::joined_ascii_projection(plan, &facts, id) {
            for step in projection.steps.into_iter().flatten() {
                elided_steps[step as usize] = true;
            }
            joined_projections.insert(id, projection);
        }
    }
    let mut at = plan.entry();
    let mut seen = vec![false; plan.blocks().len()];
    loop {
        let block = &plan.blocks()[at as usize];
        if std::mem::replace(&mut seen[at as usize], true) || block.iteration().is_some() {
            return Err(backend("unsupported thin root control flow"));
        }
        if at == plan.activation_boundary().unwrap_or(plan.entry()) {
            let text = lower.call(H::Stdin, &[]);
            lower.set(input, Value::Text(text));
        }
        let mut end = block.terminator();
        match block.action() {
            A::Scalar(Scalar::None) => {}
            A::Scalar(Scalar::Copy { source, output }) => lower.set(*output, lower.get(*source)?),
            A::Scalar(Scalar::Primitive {
                op: op @ (Op::U64Mul | Op::U64Add | Op::U64Sub),
                operands,
                output,
            }) => {
                let [a, b] = operands.as_ref() else {
                    return Err(backend("invalid thin arithmetic arity"));
                };
                let a = lower
                    .unsigned(&lower.get(*a)?)
                    .ok_or_else(|| backend("thin arithmetic needs U64"))?;
                let b = lower
                    .unsigned(&lower.get(*b)?)
                    .ok_or_else(|| backend("thin arithmetic needs U64"))?;
                let v = lower.step(Step::Arithmetic(*op, a, b));
                lower.set(*output, Value::Scalar(v));
            }
            A::LibraryCall {
                template,
                operands,
                output,
            } => {
                if !elided_steps[at as usize] {
                    let v = lower.library(template.primitive(), operands, *output, &elided_steps)?;
                    lower.set(*output, v);
                }
            }
            A::CollectionBegin { collection } => {
                let c = &plan.collections()[*collection as usize];
                let schema = plan.values()[c.output().get() as usize].definition();
                let graphemes = unrestricted_row(schema, CountKeyKind::String);
                if at != c.begin()
                    || c.parent().is_some()
                    || c.parent_collection().is_some()
                    || !(graphemes || unrestricted_row(schema, CountKeyKind::U64))
                {
                    return Err(backend("unsupported thin collection shape"));
                }
                let words = |handle| Value::Vector(handle, Element::U64, None);
                let value = if let Some(&(rows, needle)) = tree_grids.get(collection) {
                    let Value::Lines(text) = lower.get(rows)? else {
                        return Err(backend("rotated square coordinates need text lines"));
                    };
                    Value::PackedTreeGrid(lower.step(Step::PackShiftedRows { text, needle }))
                } else if let Some(&keys) = rotated_counts.get(collection) {
                    let Value::PackedTreeGrid(grid) = lower.get(keys)? else {
                        return Err(backend("rotated square count needs packed rows"));
                    };
                    Value::LengthOnly(lower.step(Step::RotatedSquareCount(grid)))
                } else if graphemes {
                    let source = collection_reductions::identity_source(plan, *collection)
                        .ok_or_else(|| backend("unsupported thin grapheme collection"))?;
                    let input = lower.get(source)?;
                    let text = match input {
                        Value::JoinedLines(lines) => TextSource::JoinedLines(lines),
                        _ => TextSource::Text(lower.text(&input).ok_or_else(|| {
                            backend("thin grapheme collection requires a String")
                        })?),
                    };
                    Value::Graphemes(text)
                } else if let Some(value) = square_counts
                    .get(collection)
                    .and_then(|proof| lower.square_count(proof))
                {
                    value
                } else if let Some(value) = regions.iter().find_map(|r| {
                    (r.collection == *collection)
                        .then(|| lower.adjacent_count(r))
                        .flatten()
                }) {
                    value
                } else if let Some(r) = regions.iter().find(|r| {
                    r.collection == *collection
                        && !matches!(
                            r.operation,
                            Operation::AsciiWordMap
                                | Operation::AsciiMembership { .. }
                                | Operation::AdjacentWords(_)
                                | Operation::GraphemeRow
                        )
                }) {
                    let handle = match (r.operation, lower.get(r.keys)?) {
                        (Operation::PresentU64, Value::Options(source)) => {
                            lower.call(H::Present, &[source])
                        }
                        (
                            Operation::Count(CountKeyKind::U64),
                            Value::Vector(keys, Element::U64, _),
                        ) => {
                            let NativeControlLoop::Collection(g) =
                                &plan.iterations()[r.iteration as usize]
                            else {
                                return Err(backend("invalid count generator"));
                            };
                            let NativeCollectionSource::Value(probes) = g.source() else {
                                return Err(backend("unsupported probe generator"));
                            };
                            let Value::Vector(probes, Element::U64, _) = lower.get(*probes)? else {
                                return Err(backend("unsupported thin probe kind"));
                            };
                            lower.step(Step::Counts { keys, probes })
                        }
                        _ => return Err(backend("unsupported thin collection reduction")),
                    };
                    words(handle)
                } else if let Some(source) =
                    collection_reductions::identity_source(plan, *collection)
                {
                    match lower.get(source)? {
                        Value::Set(handle) | Value::Vector(handle, Element::U64, _) => {
                            words(handle)
                        }
                        _ => return Err(backend("unsupported thin identity collection")),
                    }
                } else {
                    lower
                        .map_graphemes(*collection, joined_projections.remove(collection))
                        .map(words)
                        .or_else(|| lower.filter_range(*collection))
                        .ok_or_else(|| {
                            backend(format!("unsupported thin collection {collection}"))
                        })?
                };
                lower.set(c.output(), value);
                end = plan.blocks()[c.finish() as usize].terminator();
            }
            action => {
                return Err(backend(format!(
                    "unsupported thin source action {action:?}"
                )));
            }
        }
        match end {
            T::Scalar(End::Jump(next)) => at = next,
            T::Scalar(End::Complete) => break,
            _ => return Err(backend("unsupported thin source branch")),
        }
    }
    // Effects are already in canonical delivery order. The host commits their
    // queued immutable payloads together after a successful entry return.
    for output in plan.effects() {
        let value = lower.get(output.value())?;
        if let Value::DecimalOutput(word) = value {
            lower.call(H::StdoutWord, &[word]);
        } else {
            let line = lower
                .text(&value)
                .ok_or_else(|| backend("thin stdout requires text"))?;
            lower.call(H::Stdout, &[line]);
        }
    }
    Ok(lower.steps)
}
