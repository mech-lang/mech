#[path = "table.rs"]
mod table;

use super::module::Closed;
use super::*;

/// Evaluate a selector once. Integer gathers retain the selector axes.
/// Logical masks produce one column with one row per selected element.
pub(super) enum Selection {
    Key(Box<Value>, CheckedKey),
    Scalar(Option<usize>, Repr),
    Indices {
        kind: Kind,
        offsets: Option<Vec<usize>>,
    },
}

fn selector_extent(kind: &Kind) -> Option<u64> {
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
                return Err(conflict());
            }
            branch = branch.fields.entry(field).or_default();
        }
        if branch.taken || !branch.fields.is_empty() {
            return Err(conflict());
        }
        branch.taken = true;
        Ok(true)
    }
}

pub(super) fn common(items: &[Value]) -> Result<Kind> {
    let mut k = items.first().map_or(Kind::Any, |v| v.kind.clone());
    for x in items.iter().skip(1) {
        if let (Kind::Numeric(a), Kind::Numeric(b)) = (&mut k, &x.kind) {
            if a.repr == b.repr && a.unit == b.unit && a.interval != b.interval {
                a.interval = None;
                continue;
            }
        }
        if k != x.kind {
            return Err("incompatible collection element kinds".into());
        }
    }
    Ok(k)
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

fn set_data(mut items: Vec<Value>, element: &Kind) -> Result<Data> {
    if matches!(element, Kind::Tuple(_)) {
        // Composite keys need the resident packer's canonical ordering and
        // equality. Source order and source length are not cardinality facts.
        if element.affine()
            || !declared_type(element)?.satisfies(mech_core::BuiltinKindPredicate::Keyable)
        {
            return Err("set tuple fields must be copyable keys".into());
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
) -> Result<std::borrow::Cow<'_, Kind>> {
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
        Kind::Matrix(k, _) | Kind::Set(k) => Cow::Borrowed(k.as_ref()),
        _ => return Err("expected indexable collection".into()),
    })
}

impl Frame<'_> {
    pub fn repr<'k>(&self, kind: &'k Kind) -> Result<&'k Kind> {
        match kind {
            Kind::Nominal { origin, repr, .. } if self.owns(origin) => Ok(repr),
            Kind::Nominal { origin, .. } => Err(format!("cannot inspect opaque {origin}")),
            other => Ok(other),
        }
    }

    pub(super) fn axis_value(
        &mut self,
        base: &Expr,
        axis: usize,
        index: &Expr,
        site: &instruction::SelectionSite,
    ) -> Result<Value> {
        let matrix = self.expr(base, None, Destination::Operand)?;
        let Kind::Matrix(element, axes) = self.repr(&matrix.kind)? else {
            return Err("axis selection requires a matrix".into());
        };
        if axes.len() != 2 || axis >= axes.len() || element.affine() {
            return Err("axis selection requires a copyable rectangular matrix".into());
        }
        let i = self.expr(index, None, Destination::Operand)?;
        let extent = Kind::Matrix(element.clone(), vec![axes[axis].clone()]);
        let (selected, repr) = self.ordinal(&i, &extent, None)?;
        self.ensure_live_place(base)?;
        let mut shape = axes.clone();
        shape[axis] = Size::Fixed(1);
        let data = match (matrix.items(), selected, axes.as_slice()) {
            (Some(items), Some(offset), [Size::Fixed(h), Size::Fixed(w)]) => {
                // Matrix values use column-major offsets.
                let height = usize::try_from(*h).map_err(|_| "matrix extent overflow")?;
                let width = usize::try_from(*w).map_err(|_| "matrix extent overflow")?;
                if height.checked_mul(width) != Some(items.len()) {
                    return Err("inconsistent matrix storage".into());
                }
                let (start, stride, count) = if axis == 0 {
                    (offset, height, width)
                } else {
                    (offset * height, 1, height)
                };
                Data::Items(
                    (0..count)
                        .map(|i| items[start + i * stride].clone())
                        .collect(),
                )
            }
            _ => Data::Unknown,
        };
        let result = Value {
            kind: Kind::Matrix(element.clone(), shape),
            data,
        };
        let selection = Selection::Scalar(selected, repr);
        self.record_selection(site, &matrix.kind, Some(&selection), &result.kind);
        Ok(result)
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
                        Some(Selection::Scalar(_, repr)) => Some(*repr),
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
        // Selector evaluation can itself transfer the observed owner. Keep
        // only shape metadata across that call, then borrow the live binding
        // and copy just the selected element.
        if let Expr::Name(name) = base
            && let Some(value) = self.borrow_value(name)?
        {
            self.ensure_live_place(base)?;
            let kind = value.kind.clone();
            let len = value.items().map(<[_]>::len);
            let i = self.index_parts(index, &kind, len)?;
            self.ensure_live_place(base)?;
            let value = self.borrow_value(name)?.ok_or("missing indexed binding")?;
            let result = self.selected(value, &i)?;
            self.record_selection(site, &kind, Some(&i), &result.kind);
            return Ok(result);
        }
        let value = self.expr(base, None, Destination::Operand)?;
        let i = self.selection(index, &value)?;
        self.ensure_live_place(base)?;
        let result = self.selected(&value, &i)?;
        self.record_selection(site, &value.kind, Some(&i), &result.kind);
        Ok(result)
    }

    pub(super) fn selection(&mut self, index: &Expr, value: &Value) -> Result<Selection> {
        self.index_parts(index, &value.kind, value.items().map(<[_]>::len))
    }

    pub(super) fn selected(&self, value: &Value, selector: &Selection) -> Result<Value> {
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
            Selection::Indices { kind, offsets } => {
                let Kind::Matrix(selector, axes) = kind else {
                    unreachable!()
                };
                let Kind::Matrix(element, _) = self.repr(&value.kind)? else {
                    return Err("a gather requires a matrix".into());
                };
                let data = match (offsets, value.items()) {
                    (Some(indices), Some(values)) => Data::Items(
                        indices
                            .iter()
                            .map(|&i| {
                                values
                                    .get(i)
                                    .cloned()
                                    .ok_or_else(|| "index out of bounds".to_owned())
                            })
                            .collect::<Result<_>>()?,
                    ),
                    _ => Data::Unknown,
                };
                Ok(Value {
                    kind: Kind::Matrix(
                        element.clone(),
                        if **selector == Kind::Bool {
                            let count = offsets
                                .as_ref()
                                .map_or(Size::Any, |v| Size::Fixed(v.len() as u64));
                            vec![count, Size::Fixed(1)]
                        } else {
                            axes.clone()
                        },
                    ),
                    data,
                })
            }
        }
    }

    /// For known values check each intermediate store in occurrence order.
    /// Unknown inputs keep the ordered update and its checks in the graph.
    pub(super) fn apply_indices(
        &mut self,
        data: &mut Data,
        indices: &[usize],
        source: &Value,
        operator: &str,
    ) -> Result<()> {
        if matches!(source.kind, Kind::Matrix(..)) && source.items().is_none() {
            *data = Data::Unknown;
            return Ok(());
        }
        let cells = match data {
            Data::Items(cells) => cells,
            Data::SharedMatrix(cells) => Arc::make_mut(cells),
            _ => return Ok(()),
        };
        if source.items().is_some_and(|xs| xs.len() != indices.len()) {
            return Err("selector and update lengths differ".into());
        }
        for (k, &i) in indices.iter().enumerate() {
            let rhs = source.items().map_or(source, |xs| &xs[k]);
            let lane = cells.get_mut(i).ok_or("index out of bounds")?;
            *lane = if operator == "=" {
                rhs.clone()
            } else {
                let result =
                    self.binary(lane, operator.trim_end_matches('='), rhs, Some(&lane.kind))?;
                self.convert(result, &lane.kind, Destination::Compound)?
            };
        }
        Ok(())
    }

    fn index_parts(&mut self, index: &Expr, kind: &Kind, len: Option<usize>) -> Result<Selection> {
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
                    let plan = Number::unknown(peer.clone()).resolve_comparison("==", n)?;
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
                _ => return Err("incompatible map key".into()),
            };
            self.flow.may_fail = true;
            return Ok(Selection::Key(Box::new(key), projection));
        }
        // A directly received literal index list has the same ordinal
        // context as a single open selector. Never retag a stored matrix,
        // an annotated element or a result of arithmetic as an ordinal.
        let hint = match index {
            Expr::Matrix(rows)
                if rows.iter().flatten().all(
                    |e| matches!(e,Expr::Number(n,None) if n.is_open() && n.unit().is_none()),
                ) =>
            {
                Some(Kind::Matrix(
                    Box::new(Kind::Numeric(NumericKind::scalar(Repr::U64))),
                    vec![],
                ))
            }
            _ => index.ordinal_range(),
        };
        let i = self.expr(index, hint.as_ref(), Destination::Operand)?;
        if let Kind::Matrix(element, _) = &i.kind {
            let source = self.repr(kind)?;
            if **element == Kind::Bool && matches!(&source,Kind::Matrix(elem,_) if !elem.affine()) {
                match (selector_extent(source), selector_extent(&i.kind)) {
                    (Some(n), Some(m)) if n != m => {
                        return Err("mask length differs from matrix extent".into());
                    }
                    (Some(_), Some(_)) => (),
                    _ => self.flow.may_fail = true,
                }
                // A retained initializer cannot fix the population on later turns.
                let offsets = if !self.checking() || index.constant(self) {
                    i.items().and_then(|items| {
                        let mut positions = Vec::new();
                        for (j, item) in items.iter().enumerate() {
                            match item.data {
                                Data::Bool(true) => positions.push(j),
                                Data::Bool(false) => (),
                                _ => return None,
                            }
                        }
                        Some(positions)
                    })
                } else {
                    None
                };
                return Ok(Selection::Indices {
                    kind: i.kind,
                    offsets,
                });
            }
            if !matches!(source,Kind::Matrix(elem,_) if !elem.affine())
                || !matches!(element.as_ref(),Kind::Numeric(n) if n.unit.is_scalar() && n.repr.is_integer())
            {
                return Err(
                    "gather requires integer selectors and copyable matrix elements".into(),
                );
            }
            let offsets = if let Some(items) = i.items() {
                let mut known = Some(Vec::with_capacity(items.len()));
                for item in items {
                    let (offset, _) = self.ordinal(item, kind, len)?;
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
            };
            return Ok(Selection::Indices {
                kind: i.kind,
                offsets,
            });
        }
        let (ordinal, repr) = self.ordinal(&i, kind, len)?;
        if self.checking() && matches!(self.repr(kind)?, Kind::Tuple(_)) && !index.constant(self) {
            // The current value of mutable state cannot select a permanent
            // member kind. A homogeneous tuple still admits a live ordinal.
            self.flow.may_fail = true;
            return Ok(Selection::Scalar(None, repr));
        }
        Ok(Selection::Scalar(ordinal, repr))
    }

    fn ordinal(
        &mut self,
        i: &Value,
        kind: &Kind,
        len: Option<usize>,
    ) -> Result<(Option<usize>, Repr)> {
        if matches!(i.kind, Kind::Nominal { .. }) {
            return Err("a nominal value is not an integer selector".into());
        }
        let n = i.number().ok_or("expected an integer selector")?;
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
        if !n.is_known() {
            self.flow.may_fail = true;
            return Ok((None, k.repr));
        }
        let i = n
            .as_i64()
            .filter(|i| (1..=mech_core::PORTABLE_SELECTOR_INDEX_MAX).contains(&i.unsigned_abs()))
            .ok_or("selector outside 1..=u32::MAX in magnitude")?;
        let extent = selector_extent(self.repr(kind)?);
        self.flow.may_fail |= extent.is_none();
        let Some(len) = extent.or_else(|| len.map(|n| n as u64)) else {
            // The final position of a negative selector depends on this
            // turn's extent. Never treat its magnitude as a forward offset.
            return Ok(((i > 0).then(|| (i - 1) as usize), k.repr));
        };
        let upper = usize::try_from(len).map_err(|_| "selector extent overflow")?;
        let offset = mech_core::relative_positional_index(i, upper)
            .map_err(|_| format!("index {i} is out of bounds"))?;
        Ok((Some(offset), k.repr))
    }

    pub fn element(&self, value: &Value, index: Option<usize>) -> Result<Value> {
        let k = element_kind(self.repr(&value.kind)?, index)?;
        if let (Some(i), Some(xs)) = (index, value.items()) {
            return xs.get(i).cloned().ok_or("index out of bounds".into());
        }
        Ok(Value::unknown(&k))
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
                    return Err(format!(
                        "shape mismatch, expected {expected:?}, found {axes:?}"
                    ));
                }
                // An unranked input is a live shape, not a scalar. A fixed
                // destination must be checked again against the actual axes
                // on the executed path, just as for a fresh filter width.
                self.flow.may_fail |= !expected.is_empty() && axes != expected;
                if a != b {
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
                ));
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
                    items.push(member(entry, k)?);
                }
                Kind::Tuple(items.iter().map(|v| v.kind.clone()).collect())
            }
            Expr::Record(entries) => {
                let mut fields = vec![];
                for (name, e) in entries {
                    let k = match hint {
                        Some(Kind::Record(fields)) => {
                            fields.iter().find(|f| f.0 == *name).map(|f| &f.1)
                        }
                        _ => None,
                    };
                    let v = member(e, k)?;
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
                peer.repr = peer.comparison_repr(k)?;
                inputs.push(CheckedKey::Exact(Box::new(k.clone())));
            }
            CheckedKeys {
                domain: Kind::QuantityKey(NumericKind::new(peer.repr, peer.unit.reference())?),
                inputs,
                empty_set: None,
            }
        } else {
            CheckedKeys {
                domain: common(keys)?,
                inputs: vec![CheckedKey::Stored; keys.len()],
                empty_set: None,
            }
        };
        let domain = plan.domain.clone();
        if self.recording && self.checking() {
            site.get_or_init(|| Box::new(plan));
        }
        Ok(domain)
    }

    pub fn aggregate(&mut self, e: &Expr, hint: Option<&Kind>, site: Destination) -> Result<Value> {
        let mut items = vec![];
        let kind = match e {
            Expr::Table { columns, rows } => return self.table(columns, rows),
            Expr::Matrix(rows) => {
                let columns = rows.first().map_or(0, Vec::len);
                let element = match hint {
                    // A kind binder learns its argument from the actual cells.
                    // Applying an unresolved parameter as a storage destination
                    // would lose their representation before specialization.
                    Some(Kind::Matrix(k, _)) if !k.has_parameters() => Some(k.as_ref()),
                    _ => None,
                };
                // Evaluate each cell in source order, including effects and
                // failed checks. Linear storage and selectors are column-major.
                let scatter = rows.len() > 1 && columns > 1;
                if scatter {
                    let count = rows
                        .len()
                        .checked_mul(columns)
                        .ok_or("matrix size overflow")?;
                    items
                        .try_reserve_exact(count)
                        .map_err(|_| "matrix allocation failed")?;
                    items.resize_with(count, || Value::unknown(&Kind::Any));
                }
                for (i, row) in rows.iter().enumerate() {
                    if row.len() != columns {
                        return Err("ragged matrix".into());
                    }
                    for (j, e) in row.iter().enumerate() {
                        let cell = self.member(e, element, site)?;
                        if scatter {
                            items[j * rows.len() + i] = cell;
                        } else {
                            items.push(cell);
                        }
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
                        return Err(
                            crate::source_semantics::unresolved_empty_set(syntax).to_string()
                        );
                    };
                    let schema = crate::source_semantics::checked_empty_set_schema(element, syntax)
                        .map_err(|error| error.to_string())?;
                    if self.recording && self.checking() {
                        let plan = Box::new(CheckedKeys {
                            domain: *element.clone(),
                            inputs: Vec::new(),
                            empty_set: Some(Box::new(schema)),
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
                for e in entries {
                    items.push(self.member(e, destination, site)?);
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
                let count_kind = Kind::Numeric(NumericKind::scalar(Repr::U64));
                let (key_kind, value_kind) = match hint {
                    Some(Kind::Map(k, v)) => (
                        (!matches!(k.as_ref(), Kind::QuantityKey(_))).then_some(k.as_ref()),
                        Some(v.as_ref()),
                    ),
                    _ => (None, unsigned_counts.then_some(&count_kind)),
                };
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
                let kind = Kind::Map(Box::new(domain), Box::new(common(&values)?));
                items.extend(values);
                kind
            }
            Expr::Comprehension {
                set,
                checked: site,
                value,
                clauses,
            } => {
                use mech_syntax::document::{AstNode, ComprehensionQualifierSyntax};
                let order = if let Some(plan) = site.get() {
                    plan.order.clone()
                } else {
                    let node = site.source.as_ref().ok_or("missing comprehension source")?;
                    let qualifiers = node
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
                    })
                    .map_err(|error| format!("{}: {}", error.code, error.message))?
                };
                let steps = order
                    .indices
                    .iter()
                    .map(|&index| clauses.get(index).ok_or("missing qualifier"))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                let filtered = steps.iter().any(|q| matches!(q, Clause::Filter(_)));
                // A leading generator runs in its caller. Its range can
                // materialize during constant evaluation or an oracle turn
                // even when the symbolic body cannot know its length.
                let mut leading = if let Some(Clause::Generator(_, source)) = steps.first() {
                    let outer = std::mem::take(&mut self.flow);
                    let value = self.generator_source(source);
                    let flow = std::mem::replace(&mut self.flow, outer);
                    Some((value?, flow))
                } else {
                    None
                };
                let mut sources = Vec::new();
                let mut first = None;
                // A symbolic evaluation checks all paths, including an empty
                // source. Lend it the enclosing scope instead of copying every
                // unrelated row, and reject transfers of any outer owner.
                let mut moved: BTreeSet<_> = self
                    .locals
                    .bindings
                    .iter()
                    .filter(|(_, b)| b.moved.is_some())
                    .map(|(name, _)| name.clone())
                    .collect();
                let mut body = Frame::new(self.module, self.depth);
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
                    for step in &steps {
                        match step {
                            Clause::Filter(test) => {
                                body.receive(test, Some(&Kind::Bool), Destination::Operand)?;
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
                                body.statement(stmt, None)?;
                                bound.push(name.as_str());
                            }
                            Clause::Generator(pattern, source) => {
                                let collection = if let Some((leading, flow)) = leading.take() {
                                    body.flow = flow;
                                    leading
                                } else {
                                    body.generator_source(source)?
                                };
                                let item = body.element(&collection, None)?;
                                // A source runs once per enclosing item. Mark
                                // moves at that level before entering its loop.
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
                                sources.push(instruction::CheckedGenerator {
                                    source: collection.kind.clone(),
                                    names: pattern.names.clone(),
                                    item: item.kind.clone(),
                                });
                                let mut count = 0;
                                let result =
                                    body.bind_generator_item(pattern, &item, Some(&mut count));
                                bound.extend(pattern.names.iter().take(count).map(String::as_str));
                                result?;
                                if first.is_none() {
                                    first = Some(collection);
                                }
                            }
                        }
                    }
                    let result = body.member(value, None, Destination::Operand)?;
                    for (name, b) in &body.locals.bindings {
                        if b.moved.is_some()
                            && !bound[level..].contains(&name.as_str())
                            && !moved.contains(name)
                        {
                            return Err(format!("repeated transfer of {name}"));
                        }
                    }
                    Ok::<_, String>(result)
                })();
                for name in bound {
                    body.locals.bindings.remove(name);
                }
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
                // The resident loop owns set ordering and deduplication.
                // Keep Cartesian products symbolic until its budget is active.
                let collection = first.ok_or("missing comprehension generator")?;
                let symbolic = self.checking()
                    && (*set
                        || matches!(collection.kind, Kind::Set(_))
                        || !matches!(
                            steps.as_slice(),
                            [Clause::Generator(..)] | [Clause::Generator(..), Clause::Filter(_)]
                        ));
                // If a definition or guard precedes the first source,
                // evaluate it in that lexical prefix on each actual turn.
                let seed =
                    matches!(steps.first(), Some(Clause::Generator(..))).then_some(&collection);
                let materialized =
                    !symbolic && self.comprehension_items(&steps, seed, value, &mut items)?;
                let kind = if *set {
                    if v.kind.affine() {
                        return Err("set keys must be copyable".into());
                    }
                    Kind::Set(Box::new(v.kind))
                } else {
                    let count = if materialized {
                        Some(items.len() as u64)
                    } else if symbolic && !filtered {
                        CheckedIteration::fixed_product(&sources)
                    } else {
                        None
                    };
                    // A filtered row has an observable width on each return,
                    // independent of any fixed upper bound of its source.
                    let width = count.map(Size::Fixed).unwrap_or_else(|| {
                        Size::Name(format!(
                            "#result-{}-{}-{}",
                            self.line,
                            site.source.as_ref().map_or(0, |s| s.range().start.0),
                            site.source.as_ref().map_or(0, |s| s.range().end.0)
                        ))
                    });
                    Kind::Matrix(Box::new(v.kind), vec![Size::Fixed(1), width])
                };
                if self.recording && self.checking() {
                    site.get_or_init(|| {
                        Box::new(instruction::CheckedIteration {
                            order,
                            sources,
                            result: kind.clone(),
                        })
                    });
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
                kind
            }
            _ => unreachable!(),
        };
        Ok(Value {
            kind,
            data: Data::Items(items),
        })
    }

    fn generator_source(&mut self, source: &Expr) -> Result<Value> {
        // Indexed reads in the body can share the same numeric row.
        if let Expr::Name(key) = source
            && let Some(b) = self.locals.bindings.get_mut(key)
        {
            b.value.share_matrix();
        }
        let collection = self
            .expr(
                source,
                source.ordinal_range().as_ref(),
                Destination::Operand,
            )?
            .fixed()?;
        self.transfer(source, &collection, "comprehension")?;
        Ok(collection)
    }

    // A generator transfers its source once. A tuple pattern exposes its
    // disjoint fields without leaving a second binding for the whole item.
    fn bind_generator_item(
        &mut self,
        pattern: &instruction::GeneratorPattern,
        item: &Value,
        mut bound: Option<&mut usize>,
    ) -> Result<()> {
        pattern.fields(&item.kind)?;
        for (i, name) in pattern.names.iter().enumerate() {
            let value = if pattern.tuple {
                self.element(item, Some(i))?
            } else {
                item.clone()
            };
            if let Some(count) = bound.as_deref_mut() {
                self.bind(name, value, false, false)?;
                *count += 1;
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
        first: Option<&Value>,
        value: &Expr,
        items: &mut Vec<Value>,
    ) -> Result<bool> {
        let Some((step, rest)) = steps.split_first() else {
            let item = self.member(value, None, Destination::Operand)?;
            items
                .try_reserve(1)
                .map_err(|_| "comprehension capacity overflow")?;
            items.push(item);
            return Ok(true);
        };
        let (pattern, source) = match step {
            Clause::Generator(pattern, source) => (pattern, source),
            Clause::Filter(test) => {
                return match self
                    .receive(test, Some(&Kind::Bool), Destination::Operand)?
                    .boolean()
                {
                    Some(false) => Ok(true),
                    Some(true) => self.comprehension_items(rest, first, value, items),
                    None if self.checking() => Ok(false),
                    None => Err("unresolved comprehension predicate".into()),
                };
            }
            Clause::Define(stmt) => {
                let Form::Define { name, .. } = &stmt.form else {
                    return Err("missing collection binding".into());
                };
                let line = self.line;
                let last = self.locals.last.take();
                let facts = self.facts.clone();
                self.statement(stmt, None)?;
                let result = self.comprehension_items(rest, first, value, items);
                self.locals.bindings.remove(name);
                self.facts = facts;
                self.line = line;
                self.locals.last = last;
                return result;
            }
        };
        let inner;
        let collection = if let Some(first) = first {
            first
        } else {
            inner = self.generator_source(source)?;
            &inner
        };
        let Some(xs) = collection.items() else {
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
        let mut bound = 0;
        let mut known = true;
        for (i, x) in xs.iter().enumerate() {
            #[cfg(test)]
            if let Some(env) = self.environment {
                env.charge(1)?;
            }
            self.bind_generator_item(pattern, x, (i == 0).then_some(&mut bound))?;
            #[cfg(test)]
            let before = (items.len(), items.capacity());
            if !self.comprehension_items(rest, None, value, items)? {
                known = false;
                break;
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
        for name in pattern.names.iter().take(bound) {
            self.locals.bindings.remove(name);
        }
        Ok(known)
    }

    pub(super) fn range(
        &mut self,
        bounds: &[Expr],
        terminal: mech_syntax::document::CanonicalOperator,
        site: &instruction::Site<instruction::CheckedRange>,
        dest: Option<&Kind>,
    ) -> Result<Value> {
        use mech_syntax::document::CanonicalOperator::{RangeExclusive, RangeInclusive};
        if !matches!(terminal, RangeInclusive | RangeExclusive) || !matches!(bounds.len(), 2 | 3) {
            return Err("invalid range".into());
        }
        // Evaluate the increment in its source position, exactly once.
        let mut numbers = Vec::with_capacity(bounds.len());
        for bound in bounds {
            let value = self.expr(bound, None, Destination::Operand)?;
            if !matches!(value.kind, Kind::Numeric(_) | Kind::Any) {
                return Err("expected a numeric range endpoint".into());
            }
            numbers.push(
                value
                    .number()
                    .ok_or("expected a numeric range endpoint")?
                    .clone(),
            );
        }
        let expected = match dest {
            Some(Kind::Matrix(element, _)) => eval::numeric(element),
            _ => None,
        };
        let hint = numbers.iter().find_map(Number::kind).or(expected);
        let inputs = numbers
            .iter()
            .map(|n| n.resolved_kind(hint))
            .collect::<Result<Vec<_>>>()?;
        let mut repr = inputs[0].repr;
        for k in &inputs {
            if !k.unit.is_scalar() || !(k.repr.is_integer() || k.repr.is_float()) {
                return Err("invalid range endpoint kind".into());
            }
            repr = repr.promote(k.repr)?;
        }
        let k = NumericKind::scalar(repr);
        let values = numbers
            .iter()
            .map(|n| n.convert(&k, Destination::Initializer))
            .collect::<Result<Vec<_>>>()?;
        let elem = Box::new(Kind::Numeric(k));
        let inclusive = terminal == RangeInclusive;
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
                    Number::from_f32,
                )?,
                Repr::F64 => {
                    self.range_values(elem, &values, inclusive, Number::as_f64, Number::from_f64)?
                }
                Repr::U128 => self.range_values(
                    elem,
                    &values,
                    inclusive,
                    |n| u128::try_from(n.as_integer()?).ok(),
                    |i| Number::from_integer(i, repr),
                )?,
                _ => self.range_values(
                    elem,
                    &values,
                    inclusive,
                    |n| i128::try_from(n.as_integer()?).ok(),
                    |i| Number::from_integer(i, repr),
                )?,
            }
        };
        if self.recording && self.checking() {
            site.get_or_init(|| {
                Box::new(instruction::CheckedRange {
                    terminal,
                    inputs,
                    result: value.kind.clone(),
                })
            });
        }
        Ok(value)
    }

    fn range_values<T: mech_core::CanonicalRangeScalar>(
        &self,
        elem: Box<Kind>,
        bounds: &[Number],
        inclusive: bool,
        scalar: impl Fn(&Number) -> Option<T>,
        number: impl Fn(T) -> Result<Number>,
    ) -> Result<Value> {
        let read = |n: &Number| scalar(n).ok_or("invalid range endpoint");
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
            xs.push(Value::numeric(number(i)?));
            Ok::<_, String>(())
        })
        .map_err(|e| format!("invalid range: {e:?}"))?;
        Ok(Value {
            kind,
            data: Data::Items(xs),
        })
    }

    pub fn set_relation(&self, name: &str, a: &Value, b: &Value) -> Result<Value> {
        if !matches!((&a.kind, &b.kind), (Kind::Set(_), Kind::Set(_))) {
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

    pub fn project(
        &mut self,
        name: &str,
        member: &str,
        site: &instruction::Site<CheckedCall>,
    ) -> Result<Value> {
        let receiver = self.read(name)?;
        let mut choices = BTreeMap::new();
        for (key, symbol) in &self.module.symbols {
            if let Export::Function(f) = symbol
                && f.origin.rsplit('/').next() == Some(member)
                && f.signature.inputs.len() == 1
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
        if let Some(catalog) = &scope.distribution
            && let Ok(actual) = super::catalog::argument(&receiver)
        {
            for candidate in scope.names.receiver_members(
                catalog,
                Some(&actual),
                crate::ReceiverMemberQuery {
                    exact_name: Some(member),
                    ..Default::default()
                },
            ) {
                let Some(local) = candidate.visible_names.iter().find(|key| {
                    !self.module.symbols.contains_key(key.as_str())
                        && !self.locals.bindings.contains_key(key.as_str())
                        && !self.captures.contains_key(key.as_str())
                }) else {
                    continue;
                };
                match candidate.compatibility {
                    crate::ReceiverMemberCompatibility::Available {
                        resolution, rule, ..
                    } => {
                        selected.insert(candidate.canonical_name.clone(), (resolution, rule));
                        choices.insert(candidate.canonical_name, local.clone());
                    }
                    crate::ReceiverMemberCompatibility::Ambiguous(e) => return Err(e.to_string()),
                    _ => {}
                }
            }
        }
        if scope.distribution.is_none() {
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
        if member == "length"
            && matches!(receiver.kind, Kind::Set(_) | Kind::Matrix(..))
            && scope.prelude("sequence/length").is_some()
        {
            choices.insert("sequence/length".into(), "sequence/length".into());
        }
        if choices.len() != 1 {
            return Err(if choices.is_empty() {
                format!(
                    "source-semantics/unavailable-underscore-address: missing member {member} for {name}"
                )
            } else {
                format!(
                    "source-semantics/ambiguous-underscore-address: ambiguous {member}: {}",
                    choices.keys().cloned().collect::<Vec<_>>().join(", ")
                )
            });
        }
        let (origin, local) = choices.into_iter().next().unwrap();
        let args = [Expr::Name(name.into())];
        if let Some(resolved) = selected.remove(&origin) {
            self.call_with_receiver(
                &local,
                &args,
                &Default::default(),
                Some(site),
                Some((receiver, resolved)),
            )
        } else {
            self.checked_call(&local, &args, Some(site))
        }
    }
}
