#[path = "table.rs"]
mod table;

use super::CheckResult as Result;
use super::module::Closed;
use super::*;

/// Evaluate a selector once. Integer gathers retain the checked orientation.
/// Logical masks produce one column with one row per selected element.
pub(super) enum Selection {
    Key(Box<Value>, CheckedKey),
    Scalar(Option<usize>, Kind),
    Indices {
        kind: Kind,
        range: bool,
        offsets: Option<Vec<usize>>,
    },
    Axes {
        logical: bool,
        result: Kind,
        offsets: Option<Vec<usize>>,
    },
}

/// Column-major offsets through the views of one addressed update. A
/// logical RHS can address the view before the mask, even when that view
/// reorders or duplicates the root's cells.
pub(super) struct IndexedPlace {
    parents: Vec<Option<usize>>,
    pub selected: Value,
    layout: Layout,
    offsets: Option<Vec<usize>>,
    logical: Option<(Kind, Option<Vec<usize>>)>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Layout {
    Cell,
    Fields,
    Linear,
    Rectangle,
}

/// A full-size logical operand uses the coordinates before the mask.
/// Linear scatter pairs occurrences in order, independent of whether a
/// vector was written as a row or column. Rectangles retain both axes.
pub(super) fn arithmetic_target(
    selected: &Kind,
    logical: Option<&Kind>,
    linear: bool,
    rhs: &Kind,
) -> Kind {
    if let (Kind::Matrix(element, _), Kind::Matrix(_, shape)) = (selected, rhs) {
        if let Some(view @ Kind::Matrix(_, axes)) = logical
            && shape == axes
            && selector_extent(view).is_some()
        {
            return view.clone();
        }
        if linear
            && selector_extent(selected).is_some_and(|count| selector_extent(rhs) == Some(count))
        {
            return Kind::Matrix(element.clone(), shape.clone());
        }
    }
    selected.clone()
}

impl IndexedPlace {
    pub fn scatter(&self) -> bool {
        matches!(self.layout, Layout::Linear | Layout::Rectangle)
    }

    pub fn arithmetic_target(&self, rhs: &Kind) -> Kind {
        arithmetic_target(
            &self.selected.kind,
            self.logical.as_ref().map(|(kind, _)| kind),
            self.layout == Layout::Linear,
            rhs,
        )
    }
}

pub(super) fn selector_extent(kind: &Kind) -> Option<u64> {
    match kind {
        Kind::Tuple(fields) => Some(fields.len() as u64),
        Kind::Table(_, Size::Fixed(rows)) => Some(*rows),
        Kind::Matrix(_, axes) if !axes.is_empty() => axes.iter().try_fold(1u64, |n, axis| {
            if let Size::Fixed(x) = axis {
                n.checked_mul(*x)
            } else {
                None
            }
        }),
        _ => None,
    }
}

/// A record or tuple is constructed as a single value. Its direct field
/// projections can partition an input into disjoint owners. A claim on a
/// field excludes all descendants and every ancestor, in either order.
/// Only static field names participate. A live index cannot prove disjointness.
#[derive(Default)]
struct Parts<'e> {
    taken: bool,
    fields: BTreeMap<&'e str, Parts<'e>>,
}

impl<'e> Parts<'e> {
    fn claim(&mut self, mut e: &'e Expr) -> Result<bool> {
        let mut path = Vec::new();
        while let Expr::Field(base, key, _) = e {
            let [key] = key.as_slice() else {
                return Ok(false);
            };
            path.push(key.as_str());
            e = base;
        }
        let Expr::Name(root) = e else {
            return Ok(false);
        };
        if path.is_empty() {
            return Ok(false);
        }
        let conflict = || format!("stale owner {root}, overlapping fields in one aggregate");
        let mut branch = self.fields.entry(root).or_default();
        for field in path.into_iter().rev() {
            if branch.taken {
                return Err(conflict().into());
            }
            branch = branch.fields.entry(field).or_default();
        }
        if branch.taken || !branch.fields.is_empty() {
            return Err(conflict().into());
        }
        branch.taken = true;
        Ok(true)
    }
}

const RESULT_WIDTH_PREFIX: &str = "#result-";

/// A branch keeps the common cell kind and all shared size evidence.
/// An open arm may supply the result view. Distinct private iteration
/// widths are existential at the join and cannot name the selected row.
pub(super) fn alternative_result(items: &[Value]) -> Result<Kind> {
    fn view(kinds: &[&Kind]) -> Option<Kind> {
        let first = *kinds.first()?;
        if let Some(kind) = uniform_kind(kinds.iter().copied()) {
            return Some(kind);
        }
        match first {
            Kind::Matrix(..) => {
                let mut target = first.clone();
                for &kind in &kinds[1..] {
                    let (Kind::Matrix(cell, _), Kind::Matrix(actual, axes)) = (&mut target, kind)
                    else {
                        return None;
                    };
                    **cell = uniform_kind([cell.as_ref(), actual.as_ref()].into_iter())?;
                    if !target.accepts(kind)
                        && let Kind::Matrix(_, selected) = &mut target
                    {
                        selected.clone_from(axes);
                    }
                }
                if kinds.iter().all(|k| target.accepts(k)) {
                    return Some(target);
                }
                if kinds.iter().all(|k| {
                    matches!(k, Kind::Matrix(_, axes)
                        if matches!(axes.as_slice(), [Size::Fixed(1), Size::Name(n)]
                            if n.starts_with(RESULT_WIDTH_PREFIX)))
                }) && let Kind::Matrix(_, axes) = &mut target
                {
                    axes[1] = Size::Any;
                }
                kinds.iter().all(|k| target.accepts(k)).then_some(target)
            }
            Kind::Tuple(fields) => {
                let tuples = kinds
                    .iter()
                    .map(|k| match k {
                        Kind::Tuple(values) if values.len() == fields.len() => Some(values),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>()?;
                (0..fields.len())
                    .map(|i| {
                        let parts = tuples.iter().map(|values| &values[i]).collect::<Vec<_>>();
                        view(&parts)
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(Kind::Tuple)
            }
            Kind::Record(fields) => {
                if !kinds
                    .iter()
                    .all(|k| matches!(k, Kind::Record(v) if v.len() == fields.len()))
                {
                    return None;
                }
                fields
                    .iter()
                    .enumerate()
                    .map(|(i, (name, _))| {
                        let parts = kinds
                            .iter()
                            .map(|k| match k {
                                Kind::Record(values) if values[i].0 == *name => Some(&values[i].1),
                                _ => None,
                            })
                            .collect::<Option<Vec<_>>>()?;
                        Some((name.clone(), view(&parts)?))
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(Kind::Record)
            }
            _ => None,
        }
    }
    let kinds = items.iter().map(|v| &v.kind).collect::<Vec<_>>();
    view(&kinds).ok_or_else(|| "incompatible match result kinds".into())
}

pub(super) fn common(items: &[Value]) -> Result<Kind> {
    uniform_kind(items.iter().map(|v| &v.kind))
        .ok_or_else(|| "incompatible collection element kinds".into())
}

fn uniform_kind<'a>(mut kinds: impl Iterator<Item = &'a Kind>) -> Option<Kind> {
    let mut k = kinds.next().cloned().unwrap_or(Kind::Any);
    for kind in kinds {
        if let (Kind::Numeric(a), Kind::Numeric(b)) = (&mut k, kind) {
            if a.repr == b.repr && a.unit == b.unit && a.interval != b.interval {
                a.interval = None;
                continue;
            }
        }
        if &k != kind {
            return None;
        }
    }
    Some(k)
}

pub(super) fn equal(a: &Value, b: &Value) -> Result<bool> {
    if matches!(a.kind, Kind::Nominal { .. }) || matches!(b.kind, Kind::Nominal { .. }) {
        return Err("nominal equality requires an explicit operation".into());
    }
    if let (Some(x), Some(y)) = (a.number(), b.number()) {
        return x.compare("==", y)?.ok_or("unresolved comparison".into());
    }
    match (&a.data, &b.data) {
        (Data::Text(x), Data::Text(y)) => Ok(x == y),
        (Data::Id(x), Data::Id(y)) => Ok(x == y),
        (Data::Index(x), Data::Index(y)) => Ok(x == y),
        (Data::Bool(x), Data::Bool(y)) => Ok(x == y),
        _ => Err("expected comparable values".into()),
    }
}

/// The same known-key equality applies to sets and maps. Live candidates
/// still need the physical packer's per-turn check.
fn distinct(items: &mut Vec<Value>, element: &Kind) -> Result<()> {
    match element {
        Kind::Numeric(_) | Kind::QuantityKey(_) => {
            let mut keys = BTreeSet::new();
            items.retain(|v| {
                v.number()
                    .and_then(Number::comparison_key)
                    .is_none_or(|k| keys.insert(k))
            });
        }
        Kind::String => {
            let mut keys = BTreeSet::new();
            items.retain(|v| v.text().is_none_or(|x| keys.insert(x.to_owned())));
        }
        Kind::Bool => {
            let mut keys = BTreeSet::new();
            items.retain(|v| v.boolean().is_none_or(|x| keys.insert(x)));
        }
        Kind::Nominal { .. } if items.len() > 1 => {
            return Err("nominal equality requires an explicit operation".into());
        }
        _ if items.len() > 1 => return Err("expected comparable keys".into()),
        _ => {}
    }
    Ok(())
}

pub(super) fn set_data(mut items: Vec<Value>, element: &Kind) -> Result<Data> {
    if matches!(element, Kind::Tuple(_) | Kind::Option(_)) {
        // Composite keys need the resident packer's canonical ordering and
        // equality. Source order and source length are not cardinality facts.
        if element.affine()
            || !declared_type(element)?.satisfies(mech_core::BuiltinKindPredicate::Keyable)
        {
            return Err("set elements must be copyable keys".into());
        }
        return Ok(Data::Unknown);
    }
    if !items.iter().all(Value::materialized) {
        return Ok(Data::Unknown);
    }
    distinct(&mut items, element)?;
    Ok(Data::Items(items))
}

pub(super) fn element_kind(
    kind: &Kind,
    index: Option<usize>,
) -> super::Result<std::borrow::Cow<'_, Kind>> {
    use std::borrow::Cow;
    Ok(match kind {
        Kind::Table(columns, _) => Cow::Owned(Kind::Record(columns.clone())),
        Kind::Tuple(fields) => Cow::Borrowed(match index {
            Some(i) => fields.get(i).ok_or("tuple index out of bounds")?,
            None => fields
                .first()
                .filter(|first| fields.iter().all(|f| f == *first))
                .ok_or("a heterogeneous tuple requires a constant ordinal")?,
        }),
        // Each generator item is a string containing one extended grapheme.
        // The resident generator owns segmentation and the live item count.
        Kind::String | Kind::Dynamic => Cow::Borrowed(kind),
        Kind::Matrix(k, _) | Kind::Set(k) | Kind::ExactSet(k, _) => Cow::Borrowed(k.as_ref()),
        _ => return Err("expected indexable collection".into()),
    })
}

impl Value {
    fn collection_items(&self) -> Option<std::borrow::Cow<'_, [Value]>> {
        use std::borrow::Cow;
        let xs = self.items()?;
        if let Kind::Matrix(_, axes) = &self.kind
            && let [Size::Fixed(rows), Size::Fixed(columns)] = axes.as_slice()
            && *rows > 1
            && *columns > 1
        {
            let rows = usize::try_from(*rows).ok()?;
            let columns = usize::try_from(*columns).ok()?;
            return (0..xs.len())
                .map(|i| {
                    xs.get(crate::artifact::collection_offset(rows, columns, i)?)
                        .cloned()
                })
                .collect::<Option<Vec<_>>>()
                .map(Cow::Owned);
        }
        Some(Cow::Borrowed(xs))
    }
}

/// A qualifier or match arm introduces fresh lexical bindings after
/// checking its source. Keep the original cell, including any prior move,
/// until scope exit. Repeated bindings at the same level are an error.
#[derive(Default)]
pub(super) struct BindingScope {
    saved: BTreeMap<String, Option<Binding>>,
    moved: Option<BTreeSet<String>>,
}

impl BindingScope {
    pub(super) fn enter(&mut self, locals: &mut State, name: &str) -> Result<()> {
        if self.saved.contains_key(name) {
            return Err(format!("duplicate binding {name}").into());
        }
        if let Some(moved) = &mut self.moved {
            let prior = moved.remove(name);
            if !prior && locals.bindings.get(name).is_some_and(|b| b.moved.is_some()) {
                return Err(format!("repeated transfer of {name}").into());
            }
        }
        self.saved
            .insert(name.to_owned(), locals.bindings.remove(name));
        Ok(())
    }

    pub(super) fn restore(self, locals: &mut State) {
        for (name, binding) in self.saved {
            if let Some(binding) = binding {
                locals.bindings.insert(name, binding);
            } else {
                locals.bindings.remove(&name);
            }
        }
    }
}

// Project disjoint lexical slots from the same layout used for emission.
// A failed length or equality test skips an item, just like a filter.
pub(super) struct Projection {
    pub fields: Vec<Value>,
    pub refutable: bool,
}

impl instruction::CheckedCast {
    pub(super) fn text_number(
        source: &Value,
        result: &Kind,
        step: &mech_core::ConversionStep,
    ) -> Result<Value> {
        use mech_core::ValueDataDraft;
        let Data::Text(text) = &source.data else {
            return Ok(Value::unknown(result));
        };
        let ValueDataDraft::Option(parsed) =
            mech_core::execute_conversion_draft(ValueDataDraft::String(text.clone()), step)
                .map_err(|error| error.to_string())?
        else {
            return Err("expected optional number".into());
        };
        let payload = parsed
            .value
            .as_deref()
            .map(crate::numeric_storage::number)
            .transpose()?;
        Ok(Value {
            kind: result.clone(),
            data: Data::Items(payload.into_iter().map(Value::numeric).collect()),
        })
    }

    // Use core's checked conversion for closed rows and the test evaluator.
    // A live source keeps its checked shape and never invents a parse result.
    pub(super) fn text_row(&self, source: &Value) -> Result<Value> {
        use mech_core::ConversionStep;
        let (
            Kind::Matrix(element, _),
            CastPlan::Convert(mech_core::ConversionPlan {
                step: ConversionStep::MatrixElements(cell),
                ..
            }),
        ) = (&self.result, &self.plan)
        else {
            return Err("missing matrix conversion".into());
        };
        let Some(items) = source.items() else {
            return Ok(Value::unknown(&self.result));
        };
        let values = items
            .iter()
            .map(|item| Self::text_number(item, element, &cell.step))
            .collect::<Result<_>>()?;
        Ok(Value {
            kind: self.result.clone(),
            data: Data::Items(values),
        })
    }
}

impl instruction::GeneratorPattern {
    pub(super) fn conversion(
        &self,
        source: &Kind,
    ) -> Result<Option<Box<instruction::CheckedCast>>> {
        if let Some(target @ Kind::Numeric(_)) = &self.root
            && let Kind::Matrix(element, axes) = source
            && **element == Kind::String
        {
            let row = Kind::Matrix(
                Box::new(Kind::Option(Box::new(target.clone()))),
                axes.clone(),
            );
            return Ok(instruction::CheckedCast::initializer(source, &row)?.map(Box::new));
        }
        Ok(None)
    }
}

impl crate::source_semantics::GeneratorLayout {
    pub(super) fn project(&self, item: &Value) -> Result<Option<Projection>> {
        use crate::CollectionPattern as P;
        fn visit(
            pattern: &P<
                Option<Box<crate::source_semantics::GeneratorAnnotation>>,
                crate::MatchPatternValue<
                    Box<(crate::SchemaDraft, mech_core::snapshot::ValueDataDraft)>,
                >,
            >,
            kind: &Kind,
            item: Option<&Value>,
            out: &mut Projection,
        ) -> Result<bool> {
            let items = item.and_then(Value::items);
            match (pattern, kind) {
                (P::Bind { local, schema }, _) if *local as usize == out.fields.len() => {
                    // A payload annotation filters absent elements. Unannotated
                    // bindings and explicit option annotations keep the wrapper.
                    let (kind, item) = match (schema.as_ref().map(|a| &a.kind), kind) {
                        (Some(target), Kind::Option(inner))
                            if !matches!(target, Kind::Option(_)) && target == inner.as_ref() =>
                        {
                            out.refutable = true;
                            let payload = match items {
                                None => None,
                                Some([]) => return Ok(false),
                                Some([payload]) => Some(payload),
                                _ => return Err("invalid optional generator item".into()),
                            };
                            (target, payload)
                        }
                        (Some(target), Kind::Dynamic)
                            if target != kind && target.can_embed_dynamic() =>
                        {
                            // Absence or a mismatched embedded schema filters
                            // this element on the resident path.
                            out.refutable = true;
                            (target, None)
                        }
                        (Some(target), Kind::Matrix(..)) if target.accepts(kind) => (kind, item),
                        (Some(target), _) if target != kind => {
                            return Err(
                                "pattern annotation differs from the collection element".into()
                            );
                        }
                        _ => (kind, item),
                    };
                    out.fields
                        .push(item.cloned().unwrap_or_else(|| Value::unknown(kind)));
                }
                (P::Wildcard, _) => (),
                (P::Equal(crate::MatchPatternValue::Binding(index)), _) => {
                    let bound = out
                        .fields
                        .get(*index as usize)
                        .ok_or("missing generator binding")?;
                    if bound.kind != *kind || bound.kind.affine() {
                        return Err("incompatible repeated generator binding".into());
                    }
                    if let Some(item) = item
                        && item.materialized()
                        && bound.materialized()
                    {
                        return equal(bound, item);
                    }
                }
                (P::Equal(_), _) => {
                    out.refutable = true;
                }
                (P::Enum { payload: None, .. }, Kind::Enum { .. } | Kind::Option(_)) => (),
                (P::Tuple(patterns), Kind::Dynamic) => {
                    out.refutable = true;
                    for part in patterns {
                        if !visit(part, kind, None, out)? {
                            return Ok(false);
                        }
                    }
                }
                (P::Array { .. }, Kind::Dynamic) => {
                    out.refutable = true;
                    let row =
                        Kind::Matrix(Box::new(Kind::Dynamic), vec![Size::Fixed(1), Size::Any]);
                    return visit(pattern, &row, None, out);
                }
                (P::Tuple(patterns), Kind::Tuple(fields)) if patterns.len() == fields.len() => {
                    for (i, (part, field)) in patterns.iter().zip(fields).enumerate() {
                        if !visit(part, field, items.and_then(|xs| xs.get(i)), out)? {
                            return Ok(false);
                        }
                    }
                }
                (
                    P::Array {
                        prefix,
                        rest,
                        suffix,
                    },
                    Kind::Matrix(element, _),
                ) => {
                    let cells = item.and_then(Value::collection_items);
                    let items = cells.as_deref();
                    let fixed = prefix.len() + suffix.len();
                    if items
                        .is_some_and(|xs| xs.len() < fixed || (rest.is_none() && xs.len() != fixed))
                    {
                        return Ok(false);
                    }
                    for (i, part) in prefix.iter().enumerate() {
                        if !visit(part, element, items.map(|xs| &xs[i]), out)? {
                            return Ok(false);
                        }
                    }
                    if let Some(part) = rest.as_deref()
                        && !matches!(part, P::Wildcard)
                    {
                        let row = Kind::Matrix(element.clone(), vec![Size::Fixed(1), Size::Any]);
                        let middle = items.map(|xs| Value {
                            kind: row.clone(),
                            data: Data::Items(xs[prefix.len()..xs.len() - suffix.len()].to_vec()),
                        });
                        if !visit(part, &row, middle.as_ref(), out)? {
                            return Ok(false);
                        }
                    }
                    for (i, part) in suffix.iter().enumerate() {
                        let value = items.map(|xs| &xs[xs.len() - suffix.len() + i]);
                        if !visit(part, element, value, out)? {
                            return Ok(false);
                        }
                    }
                }
                _ => return Err("generator pattern does not match the element schema".into()),
            }
            Ok(true)
        }
        let mut values = Projection {
            fields: Vec::with_capacity(self.len()),
            refutable: !crate::artifact::structurally_irrefutable_shape(&self.slots),
        };
        if !visit(&self.slots, &item.kind, Some(item), &mut values)? {
            return Ok(None);
        }
        if values.fields.len() != self.len() {
            return Err("inconsistent lexical bindings".into());
        }
        Ok(Some(values))
    }
}

struct IterationBody {
    order: crate::source_semantics::QualifierOrder,
    sources: Vec<instruction::CheckedGenerator>,
    yielded: Signal,
    value: Value,
    collection: Option<Value>,
    filtered: bool,
}

impl Frame<'_> {
    pub fn repr<'k>(&self, kind: &'k Kind) -> Result<&'k Kind> {
        match kind {
            Kind::Nominal { origin, repr, .. } if self.owns(origin) => Ok(repr),
            Kind::Nominal { origin, .. } => Err(format!("cannot inspect opaque {origin}").into()),
            other => Ok(other),
        }
    }

    pub(super) fn axis_value(
        &mut self,
        base: &Expr,
        selectors: &[Option<Expr>],
        site: &instruction::Site<instruction::CheckedAxes>,
    ) -> Result<Value> {
        self.open_input(base)?;
        let matrix = self.expr(base, None, Destination::Operand)?;
        let address = self.axis_selection(&matrix, base, selectors, site)?;
        self.selected(&matrix, &address)
    }

    pub(super) fn axis_selection(
        &mut self,
        matrix: &Value,
        base: &Expr,
        selectors: &[Option<Expr>],
        site: &instruction::Site<instruction::CheckedAxes>,
    ) -> Result<Selection> {
        let representation = self.repr(&matrix.kind)?;
        if !matches!(selectors, [None] | [_, _]) {
            return Err("invalid matrix selector arity".into());
        }
        let mut inputs = vec![None; selectors.len()].into_boxed_slice();
        let mut offsets = [None, None];
        let mut logical = false;
        let mut populations = [None; 2];
        for (axis, selector) in selectors.iter().enumerate() {
            let Some(index) = selector else { continue };
            let Kind::Matrix(element, axes) = representation else {
                return Err("axis selection requires a matrix".into());
            };
            let size = &instruction::CheckedAxes::rectangular(axes)?[axis];
            let extent = Kind::Matrix(element.clone(), vec![size.clone()]);
            let input = self.position_input(index, &extent)?;
            if let Kind::Matrix(cell, _) = &input.kind {
                offsets[axis] = if **cell == Kind::Bool {
                    logical = true;
                    let positions = self.mask_offsets(index, &input, &extent)?;
                    populations[axis] = positions.as_ref().map(|v| v.len() as u64);
                    positions
                } else if instruction::CheckedSelection::ordinal_kind(cell) {
                    self.selector_offsets(&input, &extent, None)?
                } else {
                    return Err("axis selection requires integer selectors or masks".into());
                };
                inputs[axis] = Some(input.kind);
            } else {
                let (offset, kind) = self.axis_ordinal(&input, &extent)?;
                offsets[axis] = offset.map(|i| vec![i]);
                inputs[axis] = Some(kind);
            }
        }
        self.ensure_live_place(base)?;
        let kind = instruction::CheckedAxes::result(representation, &inputs, populations)?;
        let mut positions = None;
        if inputs
            .iter()
            .zip(&offsets)
            .all(|(i, offset)| i.is_none() || offset.is_some())
            && let Kind::Matrix(_, axes) = representation
            && let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice()
        {
            // Matrix values use column-major offsets. A retained axis
            // iterates in source order without evaluating an index twice.
            let height = usize::try_from(*h).map_err(|_| "matrix extent overflow")?;
            let width = usize::try_from(*w).map_err(|_| "matrix extent overflow")?;
            // A live matrix can have a fixed layout even though none
            // of its lane values is a valid compile-time fact.
            let len = height.checked_mul(width).ok_or("matrix extent overflow")?;
            if matrix.items().is_some_and(|items| len != items.len()) {
                return Err("inconsistent matrix storage".into());
            }
            let rows = offsets[0].as_ref().map_or(height, Vec::len);
            let columns = offsets[1].as_ref().map_or(width, Vec::len);
            let count = rows
                .checked_mul(columns)
                .ok_or("matrix selection overflow")?;
            let cell = |r: usize, c: usize| {
                let row = offsets[0].as_ref().map_or(r, |v| v[r]);
                let column = offsets[1].as_ref().map_or(c, |v| v[c]);
                column * height + row
            };
            if !self.checking() || count <= 4096 {
                // As with ranges, keep large Cartesian products symbolic
                // until the execution budget is available.
                #[cfg(test)]
                if let Some(env) = self.environment {
                    env.charge(count)?;
                }
                let mut cells = Vec::new();
                cells
                    .try_reserve_exact(count)
                    .map_err(|_| "matrix selection allocation failed")?;
                if count > 0 {
                    for c in 0..columns {
                        for r in 0..rows {
                            cells.push(cell(r, c));
                        }
                    }
                }
                positions = Some(cells);
            }
        }
        if self.recording && self.checking() {
            site.get_or_init(|| {
                Box::new(instruction::CheckedAxes {
                    base: matrix.kind.clone(),
                    inputs,
                    populations,
                    result: kind.clone(),
                })
            });
        }
        Ok(Selection::Axes {
            logical,
            result: kind,
            offsets: positions,
        })
    }

    fn axis_ordinal(&mut self, input: &Value, extent: &Kind) -> Result<(Option<usize>, Kind)> {
        if let Some(number) = input.number()
            && !matches!(input.kind, Kind::Nominal { .. })
            && (number.is_open() && number.as_integer().is_none()
                || number.kind().is_some_and(|n| n.repr.is_float()))
        {
            let number = number.resolve(None)?;
            let kind = Kind::Numeric(number.kind().ok_or("missing selector kind")?.clone());
            if !number.is_known() {
                self.flow.may_fail = true;
                return Ok((None, kind));
            }
            let position = mech_core::selector::signed_float_ordinal(
                number.as_f64().ok_or("unsupported selector")?,
            )
            .map_err(|_| "selector outside 1..=u32::MAX in magnitude")?;
            return Ok((self.ordinal_offset(position, extent, None)?, kind));
        }
        self.ordinal(input, extent, None, false)
    }

    pub(super) fn record_selection(
        &self,
        site: &instruction::SelectionSite,
        base: &Kind,
        selection: Option<&Selection>,
        result: &Kind,
    ) {
        if self.recording && self.checking() {
            site.get_or_init(|| {
                Box::new(instruction::CheckedSelection {
                    base: base.clone(),
                    key: match selection {
                        Some(Selection::Key(_, plan)) => Some(plan.clone()),
                        _ => None,
                    },
                    ordinal: match selection {
                        Some(Selection::Scalar(_, kind)) => Some(kind.clone()),
                        _ => None,
                    },
                    indices: match selection {
                        Some(Selection::Indices { kind, .. }) => Some(kind.clone()),
                        _ => None,
                    },
                    tuple_ordinal: match selection {
                        Some(Selection::Scalar(Some(offset), _))
                            if matches!(base, Kind::Tuple(_)) =>
                        {
                            Some(*offset as u64 + 1)
                        }
                        _ => None,
                    },
                    result: result.clone(),
                })
            });
        }
    }

    pub(super) fn indexed_value(
        &mut self,
        base: &Expr,
        index: &Expr,
        site: &instruction::SelectionSite,
    ) -> Result<Value> {
        self.open_input(base)?;
        // Selector evaluation can itself transfer the observed owner. Keep
        // only shape metadata across that call, then borrow the live binding
        // and copy just the selected element.
        if let Expr::Name(name) = base
            && let Some(value) = self.borrow_value(name)?
        {
            self.ensure_live_place(base)?;
            let kind = value.kind.clone();
            let len = value.items().map(<[_]>::len);
            let i = self.index_parts(index, &kind, len, false)?;
            self.ensure_live_place(base)?;
            let value = self.borrow_value(name)?.ok_or("missing indexed binding")?;
            let result = self.selected(value, &i)?;
            self.record_selection(site, &kind, Some(&i), &result.kind);
            return Ok(result);
        }
        let value = self.expr(base, None, Destination::Operand)?;
        let i = self.index_parts(index, &value.kind, value.items().map(<[_]>::len), false)?;
        self.ensure_live_place(base)?;
        let result = self.selected(&value, &i)?;
        self.record_selection(site, &value.kind, Some(&i), &result.kind);
        Ok(result)
    }

    pub(super) fn selection(&mut self, index: &Expr, value: &Value) -> Result<Selection> {
        self.index_parts(index, &value.kind, value.items().map(<[_]>::len), true)
    }

    pub(super) fn selected(&self, value: &Value, selector: &Selection) -> Result<Value> {
        if value.kind == Kind::Dynamic {
            return Ok(Value::unknown(&Kind::Dynamic));
        }
        if value.kind == Kind::String {
            // A colon is the identity. All other reads produce one string,
            // with its grapheme boundaries resolved by the execution host.
            return Ok(match selector {
                Selection::Axes { .. } => value.clone(),
                _ => Value::unknown(&Kind::String),
            });
        }
        match selector {
            Selection::Key(key, _) => {
                let Kind::Map(_, result) = self.repr(&value.kind)? else {
                    return Err("expected a map".into());
                };
                // A map stores its keys and values in corresponding halves.
                // A miss is a fallible access on the executing path, even
                // when the compiler has enough information to predict it.
                if let Some(items) = value.items()
                    && key.materialized()
                {
                    let (keys, values) = items.split_at(items.len() / 2);
                    for (candidate, selected) in keys.iter().zip(values) {
                        if candidate.materialized() && equal(candidate, key)? {
                            return Ok(selected.clone());
                        }
                    }
                }
                Ok(Value::unknown(result))
            }
            Selection::Scalar(i, _) => self.element(value, *i),
            Selection::Axes {
                result, offsets, ..
            } => {
                let Kind::Matrix(element, _) = self.repr(&value.kind)? else {
                    return Err("axis selection requires a matrix".into());
                };
                if result == element.as_ref() {
                    return self
                        .element(value, offsets.as_ref().and_then(|xs| xs.first().copied()));
                }
                Ok(Value {
                    kind: result.clone(),
                    data: Self::selected_items(value, offsets.as_deref())?,
                })
            }
            Selection::Indices {
                kind,
                offsets,
                range,
            } => {
                let Kind::Matrix(selector, axes) = kind else {
                    unreachable!()
                };
                let Kind::Matrix(element, source) = self.repr(&value.kind)? else {
                    return Err("a gather requires a matrix".into());
                };
                let data = Self::selected_items(value, offsets.as_deref())?;
                Ok(Value {
                    kind: Kind::Matrix(
                        element.clone(),
                        if **selector == Kind::Bool {
                            let count = offsets
                                .as_ref()
                                .map_or(Size::Any, |v| Size::Fixed(v.len() as u64));
                            vec![count, Size::Fixed(1)]
                        } else {
                            instruction::CheckedSelection::gather_axes(source, axes, *range)
                        },
                    ),
                    data,
                })
            }
        }
    }

    fn selected_items(value: &Value, offsets: Option<&[usize]>) -> Result<Data> {
        match (offsets, value.items()) {
            (Some(indices), Some(values)) => indices
                .iter()
                .map(|&i| {
                    values
                        .get(i)
                        .cloned()
                        .ok_or_else(|| "index out of bounds".into())
                })
                .collect::<Result<_>>()
                .map(Data::Items),
            _ => Ok(Data::Unknown),
        }
    }

    /// Each subscript is checked once, in the coordinate system produced
    /// by the preceding selection. No identity map of the owner is needed.
    pub(super) fn indexed_place(&mut self, name: &str, path: &[&Expr]) -> Result<IndexedPlace> {
        fn compose(parent: &[usize], child: &[usize]) -> Result<Vec<usize>> {
            child
                .iter()
                .map(|&i| {
                    parent
                        .get(i)
                        .copied()
                        .ok_or_else(|| "index out of bounds".into())
                })
                .collect()
        }
        let mut view = self.read(name)?;
        if matches!(view.kind, Kind::Table(..)) && path.len() == 2 {
            return self.table_place(&view, path[1]);
        }
        let mut parents = Vec::new();
        let mut offsets: Option<Vec<usize>> = None;
        let mut logical: Option<(Kind, Option<Vec<usize>>)> = None;
        for (step, target) in path.iter().enumerate() {
            let last = step + 1 == path.len();
            if !matches!(
                self.repr(&view.kind)?,
                Kind::Matrix(..)
                    | Kind::Record(_)
                    | Kind::Table(..)
                    | Kind::Tuple(_)
                    | Kind::Map(..)
                    | Kind::Set(_)
                    | Kind::ExactSet(..)
            ) {
                let node = match target {
                    Expr::Index(_, _, site) | Expr::Field(_, _, site) => &site.source,
                    Expr::Axis(_, _, site) => &site.source,
                    _ => return Err("expected a selection".into()),
                };
                return Err(crate::SourceSemanticError::assignment_selection(
                    node.as_ref().ok_or("missing assignment selection")?,
                )
                .into());
            }
            if let Expr::Field(_, names, site) = target {
                if !matches!(view.kind, Kind::Record(_)) {
                    return Err("expected a mutable record".into());
                }
                let (selected, offsets) = self.project_fields(
                    &view,
                    names,
                    site,
                    if last {
                        FieldUse::Write
                    } else {
                        FieldUse::Member
                    },
                )?;
                if last {
                    let layout = if names.len() == 1 {
                        Layout::Cell
                    } else {
                        Layout::Fields
                    };
                    return Ok(IndexedPlace {
                        parents,
                        selected,
                        layout,
                        offsets: Some(offsets),
                        logical: None,
                    });
                }
                let [i] = offsets.as_slice() else {
                    return Err("expected one parent field".into());
                };
                parents.push(Some(*i));
                view = selected;
                continue;
            }
            let selector = match target {
                Expr::Index(base, index, _) => {
                    let ix =
                        self.index_parts(index, &view.kind, view.items().map(<[_]>::len), last)?;
                    self.ensure_live_place(base)?;
                    ix
                }
                Expr::Axis(base, selectors, site) if matches!(view.kind, Kind::Matrix(..)) => {
                    self.axis_selection(&view, base, selectors, site)?
                }
                _ => return Err("axis updates require a matrix place".into()),
            };
            let selected = self.selected(&view, &selector)?;
            if let Expr::Index(_, _, site) = target {
                self.record_selection(site, &view.kind, Some(&selector), &selected.kind);
            }
            let (next, layout, mask) = match selector {
                Selection::Scalar(offset, _) => (offset.map(|i| vec![i]), Layout::Cell, false),
                Selection::Key(..) => (None, Layout::Cell, false),
                Selection::Indices { offsets, kind, .. } => (
                    offsets,
                    Layout::Linear,
                    matches!(kind, Kind::Matrix(cell, _) if *cell == Kind::Bool),
                ),
                Selection::Axes {
                    offsets,
                    result,
                    logical,
                } => (
                    offsets,
                    if matches!(result, Kind::Matrix(..)) {
                        Layout::Rectangle
                    } else {
                        Layout::Cell
                    },
                    logical,
                ),
            };
            if !last && layout == Layout::Cell {
                if !matches!(path[step + 1], Expr::Field(..)) {
                    return Err("nested subscripts require a matrix view".into());
                }
                parents.push(next.as_ref().and_then(|ids| ids.first().copied()));
                view = selected;
                continue;
            }
            if !last && matches!(path[step + 1], Expr::Field(..)) {
                return Err("field selection requires a single record".into());
            }
            if mask {
                logical = Some((view.kind, next.clone()));
            } else if let Some((_, positions)) = &mut logical {
                *positions = match (&*positions, &next) {
                    (Some(parent), Some(indices)) => Some(compose(parent, indices)?),
                    _ => None,
                };
            }
            offsets = match (&offsets, next) {
                (_, child) if step == parents.len() => child,
                (Some(parent), Some(child)) => Some(compose(parent, &child)?),
                _ => None,
            };
            if last {
                return Ok(IndexedPlace {
                    parents,
                    selected,
                    layout,
                    offsets,
                    logical,
                });
            }
            view = selected;
        }
        Err("expected a subscript".into())
    }

    /// For known values check each intermediate store in occurrence order.
    /// Unknown inputs keep the ordered update and its checks in the graph.
    pub(super) fn apply_indices(
        &mut self,
        data: &mut Data,
        place: &IndexedPlace,
        source: &Value,
        operator: &str,
        sample: bool,
    ) -> Result<()> {
        fn members(data: &mut Data) -> Option<&mut [Value]> {
            match data {
                Data::Items(cells) => Some(cells),
                Data::SharedMatrix(cells) => Some(Arc::make_mut(cells).as_mut_slice()),
                _ => None,
            }
        }
        let mut data = data;
        for parent in &place.parents {
            let Some(i) = parent else {
                *data = Data::Unknown;
                return Ok(());
            };
            let Some(cells) = members(data) else {
                return Ok(());
            };
            data = &mut cells.get_mut(*i).ok_or("index out of bounds")?.data;
        }
        let Some(indices) = &place.offsets else {
            *data = Data::Unknown;
            return Ok(());
        };
        let incoming_cells = if place.layout == Layout::Fields
            || place.scatter() && matches!(source.kind, Kind::Matrix(..))
        {
            let Some(items) = source.items() else {
                *data = Data::Unknown;
                return Ok(());
            };
            Some(items)
        } else {
            None
        };
        let Some(cells) = members(data) else {
            return Ok(());
        };
        if place.layout == Layout::Fields {
            let values = incoming_cells.ok_or("expected a tuple replacement")?;
            if indices.len() != values.len() {
                return Err("invalid field count".into());
            }
            for (&i, value) in indices.iter().zip(values) {
                *cells.get_mut(i).ok_or("missing field")? = value.clone();
            }
            return Ok(());
        }
        if !place.scatter() {
            let [index] = indices.as_slice() else {
                return Err("invalid cell address".into());
            };
            *cells.get_mut(*index).ok_or("index out of bounds")? = source.clone();
            return Ok(());
        }
        use crate::source_semantics::MatrixLanes;
        let shape = |kind: &Kind| match kind {
            Kind::Matrix(_, axes) => match axes.as_slice() {
                [Size::Fixed(rows), Size::Fixed(cols)] => Some(MatrixLanes {
                    rows: *rows,
                    cols: *cols,
                }),
                _ => None,
            },
            _ => None,
        };
        let rect = (place.layout == Layout::Rectangle)
            .then(|| shape(&place.selected.kind))
            .flatten();
        let source_shape = shape(&source.kind);
        if rect.is_some_and(|shape| shape.count() != Some(indices.len()))
            || source_shape.is_some_and(|shape| shape.count() != incoming_cells.map(<[_]>::len))
        {
            return Err("inconsistent indexed matrix storage".into());
        }
        let logical = place.logical.as_ref().and_then(|(view, positions)| {
            (source_shape.is_some() && shape(view) == source_shape)
                .then_some(positions.as_deref())
                .flatten()
        });
        if logical.is_none()
            && let (Some(rect), Some(rhs)) = (rect, source_shape)
        {
            if rhs.broadcast(rect) != Some(rect) {
                return Err("different matrix shapes".into());
            }
        } else if logical.is_none() && incoming_cells.is_some_and(|xs| xs.len() != indices.len()) {
            return Err("selector and update lengths differ".into());
        }
        // A full-size replacement is positional. Compound updates always
        // consume the compact RHS in occurrence order, including repeats.
        let positional = rect.is_some()
            && operator == "="
            && incoming_cells.is_some_and(|xs| xs.len() == cells.len());
        for ordinal in 0..indices.len() {
            // Rectangular assignments visit rows first, as in the resident
            // addressed kernel. Both private matrices are column-major.
            let (k, incoming) = if let Some(rect) = rect {
                let column = ordinal % rect.cols as usize;
                let row = ordinal / rect.cols as usize;
                let k = column * rect.rows as usize + row;
                (k, source_shape.map_or(k, |rhs| rhs.offset(rect, k)))
            } else {
                (ordinal, ordinal)
            };
            let i = indices[k];
            let lane = cells.get_mut(i).ok_or("index out of bounds")?;
            let incoming = if let Some(positions) = logical {
                positions[k]
            } else if positional {
                i
            } else {
                incoming
            };
            let rhs = match incoming_cells {
                Some(xs) => xs.get(incoming).ok_or("update operand out of bounds")?,
                None => source,
            };
            *lane = if operator == "=" {
                rhs.clone()
            } else {
                let result =
                    self.binary(lane, operator.trim_end_matches('='), rhs, Some(&lane.kind))?;
                // A promoted floating result must be checked at each
                // executing integer store. A sample from one turn cannot
                // stand for the accumulator on a later occurrence.
                if sample
                    && matches!((&result.kind, &lane.kind), (Kind::Numeric(from), Kind::Numeric(to))
                        if from.repr.is_float() && to.repr.is_integer())
                {
                    self.flow.may_fail = true;
                    *data = Data::Unknown;
                    return Ok(());
                }
                self.convert(result, &lane.kind, Destination::Compound)?
            };
        }
        Ok(())
    }

    /// Evidence about every possible lane, independent of the population
    /// selected by this turn's filters. A computed yield, annotated pattern
    /// or another binding cannot inherit the generator's literal context.
    pub(super) fn integer_grid(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Name(key) => self
                .locals
                .bindings
                .get(key)
                .is_some_and(|b| b.integer_grid),
            Expr::Matrix(rows, _) => rows.iter().flatten().all(
                |cell| matches!(cell, Expr::Number(n, None, _) if n.is_open_integer_literal()),
            ),
            Expr::Range(..) => expr.open_ordinal_range(),
            Expr::Comprehension {
                target: IterationTarget::Matrix,
                value,
                clauses,
                ..
            } => {
                let Expr::Name(yielded) = value.as_ref() else {
                    return false;
                };
                let mut source = None;
                for clause in clauses {
                    match clause {
                        Clause::Filter(_) => (),
                        Clause::Generator(pattern, input)
                            if source.is_none()
                                && pattern.root.is_none()
                                && pattern.annotations.is_empty()
                                && matches!(pattern.names.as_slice(), [name] if name == yielded) =>
                        {
                            source = Some(input);
                        }
                        _ => return false,
                    }
                }
                source.is_some_and(|input| self.integer_grid(input))
            }
            _ => false,
        }
    }

    /// Only resolved rounding operations establish this fact. Arithmetic
    /// with whole scalar literals preserves it, but a float literal by
    /// itself never supplies an ordinal. Bounds remain a use-site check.
    pub(super) fn rounded_position(&self, expr: &Expr) -> bool {
        fn whole(expr: &Expr) -> bool {
            matches!(expr, Expr::Number(n, None, _) if n.unit().is_none() && n.as_integer().is_some())
        }
        match expr {
            Expr::Name(key) => self.locals.bindings.get(key).is_some_and(|b| b.rounded_position),
            Expr::Call(_, _, _, site) => site.get().is_some_and(|call| {
                matches!(&call.target, instruction::Dispatch::Catalog(op)
                    if matches!(op.binding.name(), "math/floor" | "math/ceil" | "math/trunc" | "math/round"))
            }),
            Expr::Negate(value, _) => self.rounded_position(value),
            Expr::Binary(a, op, b, _) if matches!(op.as_str(), "+" | "-" | "*" | "%") => {
                (self.rounded_position(a) && (whole(b) || self.rounded_position(b)))
                    || (whole(a) && self.rounded_position(b))
            }
            _ => false,
        }
    }

    fn position_input(&mut self, index: &Expr, base: &Kind) -> Result<Value> {
        if let Expr::Range(bounds, terminal, site) = index
            && matches!(base, Kind::Matrix(..))
        {
            return self.range(
                bounds,
                *terminal,
                site,
                index.ordinal_range().as_ref(),
                Some(base),
            );
        }
        // An ordinal context can choose the representation of open
        // operands before integer arithmetic. Preserve typed operands,
        // signed relative positions and the ordinary division policy.
        let open_integer = |arg: &Expr| {
            let literal = match arg {
                Expr::Negate(value, _) => value.as_ref(),
                other => other,
            };
            matches!(literal, Expr::Number(n, None, _) if n.is_open() && n.unit().is_none() && n.as_i64().is_some())
        };
        let ordinal_matrix = || {
            Kind::Matrix(
                Box::new(Kind::Numeric(NumericKind::scalar(Repr::U64))),
                vec![],
            )
        };
        let hint = match index {
            Expr::Binary(a, op, b, _)
                if matches!(op.as_str(), "+" | "-" | "*" | "%")
                    && open_integer(a)
                    && open_integer(b) =>
            {
                Some(Kind::Numeric(NumericKind::scalar(Repr::I64)))
            }
            Expr::Matrix(rows, _) if rows.iter().flatten().all(Expr::open_index_cell) => {
                Some(ordinal_matrix())
            }
            Expr::Name(_) | Expr::Comprehension { .. } if self.integer_grid(index) => {
                // Keep the value representation. Convert only this use,
                // including any activation-dependent number of positions.
                return self.receive(index, Some(&ordinal_matrix()), Destination::Operand);
            }
            _ => index.ordinal_range(),
        };
        self.expr(index, hint.as_ref(), Destination::Operand)
    }

    fn coordinate_offset(&mut self, pair: &Value, source: &Kind) -> Result<Option<usize>> {
        let Kind::Matrix(element, axes) = self.repr(source)? else {
            return Err("expected a coordinate matrix".into());
        };
        let Some([row, column]) = pair.items() else {
            self.flow.may_fail = true;
            return Ok(None);
        };
        let extent = |axis: usize| Kind::Matrix(element.clone(), vec![axes[axis].clone()]);
        let (row, _) = self.axis_ordinal(row, &extent(0))?;
        let (column, _) = self.axis_ordinal(column, &extent(1))?;
        let (Some(row), Some(column), Size::Fixed(rows)) = (row, column, &axes[0]) else {
            self.flow.may_fail = true;
            return Ok(None);
        };
        let rows = usize::try_from(*rows).map_err(|_| "selector extent overflow")?;
        let ordinal = mech_core::selector::coordinate_ordinal(row, column, rows)
            .map_err(|_| "coordinate exceeds the portable index domain")?;
        Ok(Some((ordinal - 1) as usize))
    }

    fn selector_offsets(
        &mut self,
        i: &Value,
        kind: &Kind,
        len: Option<usize>,
    ) -> Result<Option<Vec<usize>>> {
        Ok(if let Some(items) = i.items() {
            let mut known = Some(Vec::with_capacity(items.len()));
            for item in items {
                let offset = if matches!(item.kind, Kind::Tuple(_)) {
                    self.coordinate_offset(item, kind)?
                } else {
                    self.ordinal(item, kind, len, false)?.0
                };
                if let (Some(offset), Some(indices)) = (offset, &mut known) {
                    indices.push(offset);
                } else {
                    known = None;
                }
            }
            known
        } else {
            self.flow.may_fail = true;
            None
        })
    }

    fn mask_offsets(
        &mut self,
        index: &Expr,
        mask: &Value,
        source: &Kind,
    ) -> Result<Option<Vec<usize>>> {
        match (selector_extent(source), selector_extent(&mask.kind)) {
            (Some(n), Some(m)) if n != m => {
                return Err(CheckError::new(
                    "source-semantics/incompatible-selection-kind",
                    "mask length differs from matrix extent",
                ));
            }
            (Some(_), Some(_)) => (),
            _ => self.flow.may_fail = true,
        }
        // A retained initializer cannot fix the population on later turns.
        if self.checking() && !index.constant(self) {
            return Ok(None);
        }
        Ok(mask.items().and_then(|items| {
            let mut positions = Vec::new();
            for (j, item) in items.iter().enumerate() {
                match item.data {
                    Data::Bool(true) => positions.push(j),
                    Data::Bool(false) => (),
                    _ => return None,
                }
            }
            Some(positions)
        }))
    }

    fn index_parts(
        &mut self,
        index: &Expr,
        kind: &Kind,
        len: Option<usize>,
        write: bool,
    ) -> Result<Selection> {
        if let Kind::Map(key, _) = self.repr(kind)? {
            // A key is a comparison operand, never a one-based ordinal.
            // Resolve an open literal next to its peer without retagging
            // an already represented magnitude or extracting a nominal.
            let value = self.expr(index, None, Destination::Operand)?;
            let (key, projection) = match (key.as_ref(), &value.kind, value.number()) {
                (
                    Kind::Numeric(peer) | Kind::QuantityKey(peer),
                    Kind::Numeric(_) | Kind::Any,
                    Some(n),
                ) => {
                    let plan = Number::unknown(peer.clone())
                        .resolve_comparison("==", n)
                        .map_err(|error| {
                            CheckError::new(
                                "source-semantics/incompatible-comparison-kinds",
                                error.to_string(),
                            )
                        })?;
                    let actual = plan.right.kind().ok_or("unresolved map key")?;
                    let projection = if matches!(key.as_ref(), Kind::QuantityKey(_))
                        || actual.unit != peer.unit
                        || actual.repr != peer.repr
                    {
                        CheckedKey::Exact(Box::new(actual.clone()))
                    } else {
                        CheckedKey::Stored
                    };
                    (Value::numeric(plan.right), projection)
                }
                (Kind::Bool | Kind::String, actual, _) if actual == key.as_ref() => {
                    (value, CheckedKey::Stored)
                }
                _ => {
                    return Err(CheckError::new(
                        "source-semantics/incompatible-selection-kind",
                        "incompatible map key",
                    ));
                }
            };
            self.flow.may_fail = true;
            return Ok(Selection::Key(Box::new(key), projection));
        }
        // A free receiver supplies no numeric lane for a selector.
        // Keep the expression's own representation at a dynamic port.
        let i = if kind == &Kind::Dynamic {
            self.expr(index, None, Destination::Operand)?.fixed()?
        } else {
            self.position_input(index, kind)?
        };
        if matches!(kind, Kind::String | Kind::Dynamic) {
            if write {
                return Err("this subscript is not a writable place".into());
            }
            // A dynamic input exposes no static extent. Nor can a byte
            // length establish the grapheme count of a string.
            self.flow.may_fail = true;
            if matches!(i.kind, Kind::Matrix(..)) {
                if !instruction::CheckedSelection::positional_selector(None, Some(&i.kind)) {
                    return Err("expected a positional selector or mask".into());
                }
                return Ok(Selection::Indices {
                    kind: i.kind,
                    range: false,
                    offsets: None,
                });
            }
            let (_, input) = self.axis_ordinal(&i, kind)?;
            if !instruction::CheckedSelection::positional_selector(Some(&input), None) {
                return Err("expected a positional selector".into());
            }
            return Ok(Selection::Scalar(None, input));
        }
        if let Kind::Matrix(element, axes) = &i.kind {
            let source = self.repr(kind)?;
            if **element == Kind::Bool && matches!(&source,Kind::Matrix(elem,_) if !elem.affine()) {
                let offsets = self.mask_offsets(index, &i, source)?;
                return Ok(Selection::Indices {
                    kind: i.kind,
                    range: false,
                    offsets,
                });
            }
            if !matches!(source, Kind::Matrix(elem, shape) if !elem.affine()
                && instruction::CheckedSelection::gather_cell(shape, element, axes))
            {
                return Err(CheckError::new(
                    "source-semantics/incompatible-selection-kind",
                    "gather requires integer selectors or coordinate pairs and copyable matrix elements",
                ));
            }
            let offsets = self.selector_offsets(&i, kind, len)?;
            return Ok(Selection::Indices {
                range: index.linear_selector(write, axes),
                kind: i.kind,
                offsets,
            });
        }
        if self.module.open_document
            && instruction::CheckedSelection::live_position(kind, index, &i.kind, write)
            && let Expr::Name(name) = index
            && self
                .locals
                .bindings
                .get(name)
                .is_some_and(|b| b.input_parameter)
        {
            let (ordinal, selector) = self.axis_ordinal(&i, kind)?;
            return Ok(Selection::Scalar(ordinal, selector));
        }
        let address = write && matches!(self.repr(kind)?, Kind::Matrix(..));
        let i = if !write
            && matches!(self.repr(kind)?, Kind::Matrix(..))
            && matches!(&i.kind, Kind::Numeric(k) if k.unit.is_scalar() && matches!(k.repr, Repr::F32 | Repr::F64))
            && self.rounded_position(index)
        {
            self.convert_from(
                i,
                &Kind::Numeric(NumericKind::scalar(Repr::I64)),
                Destination::Operand,
                Some(index),
            )?
        } else {
            i
        };
        let (ordinal, selector) = self.ordinal(&i, kind, len, address)?;
        if self.checking() && matches!(self.repr(kind)?, Kind::Tuple(_)) && !index.constant(self) {
            // The current value of mutable state cannot select a permanent
            // member kind. A homogeneous tuple still admits a live ordinal.
            self.flow.may_fail = true;
            return Ok(Selection::Scalar(None, selector));
        }
        Ok(Selection::Scalar(ordinal, selector))
    }

    fn ordinal(
        &mut self,
        i: &Value,
        kind: &Kind,
        len: Option<usize>,
        address: bool,
    ) -> Result<(Option<usize>, Kind)> {
        // A permutation supplies Index storage. Bounds still depend on
        // the selected collection and must be checked at the use.
        if i.kind == Kind::Index {
            self.flow.may_fail = true;
            return Ok((None, Kind::Index));
        }
        if matches!(i.kind, Kind::Nominal { .. }) {
            return Err("a nominal value is not an integer selector".into());
        }
        let n = i.number().ok_or_else(|| {
            CheckError::new(
                "source-semantics/incompatible-selection-kind",
                "expected an integer selector",
            )
        })?;
        // Only open literals receive an ordinal context. A live signed
        // operand must reach the selector with its original representation.
        let hint = if n.as_i64().is_some_and(|v| v < 0) {
            Repr::I64
        } else {
            Repr::U64
        };
        let n = n.resolve(Some(&NumericKind::scalar(hint)))?;
        let Some(k) = n
            .kind()
            .filter(|k| k.repr.is_integer() && k.unit.is_scalar())
        else {
            return Err("expected an integer selector".into());
        };
        let selector = Kind::Numeric(NumericKind::scalar(k.repr));
        if !n.is_known() {
            self.flow.may_fail = true;
            return Ok((None, selector));
        }
        // A scalar store has no result shape or member kind to infer
        // from its position. Bounds failure belongs to the executing
        // address, in order with the preceding candidate edits.
        if (address || matches!(kind, Kind::String | Kind::Dynamic))
            && self.checking()
            && let Some(i) = n.as_i64()
            && i.unsigned_abs() <= mech_core::PORTABLE_SELECTOR_INDEX_MAX
            && (i == 0
                || selector_extent(self.repr(kind)?)
                    .is_some_and(|extent| i.unsigned_abs() > extent))
        {
            self.flow.may_fail = true;
            return Ok((None, selector));
        }
        let i = n
            .as_i64()
            .filter(|i| (1..=mech_core::PORTABLE_SELECTOR_INDEX_MAX).contains(&i.unsigned_abs()))
            .ok_or("selector outside 1..=u32::MAX in magnitude")?;
        Ok((self.ordinal_offset(i, kind, len)?, selector))
    }

    fn ordinal_offset(&mut self, i: i64, kind: &Kind, len: Option<usize>) -> Result<Option<usize>> {
        let extent = selector_extent(self.repr(kind)?);
        self.flow.may_fail |= extent.is_none();
        let Some(len) = extent.or_else(|| len.map(|n| n as u64)) else {
            // The final position of a negative selector depends on this
            // turn's extent. Never treat its magnitude as a forward offset.
            return Ok((i > 0).then(|| (i - 1) as usize));
        };
        let upper = usize::try_from(len).map_err(|_| "selector extent overflow")?;
        let offset = mech_core::relative_positional_index(i, upper)
            .map_err(|_| format!("index {i} is out of bounds"))?;
        Ok(Some(offset))
    }

    pub fn element(&self, value: &Value, index: Option<usize>) -> Result<Value> {
        let k = element_kind(self.repr(&value.kind)?, index)?;
        if let (Some(i), Some(xs)) = (index, value.items()) {
            return xs.get(i).cloned().ok_or("index out of bounds".into());
        }
        Ok(Value::unknown(&k))
    }

    #[cfg(test)]
    pub(super) fn store_pairs(&mut self, source: &Value, target: &Kind) -> Result<Value> {
        let Kind::Map(key, value) = target else {
            return Err("missing map destination".into());
        };
        let mut keys = Vec::new();
        let mut values = Vec::new();
        for pair in source.items().ok_or("missing matrix of pairs")? {
            let Some([a, b]) = pair.items() else {
                return Err("expected key-value pair".into());
            };
            keys.push(self.convert(a.clone(), key, Destination::Initializer)?);
            values.push(self.convert(b.clone(), value, Destination::Initializer)?);
        }
        distinct(&mut keys, key)?;
        if keys.len() != values.len() {
            return Err("duplicate key".into());
        }
        keys.extend(values);
        Ok(Value {
            kind: target.clone(),
            data: Data::Items(keys),
        })
    }

    pub fn convert_aggregate(
        &mut self,
        mut v: Value,
        target: &Kind,
        site: Destination,
    ) -> Result<Value> {
        let mut result = target.clone();
        match (&v.kind, target) {
            (Kind::Matrix(a, _), Kind::Set(b)) if a == b && !a.affine() => {
                v.data = match v.items() {
                    Some(xs) => set_data(xs.to_vec(), b)?,
                    None => Data::Unknown,
                };
            }
            (Kind::Table(_, _), Kind::Table(columns, rows)) => {
                return self.convert_table(v, columns, rows, site);
            }
            (Kind::Matrix(a, axes), Kind::Matrix(b, expected)) => {
                if !expected.is_empty()
                    && !axes.is_empty()
                    && (axes.len() != expected.len()
                        || axes
                            .iter()
                            .zip(expected)
                            .any(|(i, j)| matches!((i,j),(Size::Fixed(n),Size::Fixed(m)) if n!=m)))
                {
                    let message = format!("shape mismatch, expected {expected:?}, found {axes:?}");
                    return Err(if site == Destination::Initializer {
                        CheckError::new("source-semantics/incompatible-definition-kind", message)
                    } else {
                        message.into()
                    });
                }
                // An unranked input is a live shape, not a scalar. A fixed
                // destination must be checked again against the actual axes
                // on the executed path, just as for a fresh filter width.
                self.flow.may_fail |= !expected.is_empty() && axes != expected;
                if **b == Kind::String
                    && matches!(**a, Kind::Numeric(_) | Kind::Bool)
                    && site == Destination::Initializer
                {
                    // Use the same checked store for a live lane and a
                    // materialized sample. Projecting its declared type
                    // first excludes nominal payloads and dimensional values.
                    let plan = mech_core::plan_checked_store(
                        &catalog::declared_type(a)?,
                        &catalog::declared_type(b)?,
                    )
                    .map_err(|e| e.to_string())?;
                    v.data = if let Some(items) = v.items() {
                        Data::Items(
                            items
                                .iter()
                                .map(|item| {
                                    let data = match &item.data {
                                        Data::Bool(value) => {
                                            mech_core::ValueDataDraft::Bool(*value)
                                        }
                                        Data::Number(n) if n.is_known() => {
                                            crate::numeric_storage::data(n)
                                                .ok_or("invalid numeric lane")?
                                        }
                                        _ => return Ok(Value::unknown(b)),
                                    };
                                    let mech_core::ValueDataDraft::String(text) =
                                        mech_core::execute_conversion_draft(data, &plan.step)
                                            .map_err(|e| e.to_string())?
                                    else {
                                        return Err("invalid string store".into());
                                    };
                                    Ok(Value::string(text))
                                })
                                .collect::<Result<_>>()?,
                        )
                    } else {
                        Data::Unknown
                    };
                } else if a != b {
                    // Never change the kind of a shared backing allocation.
                    // A conversion is an independent, checked result.
                    let owned = match v.data {
                        Data::Items(xs) => Some(xs),
                        Data::SharedMatrix(xs) => Some(Arc::unwrap_or_clone(xs)),
                        _ => None,
                    };
                    if let Some(xs) = owned {
                        let converted = xs
                            .into_iter()
                            .map(|x| self.convert(x, b, site))
                            .collect::<Result<_>>()?;
                        v.data = Data::Items(converted);
                    } else {
                        if !b.accepts(a) {
                            self.convert(Value::unknown(a), b, site)?;
                        }
                        v.data = Data::Unknown;
                    }
                }
                if !axes.is_empty() {
                    result = Kind::Matrix(b.clone(), axes.clone());
                }
            }
            (Kind::Tuple(fields), Kind::Tuple(expected)) if fields.len() == expected.len() => {
                // A converted member can retain producer axes under an open
                // destination. Keep those axes in the tuple seen by the
                // receiver, whether or not we have a materialized sample.
                let converted = if let Data::Items(xs) = &mut v.data {
                    *xs = xs
                        .drain(..)
                        .zip(expected)
                        .map(|(x, k)| self.convert(x, k, site))
                        .collect::<Result<_>>()?;
                    xs.iter().map(|x| x.kind.clone()).collect()
                } else {
                    fields
                        .iter()
                        .zip(expected)
                        .map(|(source, destination)| {
                            self.convert(Value::unknown(source), destination, site)
                                .map(|x| x.kind)
                        })
                        .collect::<Result<_>>()?
                };
                result = Kind::Tuple(converted);
            }
            _ if target.accepts(&v.kind) => (),
            _ => {
                return Err(format!(
                    "incompatible aggregate, {}",
                    self.module.kind_mismatch(target, &v.kind)
                )
                .into());
            }
        }
        v.kind = result;
        Ok(v)
    }

    pub(super) fn member(
        &mut self,
        e: &Expr,
        k: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        self.store_member(e, k, site, None)
    }

    fn store_member<'e>(
        &mut self,
        e: &'e Expr,
        k: Option<&Kind>,
        site: Destination,
        parts: Option<&mut Parts<'e>>,
    ) -> Result<Value> {
        if matches!(e, Expr::Tuple(_) | Expr::Record(_))
            && let Some(parts) = parts
        {
            let nested = self.product(e, k, site, parts)?;
            return self.finish_receiver(e, nested, k, site);
        }
        let v = self.receive(e, k, site)?;
        self.transfer_member(e, v, parts)
    }

    fn transfer_member<'e>(
        &mut self,
        e: &'e Expr,
        v: Value,
        parts: Option<&mut Parts<'e>>,
    ) -> Result<Value> {
        if matches!(v.kind, Kind::Context(_)) {
            return Err("context cannot be stored in an aggregate".into());
        }
        if v.kind.affine()
            && let Some(parts) = parts
            && parts.claim(e).map_err(|err| e.diagnostic(err))?
        {
            return Ok(v);
        }
        self.transfer(e, &v, "aggregate")?;
        Ok(v)
    }

    fn product<'e>(
        &mut self,
        expr: &'e Expr,
        hint: Option<&Kind>,
        site: Destination,
        parts: &mut Parts<'e>,
    ) -> Result<Value> {
        let hint = match hint {
            Some(Kind::Option(payload)) => Some(payload.as_ref()),
            other => other,
        };
        let mut member = |e: &'e Expr, k: Option<&Kind>| self.store_member(e, k, site, Some(parts));
        let mut items = Vec::new();
        let kind = match expr {
            Expr::Tuple(entries) => {
                for (i, entry) in entries.iter().enumerate() {
                    let k = match hint {
                        Some(Kind::Tuple(fields)) => fields.get(i),
                        _ => None,
                    };
                    items.push(member(entry, k).map_err(|error| {
                        error.member("source-semantics/incompatible-tuple-item-kind")
                    })?);
                }
                Kind::Tuple(items.iter().map(|v| v.kind.clone()).collect())
            }
            Expr::Record(entries) => {
                let mut fields = vec![];
                for (name, annotation, e) in entries {
                    let k = annotation.as_ref().or_else(|| match hint {
                        Some(Kind::Record(fields)) => {
                            fields.iter().find(|f| f.0 == *name).map(|f| &f.1)
                        }
                        _ => None,
                    });
                    let v = member(e, k).map_err(|error| {
                        error.member("source-semantics/incompatible-record-field-kind")
                    })?;
                    fields.push((name.clone(), v.kind.clone()));
                    items.push(v);
                }
                Kind::Record(fields)
            }
            _ => unreachable!(),
        };
        Ok(Value {
            kind,
            data: Data::Items(items),
        })
    }

    // A literal can take its representation from the destination cell.
    // A computed yield must finish its own arithmetic before conversion.
    fn yield_receiver<'a>(
        target: &IterationTarget,
        value: &Expr,
        hint: Option<&'a Kind>,
    ) -> Result<Option<&'a Kind>> {
        let receiver = match hint {
            Some(Kind::Option(inner)) => Some(inner.as_ref()),
            other => other,
        };
        let cell = match (target, receiver) {
            (IterationTarget::Matrix, Some(Kind::Matrix(cell, _)))
            | (IterationTarget::Set, Some(Kind::Set(cell) | Kind::ExactSet(cell, _))) => cell.as_ref(),
            _ => return Ok(None),
        };
        Ok((matches!(cell, Kind::Numeric(_))
            && value.numeric_literal()?.is_some_and(|n| n.number.is_open()))
        .then_some(cell))
    }

    fn map_receivers<'a>(
        hint: Option<&'a Kind>,
        count_kind: &'a Kind,
        unsigned_counts: bool,
    ) -> (Option<&'a Kind>, Option<&'a Kind>) {
        match hint {
            Some(Kind::Map(k, v)) => (
                (!matches!(k.as_ref(), Kind::QuantityKey(_))).then_some(k.as_ref()),
                Some(v.as_ref()),
            ),
            _ => (None, unsigned_counts.then_some(count_kind)),
        }
    }

    /// An absent cell contributes no effects or type constraint of its
    /// own. Resolve it after visiting each real operand once in source
    /// order, before reordering cells or checking the set key domain.
    fn resolve_absences<'e>(
        &mut self,
        cells: impl Iterator<Item = &'e Expr> + Clone,
        values: &mut [Value],
        blocks: bool,
        site: Destination,
    ) -> Result<()> {
        let peer = cells.clone().zip(values.iter()).find_map(|(expr, value)| {
            if matches!(expr, Expr::Empty(_, None)) {
                return None;
            }
            let element = match &value.kind {
                Kind::Matrix(k, _) if blocks => k.as_ref(),
                k => k,
            };
            Some(match element {
                Kind::Option(_) => element.clone(),
                _ => Kind::Option(Box::new(element.clone())),
            })
        });
        for (expr, value) in cells.zip(values.iter_mut()) {
            if matches!(expr, Expr::Empty(_, None)) {
                *value = self.receive(expr, peer.as_ref(), site)?;
            } else if !blocks {
                let raw = std::mem::replace(value, Value::unknown(&Kind::Any));
                *value = self.finish_receiver(expr, raw, peer.as_ref(), site)?;
            }
        }
        Ok(())
    }

    fn key_domain(&self, keys: &[Value], site: &instruction::Site<CheckedKeys>) -> Result<Kind> {
        // Ordinary homogeneous keys stay in their declared storage. Where
        // there is no common store, require the same numeric compatibility
        // as equality and retain each operand's scale. No element supplies
        // a rounding destination for a sibling.
        let plan = if let Some(Value {
            kind: Kind::Numeric(first),
            ..
        }) = keys.first()
            && keys.iter().any(|x| {
                matches!(&x.kind, Kind::Numeric(n)
                if first.unit != n.unit || first.repr != n.repr)
            }) {
            let mut peer = first.clone();
            let mut inputs = Vec::with_capacity(keys.len());
            for x in keys {
                let Kind::Numeric(k) = &x.kind else {
                    return Err("incompatible collection element kinds".into());
                };
                peer.repr = peer.comparison_repr(k).map_err(|error| {
                    CheckError::new(
                        "source-semantics/incompatible-comparison-kinds",
                        error.to_string(),
                    )
                })?;
                inputs.push(CheckedKey::Exact(Box::new(k.clone())));
            }
            CheckedKeys {
                domain: Kind::QuantityKey(NumericKind::new(peer.repr, peer.unit.reference())?),
                inputs,
                empty_schema: None,
            }
        } else {
            CheckedKeys {
                domain: common(keys)?,
                inputs: vec![CheckedKey::Stored; keys.len()],
                empty_schema: None,
            }
        };
        let domain = plan.domain.clone();
        if self.recording && self.checking() {
            site.get_or_init(|| Box::new(plan));
        }
        Ok(domain)
    }

    /// The source order and ownership of each argument were checked by
    /// member(). Specialize the same variadic declaration as the document
    /// assembler, without visiting the source expressions a second time.
    fn join_blocks(
        &mut self,
        operator: catalog::CatalogOperator,
        values: &[Value],
        syntax: Option<&mech_syntax::document::SyntaxNode>,
    ) -> Result<CheckedCall> {
        let call = self.operator_call(operator, values, syntax)?;
        if !matches!(*call.signature.result, Kind::Matrix(..)) {
            return Err("matrix assembly requires a matrix result".into());
        }
        Ok(call)
    }

    /// Operands have already been visited. Resolve a pure operator using
    /// the same declaration, conversion and invocation records as a call.
    pub(super) fn operator_call(
        &mut self,
        operator: catalog::CatalogOperator,
        values: &[Value],
        syntax: Option<&mech_syntax::document::SyntaxNode>,
    ) -> Result<CheckedCall> {
        let name = catalog::operator_name(operator, values.iter().map(Value::kind));
        let binding =
            catalog::CatalogBinding::operator(name, self.module.catalog.distribution.as_deref())?;
        let (signature, selected) = self
            .module
            .select_call(binding, values, None, syntax)
            .map_err(|error| error.operator(Some(operator)))?;
        if values.iter().any(|v| v.kind.affine()) {
            return Err(format!("{name} requires copyable operands").into());
        }
        for (value, param) in values.iter().zip(&signature.inputs) {
            self.convert(
                Value::unknown(&value.kind),
                &param.kind,
                Destination::Initializer,
            )?;
        }
        self.flow.may_fail = true;
        Ok(CheckedCall {
            temporal: Default::default(),
            order: Default::default(),
            target: Dispatch::Catalog(selected),
            collection_lift: None,
            functions: vec![None; values.len()],
            summary: Summary::local(&signature, true)?,
            observations: Box::new([]),
            signature,
            inputs: values.iter().map(|v| v.kind.clone()).collect(),
            conversions: vec![Destination::Initializer; values.len()],
            sizes: Default::default(),
        })
    }

    pub fn aggregate(&mut self, e: &Expr, hint: Option<&Kind>, site: Destination) -> Result<Value> {
        let mut items = vec![];
        let kind = match e {
            Expr::Table {
                columns,
                rows,
                checked,
            } => return self.table(columns, rows, checked, hint),
            Expr::Matrix(rows, checked) => {
                let columns = rows.first().map_or(0, Vec::len);
                let element = match hint {
                    // A kind binder learns its argument from the actual cells.
                    // Applying an unresolved parameter as a storage destination
                    // would lose their representation before specialization.
                    Some(Kind::Matrix(k, _)) if !k.has_parameters() => Some(k.as_ref()),
                    _ => None,
                };
                // Retain evaluation order until the cell kinds tell us
                // whether this is a scalar grid or a block concatenation.
                let mut blocks = false;
                let mut pending = false;
                for row in rows {
                    for e in row {
                        if element.is_none() && matches!(e, Expr::Empty(_, None)) {
                            pending = true;
                            items.push(Value::unknown(&Kind::Any));
                            continue;
                        }
                        let context = if matches!(e, Expr::Matrix(..))
                            && matches!(element, Some(Kind::Option(_)))
                        {
                            hint
                        } else {
                            element
                        };
                        let raw = self.expr(e, context, site)?;
                        let block = matches!(raw.kind, Kind::Matrix(..))
                            && !matches!(element, Some(Kind::Matrix(..)));
                        // Scalar cells inherit the lane destination. A block
                        // contributes its own axes and lanes to the join,
                        // whose complete result reaches the receiver.
                        let target = if block { None } else { element };
                        let cell = self
                            .finish_receiver(e, raw, target, site)
                            .map_err(|error| {
                                error.member("source-semantics/incompatible-matrix-element-kind")
                            })?;
                        blocks |= block;
                        items.push(self.transfer_member(e, cell, None)?);
                    }
                }
                if pending {
                    self.resolve_absences(rows.iter().flatten(), &mut items, blocks, site)?;
                }
                if blocks {
                    use catalog::CatalogOperator::{Horizontal, Vertical};
                    let syntax = checked.source.as_ref();
                    // Optionality is shared by the entire output, even a
                    // row without an absent cell. Lift each operand for
                    // overload selection but keep its actual storage in
                    // the checked call for the conversion at emission.
                    let optional = items.iter().any(|v| match &v.kind {
                        Kind::Matrix(k, _) => matches!(**k, Kind::Option(_)),
                        k => matches!(k, Kind::Option(_)),
                    });
                    let mut joins = Vec::with_capacity(rows.len());
                    let mut outputs = Vec::with_capacity(rows.len());
                    let mut start = 0;
                    for row in rows {
                        let end = start + row.len();
                        let inputs = &items[start..end];
                        let join = if optional {
                            let lift = |k: &Kind| match k {
                                Kind::Option(_) => k.clone(),
                                _ => Kind::Option(Box::new(k.clone())),
                            };
                            let lifted = inputs
                                .iter()
                                .map(|v| {
                                    Value::unknown(&match &v.kind {
                                        Kind::Matrix(k, axes) => {
                                            Kind::Matrix(Box::new(lift(k)), axes.clone())
                                        }
                                        k => lift(k),
                                    })
                                })
                                .collect::<Vec<_>>();
                            let mut join = self.join_blocks(Horizontal, &lifted, syntax)?;
                            join.inputs = inputs.iter().map(|v| v.kind.clone()).collect();
                            join
                        } else {
                            self.join_blocks(Horizontal, inputs, syntax)?
                        };
                        outputs.push(Value::unknown(&join.signature.result));
                        joins.push(join);
                        start = end;
                    }
                    let stack = (outputs.len() > 1)
                        .then(|| self.join_blocks(Vertical, &outputs, syntax))
                        .transpose()?
                        .map(Box::new);
                    let result = stack.as_deref().unwrap_or(&joins[0]);
                    // A concatenation of independent input axes retains
                    // its sum. A closed return cannot bind the summands
                    // backwards. Constant sums are normalized by the solver.
                    if site == Destination::Return
                        && let Some(Kind::Matrix(_, axes)) = hint
                        && let Dispatch::Catalog(call) = &result.target
                        && let mech_core::KindExpr::Matrix { dimensions, .. } =
                            call.overload.outputs[0].kind()
                        && dimensions.iter().zip(axes).any(|(actual, required)| {
                            matches!(actual, mech_core::DimensionExpr::Add(_))
                                && matches!(required, Size::Fixed(_))
                        })
                    {
                        return Err(super::CheckError::new(
                            "source-semantics/shape-mismatch",
                            "computed matrix extent does not prove a fixed result",
                        ));
                    }
                    let value = Value::unknown(&result.signature.result);
                    if self.recording && self.checking() {
                        checked.get_or_init(|| {
                            Box::new(CheckedAssembly::Blocks { rows: joins, stack })
                        });
                    }
                    return Ok(value);
                }
                if rows.iter().any(|row| row.len() != columns) {
                    return Err("ragged matrix".into());
                }
                if self.recording && self.checking() {
                    checked.get_or_init(|| Box::new(CheckedAssembly::Cells));
                }
                // Scalar storage and selectors are column-major.
                if rows.len() > 1 && columns > 1 {
                    let source = std::mem::take(&mut items);
                    items
                        .try_reserve_exact(source.len())
                        .map_err(|_| "matrix allocation failed")?;
                    items.resize_with(source.len(), || Value::unknown(&Kind::Any));
                    for (i, cell) in source.into_iter().enumerate() {
                        let offset = crate::artifact::collection_offset(rows.len(), columns, i)
                            .ok_or("invalid matrix extent")?;
                        items[offset] = cell;
                    }
                }
                let k = element.cloned().unwrap_or(common(&items)?);
                Kind::Matrix(
                    Box::new(k),
                    vec![
                        Size::Fixed(rows.len().max(1) as u64),
                        Size::Fixed(columns as u64),
                    ],
                )
            }
            Expr::Record(_) | Expr::Tuple(_) => {
                let mut parts = Parts::default();
                let result = self.product(e, hint, site, &mut parts)?;
                // A nested call may have consumed a pending root. Commit
                // exactly once per root and recheck liveness at this boundary.
                for name in parts.fields.keys() {
                    self.transfer_root(name, "aggregate")?;
                }
                return Ok(result);
            }
            Expr::Set(entries, checked) => {
                let hint = match hint {
                    Some(Kind::Option(inner)) => Some(inner.as_ref()),
                    other => other,
                };
                if entries.is_empty() {
                    let syntax = checked.source.as_ref().ok_or("missing empty set site")?;
                    let Some(Kind::Set(element)) = hint else {
                        return Err(crate::source_semantics::unresolved_empty_set(syntax).into());
                    };
                    let schema =
                        crate::source_semantics::checked_empty_set_schema(element, syntax)?;
                    if self.recording && self.checking() {
                        let plan = Box::new(CheckedKeys {
                            domain: *element.clone(),
                            inputs: Vec::new(),
                            empty_schema: Some(Box::new(schema)),
                        });
                        if let Err(other) = checked.set(plan)
                            && checked.get() != Some(&other)
                        {
                            return Err("conflicting empty set element kinds".into());
                        }
                    }
                    return Ok(Value {
                        data: Data::Items(Vec::new()),
                        kind: Kind::Set(element.clone()),
                    });
                }
                let destination = match hint {
                    Some(Kind::Set(element))
                        if !matches!(element.as_ref(), Kind::QuantityKey(_)) =>
                    {
                        Some(element.as_ref())
                    }
                    _ => None,
                };
                let mut pending = false;
                for e in entries {
                    if destination.is_none() && matches!(e, Expr::Empty(_, None)) {
                        pending = true;
                        items.push(Value::unknown(&Kind::Any));
                    } else {
                        items.push(self.member(e, destination, site)?);
                    }
                }
                if pending {
                    self.resolve_absences(entries.iter(), &mut items, false, site)?;
                }
                let element = self.key_domain(&items, checked)?;
                return Ok(Value {
                    data: set_data(items, &element)?,
                    kind: Kind::Set(Box::new(element)),
                });
            }
            Expr::Map {
                entries,
                checked,
                unsigned_counts,
            } => {
                if entries.is_empty() {
                    let syntax = checked.source.as_ref().ok_or("missing empty map site")?;
                    let schema = crate::source_semantics::checked_empty_map_schema(hint, syntax)?;
                    let Some(kind @ Kind::Map(domain, _)) = hint else {
                        return Err("expected a checked map destination".into());
                    };
                    if self.recording && self.checking() {
                        let plan = Box::new(CheckedKeys {
                            domain: *domain.clone(),
                            inputs: Vec::new(),
                            empty_schema: Some(Box::new(schema)),
                        });
                        if let Err(other) = checked.set(plan)
                            && checked.get() != Some(&other)
                        {
                            return Err("conflicting empty map kinds".into());
                        }
                    }
                    return Ok(Value {
                        kind: kind.clone(),
                        data: Data::Items(Vec::new()),
                    });
                }
                let count_kind = Kind::Numeric(NumericKind::scalar(Repr::U64));
                let (key_kind, value_kind) =
                    Self::map_receivers(hint, &count_kind, *unsigned_counts);
                let mut values = vec![];
                for (key, value) in entries {
                    let key = self.member(key, key_kind, site)?;
                    if key.kind.affine() {
                        return Err("map keys must be copyable".into());
                    }
                    items.push(key);
                    values.push(self.member(value, value_kind, site)?);
                }
                let domain = self.key_domain(&items, checked)?;
                distinct(&mut items, &domain)?;
                if items.len() != values.len() {
                    return Err("duplicate key".into());
                }
                self.flow.may_fail |= !items.iter().all(Value::materialized);
                let kind =
                    Kind::Map(
                        Box::new(domain),
                        Box::new(common(&values).map_err(|e| {
                            e.receiver("source-semantics/incompatible-map-value-kind")
                        })?),
                    );
                items.extend(values);
                kind
            }
            _ => unreachable!(),
        };
        Ok(Value {
            kind,
            data: Data::Items(items),
        })
    }

    // An unconstrained host collection may obtain its element schema from
    // a comparison, including through immutable, unannotated local aliases.
    // Follow only prior definitions in this qualifier order. Rebinding stops
    // propagation and an explicit Dynamic port never enters the inference.
    fn generator_peers(steps: &[&Clause]) -> BTreeMap<usize, Kind> {
        let mut origins = BTreeMap::<&str, usize>::new();
        let mut peers = BTreeMap::new();
        for (index, step) in steps.iter().enumerate() {
            match step {
                Clause::Generator(pattern, _) => {
                    if let [name] = pattern.names.as_slice()
                        && pattern.annotations.is_empty()
                    {
                        origins.entry(name).or_insert(index);
                    }
                }
                Clause::Define(statement) => {
                    if let Form::Define {
                        name,
                        annotation,
                        value,
                        ..
                    } = &statement.form
                    {
                        let origin = match value {
                            Expr::Name(source) if annotation.is_none() => {
                                origins.get(source.as_str()).copied()
                            }
                            _ => None,
                        };
                        origins.remove(name.as_str());
                        if let Some(origin) = origin {
                            origins.insert(name, origin);
                        }
                    }
                }
                Clause::Filter(Expr::Binary(x, op, y, _))
                    if CheckedOperation::comparison(op).is_some() =>
                {
                    for (binding, peer) in [(x, y), (y, x)] {
                        if let Expr::Name(name) = binding.as_ref()
                            && let Some(origin) = origins.get(name.as_str())
                            && let Ok(Some(literal)) = peer.numeric_literal()
                            && literal.optional.is_none()
                            && let Ok(number) = literal.number.resolved_kind(None)
                            && number.unit.is_scalar()
                            && number.repr.builtin().is_some()
                        {
                            peers
                                .entry(*origin)
                                .or_insert_with(|| Kind::Numeric(NumericKind::scalar(number.repr)));
                        }
                    }
                }
                _ => {}
            }
        }
        peers
    }

    pub(super) fn comprehension(&mut self, e: &Expr, hint: Option<&Kind>) -> Result<Value> {
        let Expr::Comprehension {
            target,
            checked: site,
            value,
            clauses,
        } = e
        else {
            unreachable!()
        };
        use mech_syntax::document::{AstNode, ComprehensionQualifierSyntax};
        let qualifiers;
        let order = if let Some(plan) = site.get() {
            qualifiers = Vec::new();
            plan.order.clone()
        } else {
            let node = site.source.as_ref().ok_or("missing comprehension source")?;
            qualifiers = node
                .children()
                .filter_map(ComprehensionQualifierSyntax::cast)
                .collect::<Vec<_>>();
            if qualifiers.len() != clauses.len() {
                return Err("inconsistent comprehension syntax".into());
            }
            crate::source_semantics::qualifier_order(&qualifiers, |name| {
                self.locals.bindings.contains_key(name)
                    || self.captures.contains_key(name)
                    || self.module.symbols.contains_key(name)
            })?
        };
        let steps = order
            .indices
            .iter()
            .map(|&index| clauses.get(index).ok_or("missing qualifier"))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let filtered = steps.iter().any(|q| matches!(q, Clause::Filter(_)));
        let range_hint =
            |frame: &Frame, index: usize, pattern: &GeneratorPattern, source: &Expr| {
                if !source.open_ordinal_range() {
                    return None;
                }
                if let Expr::Range(_, _, range) = source
                    && let Some(checked) = range.get()
                {
                    return Some(checked.result.clone());
                }
                let following = order.indices[index + 1..]
                    .iter()
                    .map_while(|&i| qualifiers.get(i));
                let unsigned = |kind: &Kind| {
                    matches!(kind, Kind::Numeric(n)
                if n.repr == Repr::U64 && n.unit.is_scalar())
                };
                let context = crate::source_semantics::unsigned_range_filter(
                    &pattern.syntax,
                    following,
                    |name| !pattern.names.iter().any(|n| n == name),
                    |_| pattern.root.as_ref().is_some_and(unsigned),
                    |name, factor| {
                        use mech_syntax::document::MemberSuffixSyntax;
                        let Some(peer) = frame
                            .locals
                            .bindings
                            .get(name)
                            .map(|b| &b.value)
                            .or_else(|| frame.captures.get(name).and_then(Option::as_ref))
                            .or_else(|| frame.module.constants.get(name))
                        else {
                            return false;
                        };
                        let mut suffixes = factor.member_suffixes();
                        let Some(suffix) = suffixes.next() else {
                            return unsigned(peer.kind());
                        };
                        let MemberSuffixSyntax::Member(member) = suffix else {
                            return false;
                        };
                        if member.arguments().is_some() || suffixes.next().is_some() {
                            return false;
                        }
                        let Some(name) = member
                            .name()
                            .and_then(|id| syntax::retained::text(id.syntax()).ok())
                        else {
                            return false;
                        };
                        frame
                            .catalog_member(peer, &name, member.syntax(), None)
                            .ok()
                            .flatten()
                            .is_some_and(|(_, selected)| {
                                selected.unary_result()
                                    == Some(&mech_core::BuiltinScalarKind::U64.kind_expr())
                            })
                    },
                );
                source.ordinal_range().filter(|_| context == Some(true))
            };
        // A leading generator runs in its caller. Its range can
        // materialize during constant evaluation or an oracle turn
        // even when the symbolic body cannot know its length.
        let mut leading = if let Some(Clause::Generator(pattern, source)) = steps.first() {
            let outer = std::mem::take(&mut self.flow);
            let value =
                self.generator_source(source, range_hint(self, 0, pattern, source).as_ref());
            let flow = std::mem::replace(&mut self.flow, outer);
            Some((value?, flow))
        } else {
            None
        };
        let peers = if self.module.open_document
            && matches!(&leading, Some((v, _)) if v.kind == Kind::Dynamic)
        {
            Self::generator_peers(&steps)
        } else {
            BTreeMap::new()
        };
        let mut sources = Vec::new();
        let mut first = None;
        // A symbolic evaluation checks all paths, including an empty
        // source. Lend it the enclosing scope instead of copying every
        // unrelated row, and reject transfers of any outer owner.
        let mut scope = BindingScope::default();
        let mut body = Frame::new(self.module, self.depth);
        // While checking a use inside the loop an element may vary
        // between iterations. Substitute its collection dependencies
        // only at the yield, using the ordinary formal substitution.
        body.activation.clone_from(&self.activation);
        body.formals = self.formals.clone();
        let mut arguments: Vec<_> = (0..body.formals.len()).map(Signal::formal).collect();
        let mut control = Signal::constant();
        let mut yielded = Signal::default();
        body.enclosing_machine = self.enclosing_machine;
        body.recording = self.recording;
        body.reads = self.reads.take();
        body.locals = std::mem::take(&mut self.locals);
        let outer_last = body.locals.last.take();
        body.captures = std::mem::take(&mut self.captures);
        body.active = self.active.clone();
        body.size_axes = self.size_axes.clone();
        body.facts = self.facts.clone();
        let mut bound = Vec::new();
        let checked = (|| {
            let mut level = 0;
            for (index, step) in steps.iter().enumerate() {
                match step {
                    Clause::Filter(test) => {
                        body.receive(test, Some(&Kind::Bool), Destination::Operand)?;
                        control.select(&body.signal(test).substitute(&arguments));
                    }
                    Clause::Define(stmt) => {
                        let Form::Define {
                            name,
                            mutable: false,
                            ..
                        } = &stmt.form
                        else {
                            return Err("expected an immutable collection binding".into());
                        };
                        body.qualifier_statement(stmt, &mut scope)?;
                        bound.push(name.as_str());
                    }
                    Clause::Generator(pattern, source) => {
                        let collection = if let Some((leading, flow)) = leading.take() {
                            body.flow = flow;
                            leading
                        } else {
                            let hint = range_hint(&body, index, pattern, source);
                            body.generator_source(source, hint.as_ref())?
                        };
                        let conversion = pattern.conversion(&collection.kind)?;
                        let item = if let Some(cast) = &conversion {
                            Value::unknown(element_kind(&cast.result, None)?.as_ref())
                        } else {
                            body.element(&collection, None)?
                        };
                        // A source runs once per enclosing item. Mark
                        // moves at that level before entering its loop.
                        let moved = scope.moved.get_or_insert_with(BTreeSet::new);
                        if sources.is_empty() {
                            moved.extend(
                                body.locals
                                    .bindings
                                    .iter()
                                    .filter(|(_, b)| b.moved.is_some())
                                    .map(|(n, _)| n.clone()),
                            );
                        } else {
                            for &name in &bound[level..] {
                                if body.locals.bindings[name].moved.is_some() {
                                    moved.insert(name.to_owned());
                                }
                            }
                        }
                        level = bound.len();
                        let preceding = pattern.names.iter()
                            .filter(|name| bound.contains(&name.as_str()))
                            .map(|name| Ok((name.clone(), body.read(name)?.kind)))
                            .collect::<Result<BTreeMap<_, _>>>()?;
                        let mut layout = crate::source_semantics::GeneratorLayout::resolve_in(
                            Some(body.module),
                            pattern,
                            &item.kind,
                            &preceding,
                        )?;
                        if let Some(peer) = peers.get(&index)
                            && let Expr::Name(input) = source
                            && self.free_inputs.as_ref().is_some_and(|(_, inferred)| inferred.contains(input))
                        {
                            layout.infer_element(peer, pattern.syntax.syntax())?;
                        }
                        for (test, kind) in &layout.comparisons {
                            let inferred = matches!(test, Expr::Name(name) if preceding.get(name) == Some(&Kind::Dynamic));
                            if !inferred {
                                body.receive(test, Some(kind), Destination::Operand)
                                    .map_err(|e| CheckError::new("source-semantics/unsupported-comprehension-control", format!("computed pattern differs from the collection element kind: {e}")).at(pattern.syntax.syntax()))?;
                            }
                            control.select(&body.signal(test).substitute(&arguments));
                        }
                        let names = layout.names.clone();
                        let Projection { fields, refutable } = layout
                            .project(&item)?
                            .ok_or("expected a symbolic generator element")?;
                        sources.push(instruction::CheckedGenerator {
                            layout,
                            fields: fields.iter().map(|field| field.kind.clone()).collect(),
                            refutable,
                            conversion,
                            source: collection.kind.clone(),
                            names: names.clone(),
                            item: item.kind.clone(),
                        });
                        let input = body.signal(source).substitute(&arguments);
                        control.select(&input);
                        body.bind_generator_item(&names, fields, Some(&mut scope))?;
                        for name in &names {
                            let index = arguments.len();
                            body.formals.push(Signal::default());
                            arguments.push(input.project_unknown());
                            *body.locals.bindings.get_mut(name).unwrap().signal =
                                Signal::formal(index);
                        }
                        bound.extend(pattern.names.iter().filter(|name| !preceding.contains_key(*name)).map(String::as_str));
                        if first.is_none() {
                            first = Some(collection);
                        }
                    }
                }
            }
            Ok::<_, CheckError>(level)
        })()
        .and_then(|level| {
            let result = if let IterationTarget::Map {
                unsigned_counts, ..
            } = target
            {
                let Expr::Tuple(pair) = value.as_ref() else {
                    return Err("missing map entry".into());
                };
                let [key, entry] = pair.as_slice() else {
                    return Err("expected a key and value".into());
                };
                let count = Kind::Numeric(NumericKind::scalar(Repr::U64));
                let (key_kind, value_kind) =
                    Self::map_receivers(hint, &count, *unsigned_counts);
                let k = body.member(key, key_kind, Destination::Operand)?;
                let v = body.member(entry, value_kind, Destination::Operand)?;
                Value::unknown(&Kind::Tuple(vec![k.kind, v.kind]))
            } else {
                let cell = Self::yield_receiver(target, value, hint)?;
                body.member(value, cell, Destination::Operand)?
            };
            for (name, b) in &body.locals.bindings {
                if b.moved.is_some()
                    && !bound[level..].contains(&name.as_str())
                    && !scope.moved.as_ref().is_some_and(|moved| moved.contains(name))
                {
                    return Err(format!("repeated transfer of {name}").into());
                }
            }
            if body.recording && body.checking() {
                let nonempty = !filtered
                    && CheckedIteration::fixed_product(&sources)
                        .is_some_and(|count| count > 0);
                yielded = body
                    .signal(value)
                    .substitute(&arguments)
                    .collected(nonempty);
                yielded.select(&control);
            }
            Ok::<_, CheckError>(result)
        });
        scope.restore(&mut body.locals);
        self.reads = body.reads;
        self.locals = body.locals;
        self.locals.last = outer_last;
        self.captures = body.captures;
        let v = checked?;
        if body.flow.writes() != Bound::ZERO {
            return Err("external writes forbidden in a comprehension".into());
        }
        self.specializations.extend(body.specializations);
        self.flow.join(body.flow);
        self.finish_comprehension(
            e,
            hint,
            &steps,
            IterationBody {
                order,
                sources,
                yielded,
                value: v,
                collection: first,
                filtered,
            },
        )
    }

    // Materialization, block packing and final shape checks happen only
    // after the recursive yield check has returned. Keep their storage
    // off the call stack while descending into another comprehension.
    fn finish_comprehension(
        &mut self,
        e: &Expr,
        hint: Option<&Kind>,
        steps: &[&Clause],
        body: IterationBody,
    ) -> Result<Value> {
        let Expr::Comprehension {
            target,
            checked: site,
            value,
            ..
        } = e
        else {
            unreachable!()
        };
        let IterationBody {
            order,
            sources,
            yielded,
            value: v,
            collection,
            filtered,
        } = body;
        let mut items = Vec::new();
        // The resident loop owns set ordering and deduplication.
        // Keep Cartesian products symbolic until its budget is active.
        // A nested yield has already been checked symbolically.
        // Replaying it for each enclosing item would check the
        // same subtree exponentially often even for singleton rows.
        let symbolic = sources.iter().any(|s| s.layout.has_external_comparisons())
            || self.checking()
                && (matches!(value.as_ref(), Expr::Comprehension { .. })
                    || !matches!(target, IterationTarget::Matrix)
                    || (sources.iter().any(|s| s.refutable)
                        && (!collection.as_ref().is_some_and(Value::materialized)
                            || !matches!(steps, [Clause::Generator(_, source)] if source.constant(self))))
                    || collection.as_ref().is_some_and(|input| {
                        matches!(input.kind, Kind::Set(_) | Kind::ExactSet(..) | Kind::String)
                    })
                    || !matches!(
                        steps,
                        [Clause::Generator(..)] | [Clause::Generator(..), Clause::Filter(_)]
                    ));
        // If a definition or guard precedes the first source,
        // evaluate it in that lexical prefix on each actual turn.
        let seed = collection
            .as_ref()
            .filter(|_| matches!(steps.first(), Some(Clause::Generator(..))));
        let materialized = !symbolic && self.comprehension_items(
            steps,
            &sources,
            seed,
            (value, Self::yield_receiver(target, value, hint)?),
            &mut items,
        )?;
        let mut blocks = None;
        let kind = if matches!(target, IterationTarget::Set) {
            if v.kind.affine() {
                return Err("set keys must be copyable".into());
            }
            Kind::Set(Box::new(v.kind))
        } else {
            let count = if materialized {
                Some(items.len() as u64)
            } else if !filtered {
                CheckedIteration::fixed_product(&sources)
            } else {
                None
            };
            // A filtered row has an observable width on each return,
            // independent of any fixed upper bound of its source.
            let width = count.map(Size::Fixed).unwrap_or_else(|| {
                Size::Name(format!(
                    "{RESULT_WIDTH_PREFIX}{}-{}-{}",
                    self.line,
                    site.source.as_ref().map_or(0, |s| s.range().start.0),
                    site.source.as_ref().map_or(0, |s| s.range().end.0)
                ))
            });
            let receiver = match hint {
                Some(Kind::Option(inner)) => Some(inner.as_ref()),
                other => other,
            };
            let nested = matches!(receiver, Some(Kind::Matrix(element, _)) if matches!(element.as_ref(), Kind::Matrix(..)));
            if matches!(v.kind, Kind::Matrix(..)) && !nested {
                let plan = instruction::CheckedBlocks {
                    item: v.kind,
                    count: width,
                };
                let result = plan.result()?;
                blocks = Some(Box::new(plan));
                result
            } else {
                Kind::Matrix(Box::new(v.kind), vec![Size::Fixed(1), width])
            }
        };
        if self.recording && self.checking() {
            site.get_or_init(|| {
                Box::new(instruction::CheckedIteration {
                    signal: Box::new(yielded),
                    order,
                    sources,
                    blocks: blocks.clone(),
                    result: kind.clone(),
                })
            });
        }
        if let IterationTarget::Map { store, .. } = target {
            let cast = CheckedIteration::pair_store(&kind)?;
            let result = self.initializer_value(
                Value {
                    kind,
                    data: if materialized {
                        Data::Items(items)
                    } else {
                        Data::Unknown
                    },
                },
                &cast,
            )?;
            if self.recording && self.checking() {
                store.get_or_init(|| Box::new(cast));
            }
            return Ok(result);
        }
        if matches!(target, IterationTarget::Matrix)
            && matches!(&kind, Kind::Matrix(k, _) if **k == Kind::Dynamic)
        {
            return Ok(Value::unknown(&Kind::Dynamic));
        }
        if !materialized {
            return Ok(Value::unknown(&kind));
        }
        if let Kind::Set(element) = &kind {
            return Ok(Value {
                data: set_data(items, element)?,
                kind,
            });
        }
        if blocks.is_some() {
            // A horizontal join appends whole columns in storage order.
            let mut cells = Vec::new();
            let mut rows = None;
            let mut columns = 0u64;
            for item in items {
                let (Kind::Matrix(_, axes), Data::Items(block)) = (item.kind, item.data) else {
                    return Ok(Value::unknown(&kind));
                };
                let [Size::Fixed(height), Size::Fixed(width)] = axes.as_slice() else {
                    return Ok(Value::unknown(&kind));
                };
                if rows.replace(*height).is_some_and(|old| old != *height) {
                    return Err("inconsistent matrix block heights".into());
                }
                columns = columns
                    .checked_add(*width)
                    .ok_or("matrix block width overflow")?;
                cells
                    .try_reserve(block.len())
                    .map_err(|_| "matrix block capacity overflow")?;
                cells.extend(block);
            }
            let Kind::Matrix(element, axes) = kind else {
                unreachable!()
            };
            return Ok(Value {
                kind: Kind::Matrix(
                    element,
                    vec![
                        rows.map(Size::Fixed).unwrap_or_else(|| axes[0].clone()),
                        Size::Fixed(columns),
                    ],
                ),
                data: Data::Items(cells),
            });
        }
        Ok(Value {
            kind,
            data: Data::Items(items),
        })
    }

    // Open input positions without a concrete peer keep the host schema.
    // Selection and iteration cannot establish a lane or cardinality.
    pub(super) fn open_input(&mut self, source: &Expr) -> Result<()> {
        if self.module.open_document
            && let Some(name) = self.free_operand(source)
        {
            self.bind(name, Value::unknown(&Kind::Dynamic), false, false)?;
        }
        Ok(())
    }

    fn generator_source(&mut self, source: &Expr, hint: Option<&Kind>) -> Result<Value> {
        self.open_input(source)?;
        // Indexed reads in the body can share the same numeric row.
        if let Expr::Name(key) = source
            && let Some(b) = self.locals.bindings.get_mut(key)
        {
            b.value.share_matrix();
        }
        let collection = self.expr(source, hint, Destination::Operand)?.fixed()?;
        self.transfer(source, &collection, "comprehension")?;
        Ok(collection)
    }

    // A generator transfers its source once. A tuple pattern exposes its
    // disjoint fields without leaving a second binding for the whole item.
    fn bind_generator_item(
        &mut self,
        names: &[String],
        fields: Vec<Value>,
        mut scope: Option<&mut BindingScope>,
    ) -> Result<()> {
        for (name, value) in names.iter().zip(fields) {
            if let Some(scope) = scope.as_deref_mut() {
                scope.enter(&mut self.locals, name)?;
                self.bind(name, value, false, false)?;
            } else {
                let b = self.locals.bindings.get_mut(name).unwrap();
                b.value = value;
                b.moved = None;
                self.facts.update(name);
            }
        }
        Ok(())
    }

    fn comprehension_items(
        &mut self,
        steps: &[&Clause],
        sources: &[instruction::CheckedGenerator],
        first: Option<&Value>,
        value: (&Expr, Option<&Kind>),
        items: &mut Vec<Value>,
    ) -> Result<bool> {
        let Some((step, rest)) = steps.split_first() else {
            let (expression, receiver) = value;
            let item = self.member(expression, receiver, Destination::Operand)?;
            items
                .try_reserve(1)
                .map_err(|_| "comprehension capacity overflow")?;
            items.push(item);
            return Ok(true);
        };
        let source = match step {
            Clause::Generator(_, source) => source,
            Clause::Filter(test) => {
                return match self
                    .receive(test, Some(&Kind::Bool), Destination::Operand)?
                    .boolean()
                {
                    Some(false) => Ok(true),
                    Some(true) => self.comprehension_items(rest, sources, first, value, items),
                    None if self.checking() => Ok(false),
                    None => Err("unresolved comprehension predicate".into()),
                };
            }
            Clause::Define(stmt) => {
                let mut scope = BindingScope::default();
                let line = self.line;
                let last = self.locals.last.take();
                let facts = self.facts.clone();
                let result = self
                    .qualifier_statement(stmt, &mut scope)
                    .and_then(|()| self.comprehension_items(rest, sources, first, value, items));
                scope.restore(&mut self.locals);
                self.facts = facts;
                self.line = line;
                self.locals.last = last;
                return result;
            }
        };
        let (plan, sources) = sources.split_first().ok_or("missing generator evidence")?;
        let inner;
        let collection = if let Some(first) = first {
            first
        } else {
            let hint = source.open_ordinal_range().then_some(&plan.source);
            inner = self.generator_source(source, hint)?;
            &inner
        };
        let parsed;
        let collection = if let Some(cast) = &plan.conversion {
            parsed = cast.text_row(collection)?;
            &parsed
        } else {
            collection
        };
        let Some(xs) = collection.collection_items() else {
            return Ok(false);
        };
        if rest.is_empty() {
            items
                .try_reserve_exact(xs.len())
                .map_err(|_| "comprehension capacity overflow")?;
        }
        #[cfg(test)]
        let filter = self.program.filter(|_| matches!(rest, [Clause::Filter(_)]));
        #[cfg(test)]
        if let Some(p) = filter
            && p.optimizations.capacity
            && items.try_reserve_exact(xs.len()).is_ok()
        {
            p.record(|s| s.filter_reserved += xs.len());
        }
        // Rebind just the iterator cells. The checked body proved that
        // outer owners cannot be consumed repeatedly.
        let mut scope = BindingScope::default();
        let facts = self.facts.clone();
        let result = (|| {
            let mut first = true;
            for x in xs.iter() {
                #[cfg(test)]
                if let Some(env) = self.environment {
                    env.charge(1)?;
                }
                let Some(Projection { fields, .. }) = plan.layout.project(x)? else {
                    continue;
                };
                self.bind_generator_item(&plan.names, fields, first.then_some(&mut scope))?;
                first = false;
                #[cfg(test)]
                let before = (items.len(), items.capacity());
                if !self.comprehension_items(rest, sources, None, value, items)? {
                    return Ok(false);
                }
                #[cfg(test)]
                if let Some(p) = filter
                    && items.len() > before.0
                {
                    p.record(|s| {
                        s.filter_emitted += 1;
                        s.filter_growths += usize::from(items.capacity() > before.1);
                    });
                }
            }
            Ok(true)
        })();
        scope.restore(&mut self.locals);
        self.facts = facts;
        result
    }

    pub(super) fn range(
        &mut self,
        bounds: &[Expr],
        terminal: mech_syntax::document::CanonicalOperator,
        site: &instruction::Site<instruction::CheckedRange>,
        dest: Option<&Kind>,
        matrix: Option<&Kind>,
    ) -> Result<Value> {
        use mech_syntax::document::CanonicalOperator::{RangeExclusive, RangeInclusive};
        if !matches!(terminal, RangeInclusive | RangeExclusive) || !matches!(bounds.len(), 2 | 3) {
            return Err("invalid range".into());
        }
        // Evaluate each occurrence once in source order. Index endpoints
        // have an exact storage kind and never undergo numeric promotion.
        let mut operands = Vec::with_capacity(bounds.len());
        let mut pending = Vec::new();
        for (index, bound) in bounds.iter().enumerate() {
            if let Some(name) = self.free_operand(bound) {
                pending.push((index, name));
                continue;
            }
            let value = self.expr(bound, None, Destination::Operand)?;
            if value.kind == Kind::Dynamic {
                return Err(CheckError::new(
                    "source-semantics/unsupported-dynamic-conversion",
                    "a dynamic value cannot supply a range endpoint",
                ));
            }
            if !matches!(value.kind, Kind::Numeric(_) | Kind::Any | Kind::Index) {
                return Err("expected a range endpoint".into());
            }
            operands.push(value);
        }
        let inclusive = terminal == RangeInclusive;
        let recording = self.recording && self.checking();
        let record = |result: &Kind, relative: bool, inputs: Vec<Kind>| {
            if recording {
                site.get_or_init(|| {
                    Box::new(instruction::CheckedRange {
                        terminal,
                        relative,
                        inputs,
                        result: result.clone(),
                    })
                });
            }
        };
        if operands.iter().any(|v| v.kind == Kind::Index) {
            if !pending.is_empty() || operands.iter().any(|v| v.kind != Kind::Index) {
                return Err("an index range requires index endpoints and increment".into());
            }
            let index = Box::new(Kind::Index);
            let value = if operands.iter().all(Value::materialized) {
                self.range_values(
                    index,
                    &operands,
                    inclusive,
                    |v| match v.data {
                        Data::Index(i) => Some(i.get()),
                        _ => None,
                    },
                    |i| {
                        std::num::NonZeroU64::new(i)
                            .map(Value::index)
                            .ok_or_else(|| "invalid zero index".into())
                    },
                )?
            } else {
                Value::unknown(&Kind::Matrix(index, vec![Size::Fixed(1), Size::Any]))
            };
            record(&value.kind, false, vec![Kind::Index; operands.len()]);
            return Ok(value);
        }
        let mut numbers = operands
            .into_iter()
            .map(|v| match v.data {
                Data::Number(n) => Ok(n),
                _ => Err("expected a numeric range endpoint"),
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let expected = match dest {
            Some(Kind::Matrix(element, _)) => eval::numeric(element),
            _ => None,
        };
        if !pending.is_empty() {
            // Reserve slots in source order. A free name is a pure read, so
            // only these reads can wait for the concrete peers' common kind.
            let (repr, _) = Self::range_representations(&numbers, expected, false)?;
            let peer = Value::unknown(&Kind::Numeric(NumericKind::scalar(repr)));
            for (index, name) in pending {
                if self.locals.get(name).is_none() {
                    self.bind_peer_input(name, &peer)?;
                }
                let value = self.expr(&bounds[index], None, Destination::Operand)?;
                let Data::Number(n) = value.data else {
                    return Err("expected a numeric range endpoint".into());
                };
                numbers.insert(index, n);
            }
        }
        // A negative endpoint denotes an ordinal relative to the current
        // matrix, even when the other endpoint is an unsigned value.
        let relative = matrix.is_some()
            && [0, numbers.len() - 1].into_iter().any(|i| {
                let n = &numbers[i];
                n.as_i64().is_some_and(|v| v < 0)
                    || (!n.is_known()
                        && n.kind().is_some_and(|k| {
                            matches!(
                                k.repr,
                                Repr::I8 | Repr::I16 | Repr::I32 | Repr::I64 | Repr::I128
                            )
                        }))
            });
        let (repr, inputs) = Self::range_representations(&numbers, expected, relative)?;
        if let Some(base) = matrix
            && relative
        {
            let upper = selector_extent(base).and_then(|n| usize::try_from(n).ok());
            let ordinals = numbers
                .iter()
                .map(Number::as_i64)
                .collect::<Option<Vec<_>>>();
            let size = ordinals
                .as_deref()
                .and_then(|xs| crate::source_semantics::selector_width(upper, xs, inclusive))
                .map(Size::Fixed)
                .unwrap_or(Size::Any);
            let result = Kind::Matrix(
                Box::new(Kind::Numeric(NumericKind::scalar(Repr::U64))),
                vec![Size::Fixed(1), size],
            );
            record(
                &result,
                relative,
                inputs.into_iter().map(Kind::Numeric).collect(),
            );
            self.flow.may_fail = true;
            #[cfg(test)]
            if !self.checking()
                && let (Some(upper), Some(xs)) = (upper, ordinals)
            {
                let step = (xs.len() == 3).then(|| xs[1]);
                let positions = mech_core::selector::canonical_selector_range(
                    upper,
                    xs[0],
                    step,
                    xs[xs.len() - 1],
                    inclusive,
                )
                .map_err(|e| format!("invalid relative selector: {e:?}"))?;
                if let Some(env) = self.environment {
                    env.charge(positions.len())?;
                }
                let items = positions
                    .one_based_positions()
                    .map(|i| Number::from_integer(i, Repr::U64).map(Value::numeric))
                    .collect::<super::Result<Vec<_>>>()?;
                return Ok(Value {
                    kind: result,
                    data: Data::Items(items),
                });
            }
            return Ok(Value::unknown(&result));
        }
        let k = NumericKind::scalar(repr);
        let values = numbers
            .iter()
            .map(|n| n.convert(&k, Destination::Initializer))
            .collect::<super::Result<Vec<_>>>()?;
        let elem = Box::new(Kind::Numeric(k));
        let value = if !values.iter().all(Number::is_known) {
            Value::unknown(&Kind::Matrix(elem, vec![Size::Fixed(1), Size::Any]))
        } else {
            // Count and visit using the canonical scalar implementation.
            // Integer bounds widen exactly and retain their original lane.
            match repr {
                Repr::F32 => self.range_values(
                    elem,
                    &values,
                    inclusive,
                    |n| n.as_f64().map(|v| v as f32),
                    |v| Number::from_f32(v).map(Value::numeric),
                )?,
                Repr::F64 => self.range_values(elem, &values, inclusive, Number::as_f64, |v| {
                    Number::from_f64(v).map(Value::numeric)
                })?,
                Repr::U128 => self.range_values(
                    elem,
                    &values,
                    inclusive,
                    |n| u128::try_from(n.as_integer()?).ok(),
                    |i| Number::from_integer(i, repr).map(Value::numeric),
                )?,
                _ => self.range_values(
                    elem,
                    &values,
                    inclusive,
                    |n| i128::try_from(n.as_integer()?).ok(),
                    |i| Number::from_integer(i, repr).map(Value::numeric),
                )?,
            }
        };
        record(
            &value.kind,
            relative,
            inputs.into_iter().map(Kind::Numeric).collect(),
        );
        Ok(value)
    }

    fn range_representations(
        numbers: &[Number],
        expected: Option<&NumericKind>,
        relative: bool,
    ) -> Result<(Repr, Vec<NumericKind>)> {
        if numbers.is_empty() {
            return Err(CheckError::new(
                "source-semantics/unresolved-range-kind",
                "range endpoints require a concrete peer kind",
            ));
        }
        let signed = NumericKind::scalar(Repr::I64);
        let hint = if relative {
            Some(&signed)
        } else {
            numbers.iter().find_map(Number::kind).or(expected)
        };
        let inputs = numbers
            .iter()
            .map(|n| {
                // A decimal spelling is a floating endpoint. Bare digits
                // can inherit an integer peer without a promotion.
                if n.is_open()
                    && !n.is_open_integer_literal()
                    && hint.is_some_and(|k| k.repr.is_integer())
                {
                    n.resolved_kind(None)
                } else {
                    n.resolved_kind(hint)
                }
            })
            .collect::<super::Result<Vec<_>>>()?;
        let mut repr = inputs[0].repr;
        for k in &inputs {
            if !k.unit.is_scalar() || !(k.repr.is_integer() || k.repr.is_float()) {
                return Err(CheckError::new(
                    "source-semantics/invalid-range-endpoint-kind",
                    "invalid range endpoint kind",
                ));
            }
            if !relative {
                repr = repr.promote(k.repr).map_err(|error| {
                    CheckError::new(
                        "source-semantics/numeric-promotion-failed",
                        error.to_string(),
                    )
                })?;
            }
        }
        Ok((repr, inputs))
    }

    fn range_values<T: mech_core::CanonicalRangeScalar, S>(
        &self,
        elem: Box<Kind>,
        bounds: &[S],
        inclusive: bool,
        scalar: impl Fn(&S) -> Option<T>,
        cell: impl Fn(T) -> super::Result<Value>,
    ) -> Result<Value> {
        let read = |n: &S| scalar(n).ok_or("invalid range endpoint");
        let (start, step, end) = match bounds {
            [start, end] => (read(start)?, None, read(end)?),
            [start, step, end] => (read(start)?, Some(read(step)?), read(end)?),
            _ => return Err("invalid range arity".into()),
        };
        let width = mech_core::canonical_range_size(start, step, end, inclusive)
            .map_err(|e| format!("invalid range cardinality: {e:?}"))?;
        let kind = Kind::Matrix(elem, vec![Size::Fixed(1), Size::Fixed(width as u64)]);
        if self.checking() && (!self.selecting || width > 4096) {
            return Ok(Value::unknown(&kind));
        }
        #[cfg(test)]
        if let Some(env) = self.environment {
            env.charge(width)?;
        }
        let mut xs = vec![];
        xs.try_reserve_exact(width)
            .map_err(|_| "range allocation failed")?;
        mech_core::visit_canonical_range(start, step, end, inclusive, width, |i| {
            xs.push(cell(i)?);
            Ok::<_, String>(())
        })
        .map_err(|e| format!("invalid range: {e:?}"))?;
        Ok(Value {
            kind,
            data: Data::Items(xs),
        })
    }

    pub fn set_relation(&self, name: &str, a: &Value, b: &Value) -> Result<Value> {
        if !matches!(
            (&a.kind, &b.kind),
            (
                Kind::Set(_) | Kind::ExactSet(..),
                Kind::Set(_) | Kind::ExactSet(..)
            )
        ) {
            return Err("expected two sets".into());
        }
        let (Some(xs), Some(ys)) = (a.items(), b.items()) else {
            return Ok(Value::unknown(&Kind::Bool));
        };
        let mut subset = true;
        for x in xs {
            let mut found = false;
            for y in ys {
                if equal(x, y)? {
                    found = true;
                    break;
                }
            }
            subset &= found;
        }
        Ok(Value::bool(if name == "set/not-equals" {
            !subset || xs.len() != ys.len()
        } else {
            subset && xs.len() < ys.len()
        }))
    }

    /// Resolve a catalog projection without evaluating its receiver. An
    /// unsigned comparison hint must respect the same exclusions as the call.
    fn catalog_member(
        &self,
        receiver: &Value,
        member: &str,
        syntax: &mech_syntax::document::SyntaxNode,
        call_arity: Option<usize>,
    ) -> Result<Option<(String, crate::source_semantics::SelectedReceiverMember)>> {
        let scope = &self.module.catalog;
        let Some(catalog) = &scope.distribution else {
            return Ok(None);
        };
        let Ok(actual) = super::catalog::argument(receiver) else {
            return Ok(None);
        };
        let shadowed = self
            .module
            .symbols
            .keys()
            .chain(self.locals.bindings.keys())
            .chain(self.captures.keys())
            .map(String::as_str)
            .collect::<Vec<_>>();
        let excluded = scope
            .resolved_source_modules
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>();
        match scope.names.select_source_member(
            catalog,
            Some(&actual),
            member,
            syntax,
            call_arity,
            crate::ReceiverMemberQuery {
                excluded_names: &shadowed,
                excluded_module_roots: &excluded,
                ..Default::default()
            },
            false,
        ) {
            Ok(found) => Ok(Some(found)),
            Err(error) if error.code == "source-semantics/unavailable-underscore-address" => {
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }

    pub(super) fn project(
        &mut self,
        member: &str,
        args: &[Expr],
        layout: &instruction::CallLayout,
        site: &instruction::Site<CheckedCall>,
        syntax: &mech_syntax::document::SyntaxNode,
    ) -> Result<Value> {
        let first = args.first().ok_or("missing receiver")?;
        let receiver = self
            .expr(first, first.ordinal_range().as_ref(), Destination::Argument)
            .map_err(|error| match first {
                // A qualified spelling may be an obsolete operation name
                // split at the underscore. Preserve the failed lookup, too.
                Expr::Name(path) if path.contains('/') => CheckError::new(
                    "source-semantics/unavailable-underscore-address",
                    format!("{path}_{member} needs a receiver: {error}"),
                ),
                _ => error,
            })?;
        let call_arity = syntax
            .first_child(mech_syntax::document::SyntaxKind::ArgumentList)
            .map(|_| args.len());
        let mut choices = BTreeMap::new();
        for (key, symbol) in &self.module.symbols {
            if let Export::Function(f) = symbol
                && f.origin.rsplit('/').next() == Some(member)
                && f.signature.inputs.len() == args.len()
                && f.signature.inputs[0].kind.accepts(&receiver.kind)
                && f.summary.writes == Bound::ZERO
                && f.summary.requires.is_empty()
                && !f.signature.inputs[0].consume
            {
                choices.insert(f.origin.clone(), key.clone());
            }
        }
        // Project by the exported member, independently of the spelling
        // installed for explicit calls. Retain the selected conversions.
        let scope = &self.module.catalog;
        let mut selected = BTreeMap::new();
        if let Some((local, candidate)) =
            self.catalog_member(&receiver, member, syntax, call_arity)?
        {
            if let Some((resolution, rule, _)) = candidate.unary {
                selected.insert(candidate.canonical_name.clone(), (resolution, rule));
            }
            choices.insert(candidate.canonical_name, local);
        }
        if scope.distribution.is_none() && args.len() == 1 {
            // An embedding without a distribution still checks the built-in
            // signatures. Resolve by the exported item, never the call alias.
            for (local, export) in &self.module.builtins {
                if export.item.as_deref() == Some(member)
                    && let Ok((_, call)) = self.module.select_call(
                        catalog::CatalogBinding::Export(export.clone()),
                        std::slice::from_ref(&receiver),
                        None,
                        None,
                    )
                {
                    selected.insert(
                        export.canonical_name.clone(),
                        (call.overload.clone(), call.rule.clone()),
                    );
                    choices.insert(export.canonical_name.clone(), local.clone());
                }
            }
        }
        // Language operations are available when no source function
        // or catalog member owns the addressed name.
        if choices.is_empty() && call_arity.is_some() {
            let builtin = match (member, &receiver.kind) {
                ("replace", Kind::Map(..)) => Some("map/replace"),
                ("enumerate", Kind::Matrix(..) | Kind::String) => Some("sequence/enumerate"),
                ("fold", Kind::Matrix(..)) => Some("sequence/fold"),
                _ => None,
            };
            if let Some(name) = builtin {
                return self.call_with_receiver(
                    name,
                    args,
                    layout,
                    Some(site),
                    Some((receiver, None)),
                    None,
                );
            }
        }
        if member == "length"
            && args.len() == 1
            && matches!(
                receiver.kind,
                Kind::Set(_) | Kind::ExactSet(..) | Kind::Matrix(..)
            )
            && scope.prelude("sequence/length").is_some()
        {
            choices.insert("sequence/length".into(), "sequence/length".into());
        }
        if choices.len() != 1 {
            return Err(if choices.is_empty() {
                CheckError::new(
                    "source-semantics/unavailable-underscore-address",
                    format!("missing member {member} for receiver"),
                )
            } else {
                CheckError::new(
                    "source-semantics/ambiguous-underscore-address",
                    format!(
                        "ambiguous {member}: {}",
                        choices.keys().cloned().collect::<Vec<_>>().join(", ")
                    ),
                )
            });
        }
        let (origin, local) = choices.into_iter().next().unwrap();
        self.call_with_receiver(
            &local,
            args,
            layout,
            Some(site),
            Some((receiver, selected.remove(&origin))),
            None,
        )
    }
}
