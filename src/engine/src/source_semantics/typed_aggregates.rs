//! Linked aggregates use the document builder for layout, selection,
//! addressing and publication. Only the semantic kind of each cell is
//! needed here to select its numeric conversion.
use super::*;
use crate::draft16::{Extent, MatrixAxis, Number};
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, SourceSemanticError>;

pub(super) fn storage_key(kind: &Kind) -> Option<[u8; 32]> {
    if kind.has_nominal_payload() {
        // Include enclosing structure, type arguments and declaration origin.
        // A list of tickets and a ticket must never share a public key.
        let mut hash = Sha256::new();
        hash.update(b"mech-nominal-state-v1");
        hash.update(serde_json::to_vec(kind).expect("serializable checked nominal identity"));
        return Some(hash.finalize().into());
    }
    match kind {
        Kind::Numeric(k) if k.repr == Repr::Cr64 => Some(numeric_boundaries::complex_key(k)),
        Kind::Numeric(k) if !k.unit.is_scalar() || k.interval.is_some() => {
            Some(numeric_boundaries::unit_key(k))
        }
        Kind::Matrix(element, _) | Kind::Option(element) | Kind::Set(element) => {
            storage_key(element)
        }
        Kind::Map(k, v) if storage_key(k).is_some() || storage_key(v).is_some() => {
            let mut hash = Sha256::new();
            hash.update(b"mech-map-state-v1");
            hash.update(storage_key(k).unwrap_or_default());
            hash.update(storage_key(v).unwrap_or_default());
            Some(hash.finalize().into())
        }
        Kind::Tuple(fields) => {
            let mut hash = Sha256::new();
            hash.update(b"mech-tuple-state-v1");
            let mut semantic = false;
            for field in fields {
                let key = storage_key(field);
                semantic |= key.is_some();
                hash.update(key.unwrap_or_default());
            }
            semantic.then(|| hash.finalize().into())
        }
        Kind::Table(columns, _) | Kind::Record(columns)
            if columns.iter().any(|(_, k)| storage_key(k).is_some()) =>
        {
            let mut hash = Sha256::new();
            hash.update(if matches!(kind, Kind::Record(_)) {
                &b"mech-record-state-v1"[..]
            } else {
                &b"mech-table-state-v1"[..]
            });
            for (name, column) in columns {
                hash.update((name.len() as u64).to_le_bytes());
                hash.update(name.as_bytes());
                hash.update(storage_key(column).unwrap_or_default());
            }
            Some(hash.finalize().into())
        }
        _ => None,
    }
}

fn checked_matrix_schema(
    cell: &SchemaDraft,
    axes: &[Size],
    rank: usize,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft> {
    let extents = if axes.is_empty() {
        vec![None; rank]
    } else {
        axes.iter()
            .map(|axis| match axis {
                Size::Fixed(n) => Ok(Some(*n)),
                Size::Any => Ok(None),
                _ => Err(SourceSemanticError {
                    code: "source-semantics/missing-size-witness",
                    message: format!("unresolved matrix dimension {axis:?}"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                }),
            })
            .collect::<Result<Vec<_>>>()?
    };
    comprehension::matrix_schema(cell, &extents, syntax)
}

impl<'a> Inliner<'a, '_> {
    /// Keep the initializer's actual extents in its value and the declared
    /// axes in the retained slot. The seed never binds a turn-scoped axis.
    pub(super) fn retained_value(
        &mut self,
        name: &str,
        mut value: PendingValue,
        kind: &Kind,
    ) -> Result<PendingValue> {
        if let Kind::Matrix(_, axes) = kind
            && (axes.is_empty() || axes.contains(&Size::Any))
        {
            let source = self.builder.schema_draft_of(value)?;
            let SchemaBody::Matrix {
                element,
                dimensions,
            } = &source.body
            else {
                return Err(self.unsupported("missing matrix initializer"));
            };
            let cell =
                comprehension::canonical_component_schema_draft(&source, element, self.source)?;
            let target = checked_matrix_schema(&cell, axes, dimensions.len(), self.source)?;
            if source.as_ref() != &target {
                value = self.builder.emit_with_schema_draft(
                    "core/assign",
                    vec![value],
                    target,
                    self.source,
                    "state-seed",
                    Some(name.into()),
                );
            }
        }
        self.builder.event_state(name, value, self.source)
    }

    pub(super) fn initial_value(
        &mut self,
        module: &'a Module,
        scope: &Scope<'a>,
        locals: &Locals<'a>,
        expr: &'a Expr,
        checked: &'a crate::draft16::CheckedValue,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let mut graph = Scalars {
            depth: 0,
            builder: &mut self.builder,
            aggregates: Some(scope),
            program: self.modules,
            syntax: self.source,
            remaining: &mut self.remaining,
        };
        graph.checked_value(module, locals, expr, checked, slots)
    }
}

impl Scalars<'_> {
    fn arithmetic_operand(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        kind: &Kind,
        slots: &tick::Slots<'_>,
    ) -> Result<Scalar> {
        if let Kind::Matrix(element, _) = kind {
            let edge = self.aggregate(module, locals, expr, kind, slots)?;
            Ok(Scalar::stored(edge, self.numeric(element)?))
        } else {
            self.expression_in(module, locals, expr, self.depth, slots)
        }
    }

    /// Matrix layout comes from the actual edge, never from a destination
    /// axis. Preserve the producer's representation until after arithmetic.
    pub(super) fn store_matrix(
        &mut self,
        edge: PendingValue,
        source: &Kind,
        target: &Kind,
    ) -> Result<PendingValue> {
        if source == target {
            return Ok(edge);
        }
        let (Kind::Matrix(a, actual), Kind::Matrix(b, axes)) = (source, target) else {
            return Err(self.error("expected a checked matrix"));
        };
        // A symbolic or unranked source may already have constant axes
        // on this edge. Only producer metadata can discharge a live check.
        let physical;
        let actual = if !axes.is_empty()
            && (actual.is_empty()
                || actual.iter().zip(axes).any(|(from, to)| {
                    matches!(to, Size::Fixed(_)) && !matches!(from, Size::Fixed(_))
                })) {
            physical = self.matrix_axes(edge)?;
            &physical
        } else {
            actual
        };
        if !axes.is_empty()
            && (axes.len() != actual.len()
                || actual
                    .iter()
                    .zip(axes)
                    .any(|(a, b)| matches!((a,b),(Size::Fixed(x),Size::Fixed(y)) if x!=y)))
        {
            return Err(SourceSemanticError {
                code: "source-semantics/shape-mismatch",
                message: format!("matrix shape mismatch: expected {axes:?}, got {actual:?}"),
                anchor: SourceSemanticAnchor::for_node(self.syntax),
            });
        }
        let mut checks = Vec::new();
        for (axis, (from, to)) in actual.iter().zip(axes).enumerate() {
            if let Size::Fixed(width) = to
                && !matches!(from, Size::Fixed(_))
            {
                checks.push((
                    Extent::InputAxis(0, MatrixAxis::new(&[], axis)),
                    Extent::Constant(*width),
                ));
            }
        }
        let edge = if checks.is_empty() {
            edge
        } else {
            self.ordered_value(|frame| {
                frame.check_extents(&checks, &[edge], None)?;
                Ok(edge)
            })?
        };
        if a == b {
            return Ok(edge);
        }
        let (Kind::Numeric(a), Kind::Numeric(b)) = (&**a, &**b) else {
            return Err(self.error("a change of matrix element kind"));
        };
        if a.repr.is_complex()
            || b.repr.is_complex()
            || a.unit != b.unit
            || b.interval.is_some() && a.interval != b.interval
        {
            return self.convert_lanes(edge, a, b, Destination::Assignment);
        }
        let k = b
            .repr
            .builtin()
            .and_then(builtin_schema)
            .ok_or_else(|| self.error("unsupported matrix representation"))?;
        let result =
            self.builder
                .conform_matrix_block(edge, &builtin_schema_draft(k), self.syntax, true)?;
        let result = if a.repr != b.repr {
            self.builder.require_finite(result, self.syntax)?
        } else {
            result
        };
        Ok(result)
    }

    pub(super) fn convert_lanes(
        &mut self,
        edge: PendingValue,
        from: &NumericKind,
        to: &NumericKind,
        site: Destination,
    ) -> Result<PendingValue> {
        if from.repr == Repr::F64 && to.repr == Repr::F64 && to.interval.is_none() {
            return Ok(self.convert(Scalar::stored(edge, from), to, site)?.edge());
        }
        if from.repr == Repr::U16
            && to.repr == Repr::U16
            && from.unit.same_dimension(&to.unit)
            && to.interval.is_none()
        {
            let ratio = from.unit.scale() / to.unit.scale();
            let mut args = vec![edge];
            for n in [ratio.numer(), ratio.denom()] {
                let n = u64::try_from(n)
                    .map_err(|_| self.error("unit scale outside the u64 ratio domain"))?;
                args.push(
                    self.builder
                        .constant(BuiltinSchema::U64, ValueDataDraft::U64(n)),
                );
            }
            let schema = self.builder.schema_draft_of(edge)?.as_ref().clone();
            return Ok(self.builder.emit_with_schema_draft(
                "core/rescale-u16",
                args,
                schema,
                self.syntax,
                "conversion",
                None,
            ));
        }
        let axes = self.matrix_axes(edge)?;
        self.map_fixed(&axes, to.repr, |frame, i| {
            let value = frame.lane(edge, i, from)?;
            Ok(frame.convert(value, to, site)?.edge())
        })
    }

    pub(super) fn lane(
        &mut self,
        edge: PendingValue,
        ordinal: PendingValue,
        kind: &NumericKind,
    ) -> Result<Scalar> {
        Ok(Scalar::stored(self.lane_edge(edge, ordinal)?, kind))
    }

    pub(super) fn lane_edge(
        &mut self,
        edge: PendingValue,
        ordinal: PendingValue,
    ) -> Result<PendingValue> {
        if matches!(
            self.builder.schema_draft_of(edge)?.body,
            SchemaBody::Matrix { .. }
        ) {
            self.builder
                .select_values(edge, vec![Some(ordinal)], self.syntax)
        } else {
            Ok(edge)
        }
    }

    /// Specialize scalar-only kernels in physical order, never assuming that
    /// a capacity or a destination supplies a producer's missing extent.
    pub(super) fn map_fixed(
        &mut self,
        axes: &[Size],
        repr: Repr,
        mut apply: impl FnMut(&mut Self, PendingValue) -> Result<PendingValue>,
    ) -> Result<PendingValue> {
        let [Size::Fixed(h), Size::Fixed(w)] = axes else {
            return Err(self.error("scalar-only operation on a live matrix extent"));
        };
        let count = h
            .checked_mul(*w)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| self.error("matrix extent overflow"))?;
        *self.remaining = self
            .remaining
            .checked_sub(count)
            .ok_or_else(|| self.error("excessive matrix specialization"))?;
        let schema = self.scalar_schema(repr);
        if count == 0 {
            return Ok(self.builder.constant_draft(
                SchemaDraft {
                    body: SchemaBody::Matrix {
                        element: Box::new(schema.body),
                        dimensions: Box::new([
                            DimensionExpr::Constant(*h),
                            DimensionExpr::Constant(*w),
                        ]),
                    },
                    ..schema
                },
                ValueDataDraft::Matrix(Box::new([])),
            ));
        }
        let mut cells = vec![vec![None; *w as usize]; *h as usize];
        for j in 0..count {
            let i = self
                .builder
                .constant(BuiltinSchema::U64, ValueDataDraft::U64(j as u64 + 1));
            cells[j % *h as usize][j / *h as usize] = Some(apply(self, i)?);
        }
        self.builder
            .assemble_matrix(cells, Some(&schema), false, self.syntax)
    }

    pub(super) fn matrix_axes(&self, edge: PendingValue) -> Result<Vec<Size>> {
        let schema = self.builder.schema_draft_of(edge)?;
        let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
            return Err(self.error("missing matrix extent"));
        };
        Ok(dimensions
            .iter()
            .map(
                |d| match mech_core::normalize_dimension(d, schema.dimension_parameters.len()) {
                    Ok(DimensionExpr::Constant(n)) => Size::Fixed(n),
                    _ => Size::Any,
                },
            )
            .collect())
    }

    /// Read an axis from its producer. A sequence length is an axis only
    /// when every other dimension is one.
    fn axis_extent(
        &mut self,
        mut row: PendingValue,
        position: &MatrixAxis,
    ) -> Result<PendingValue> {
        for &member in &position.members {
            row = self.tuple_member(row, member)?;
        }
        let axis = position.axis;
        let axes = self.matrix_axes(row)?;
        let n = axes
            .get(axis)
            .ok_or_else(|| self.error("missing matrix axis"))?;
        if let Size::Fixed(n) = n {
            return Ok(self
                .builder
                .constant(BuiltinSchema::U64, ValueDataDraft::U64(*n)));
        }
        if axes
            .iter()
            .enumerate()
            .any(|(i, n)| i != axis && *n != Size::Fixed(1))
        {
            let ordinal = self
                .builder
                .constant(BuiltinSchema::U64, ValueDataDraft::U64(axis as u64 + 1));
            return self.builder.emit_checked_operation(
                "core/matrix-extent",
                vec![row, ordinal],
                builtin_schema_draft(BuiltinSchema::U64),
                self.syntax,
                "extent",
                None,
            );
        }
        self.builder.sequence_length(row, self.syntax)
    }

    fn extent_value(
        &mut self,
        extent: &Extent,
        inputs: &[Operand<'_>],
        result: Option<PendingValue>,
    ) -> Result<PendingValue> {
        let get = |i: usize| match inputs.get(i) {
            Some(Operand::Numeric(edge, _) | Operand::Value(edge)) => Ok(*edge),
            _ => Err(self.error("missing size witness edge")),
        };
        match extent {
            Extent::Scalar(i) => get(*i),
            Extent::InputAxis(i, axis) => self.axis_extent(get(*i)?, axis),
            Extent::ResultAxis(axis) => self.axis_extent(
                result.ok_or_else(|| self.error("missing result extent"))?,
                axis,
            ),
            Extent::Constant(n) => Ok(self
                .builder
                .constant(BuiltinSchema::U64, ValueDataDraft::U64(*n))),
            Extent::Computed(operation, terms) => {
                let operation = operation.name();
                let left = self.extent_value(&terms[0], inputs, result)?;
                let right = self.extent_value(&terms[1], inputs, result)?;
                let (args, schema) = self
                    .builder
                    .resolve_maintained_call(operation, vec![left, right], self.syntax)?
                    .ok_or_else(|| self.error(format!("missing extent operation {operation}")))?;
                self.builder.emit_checked_operation(
                    operation,
                    args,
                    schema,
                    self.syntax,
                    "extent",
                    None,
                )
            }
        }
    }

    pub(super) fn check_extents(
        &mut self,
        checks: &[(Extent, Extent)],
        inputs: &[PendingValue],
        result: Option<PendingValue>,
    ) -> Result<()> {
        if checks.is_empty() {
            return Ok(());
        }
        self.emit_extents(
            checks.iter().map(|(a, b)| (a, b)),
            &inputs
                .iter()
                .copied()
                .map(Operand::Value)
                .collect::<Vec<_>>(),
            result,
        )
    }

    pub(super) fn check_arguments(
        &mut self,
        checks: &crate::draft16::SizeChecks,
        inputs: &[Operand<'_>],
        result: Option<PendingValue>,
    ) -> Result<()> {
        self.emit_extents(checks.pairs().map_err(|e| self.error(e))?, inputs, result)
    }

    fn emit_extents<'a>(
        &mut self,
        checks: impl IntoIterator<Item = (&'a Extent, &'a Extent)>,
        inputs: &[Operand<'_>],
        result: Option<PendingValue>,
    ) -> Result<()> {
        for (a, b) in checks {
            let left = self.extent_value(a, inputs, result)?;
            let right = self.extent_value(b, inputs, result)?;
            if left != right {
                let value = self.builder.emit_resolved_comparison(
                    CanonicalOperator::EqualTo,
                    [left, right],
                    self.syntax,
                )?;
                self.builder
                    .lexical_assertion(value, "row-width".to_owned(), self.syntax)?;
            }
        }
        Ok(())
    }

    fn tuple_member(&mut self, tuple: PendingValue, member: usize) -> Result<PendingValue> {
        let ordinal = self
            .builder
            .constant(BuiltinSchema::U64, ValueDataDraft::U64(member as u64 + 1));
        self.builder
            .select_values(tuple, vec![Some(ordinal)], self.syntax)
    }

    /// Reuse one producer edge. Its physical schema cannot distinguish
    /// two positions with different units and the same representation.
    fn store_member(&mut self, edge: PendingValue, from: &Kind, to: &Kind) -> Result<PendingValue> {
        if from == to {
            return Ok(edge);
        }
        match (from, to) {
            (Kind::Numeric(a), Kind::Numeric(b)) => Ok(self
                .convert(Scalar::stored(edge, a), b, Destination::Assignment)?
                .edge()),
            (Kind::Matrix(..), Kind::Matrix(..)) => self.store_matrix(edge, from, to),
            (Kind::Matrix(a, _), Kind::Set(b)) if a == b && !a.affine() => {
                let target = self.cell_schema(to)?;
                self.builder.conform_schema_draft(
                    edge,
                    &target,
                    self.syntax,
                    "source-semantics/incompatible-set-element-kind",
                    "incompatible set element",
                )
            }
            (Kind::Option(a), Kind::Option(b)) => {
                self.store_optional_payload(edge, a, b, Destination::Assignment)
            }
            (Kind::Tuple(a), Kind::Tuple(b)) if a.len() == b.len() => {
                *self.remaining = self
                    .remaining
                    .checked_sub(a.len())
                    .ok_or_else(|| self.error("excessive tuple specialization"))?;
                let mut members = Vec::with_capacity(a.len());
                for (i, (source, dest)) in a.iter().zip(b).enumerate() {
                    let item = self.tuple_member(edge, i)?;
                    members.push(self.store_member(item, source, dest)?);
                }
                self.builder.pack_tuple(members, self.syntax)
            }
            _ => Err(self.error("a change of aggregate storage kind")),
        }
    }

    pub(super) fn aggregate(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        kind: &Kind,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let scope = self
            .aggregates
            .ok_or_else(|| self.error("missing aggregate scope"))?;
        match (expr, kind) {
            (
                Expr::Tag {
                    name,
                    checked,
                    value,
                    ..
                },
                Kind::Enum { .. } | Kind::Atom(_) | Kind::Tuple(_),
            ) => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("missing tag constructor"))?;
                let payload = value
                    .as_deref()
                    .zip(plan.payload.as_ref())
                    .map(|(x, k)| self.value(module, locals, x, k, Destination::Initializer, slots))
                    .transpose()?;
                self.builder.pack_tag(
                    &plan.tag,
                    payload,
                    checked.source.as_ref().unwrap_or(self.syntax),
                    name,
                )
            }
            (_, Kind::Bool) => self.boolean(module, locals, expr, self.depth, slots),
            (Expr::Set(entries), Kind::Set(element)) => {
                let values = entries
                    .iter()
                    .map(|e| {
                        self.value(module, locals, e, element, Destination::Initializer, slots)
                            .map(Some)
                    })
                    .collect::<Result<Vec<_>>>()?;
                self.builder.pack_set(values, self.syntax)
            }
            (Expr::Map { entries, .. }, Kind::Map(k, v)) => {
                let values = entries
                    .iter()
                    .map(|(key, value)| {
                        let a =
                            self.value(module, locals, key, k, Destination::Initializer, slots)?;
                        let b =
                            self.value(module, locals, value, v, Destination::Initializer, slots)?;
                        Ok((a, b))
                    })
                    .collect::<Result<Vec<_>>>()?;
                self.builder.pack_map(values, self.syntax)
            }
            (Expr::Tuple(entries), Kind::Tuple(fields)) if entries.len() == fields.len() => {
                let members = entries
                    .iter()
                    .zip(fields)
                    .map(|(entry, field)| {
                        self.value(
                            module,
                            locals,
                            entry,
                            field,
                            Destination::Initializer,
                            slots,
                        )
                    })
                    .collect::<Result<Vec<_>>>()?;
                self.builder.pack_tuple(members, self.syntax)
            }
            (Expr::Record(entries), Kind::Record(fields)) => {
                let mut members = Vec::with_capacity(fields.len());
                for (key, expr) in entries {
                    let (_, field) = fields
                        .iter()
                        .find(|(name, _)| name == key)
                        .ok_or_else(|| self.error("unknown record field"))?;
                    let value =
                        self.value(module, locals, expr, field, Destination::Initializer, slots)?;
                    members.push((key.clone(), value));
                }
                self.builder.pack_record(members, self.syntax)
            }
            (Expr::Field(_, _, site) | Expr::Index(_, _, site), _)
                if site
                    .get()
                    .is_some_and(|selection| selection.indices.is_none()) =>
            {
                let (value, source) = self.select_cell(module, locals, expr, slots)?;
                self.store_member(value, source, kind)
            }
            (Expr::Call(..) | Expr::Project(..), _) if !matches!(kind, Kind::Option(_)) => {
                let (edge, result) = self.invocation(module, locals, expr, slots)?;
                self.store_member(edge, result, kind)
            }
            (_, Kind::Option(_)) => {
                self.optional_store(module, locals, expr, kind, Destination::Initializer, slots)
            }
            (Expr::Name(name), _) => match scope.get(name.as_str()) {
                Some(Operand::Numeric(edge, actual)) if *actual == kind => Ok(*edge),
                Some(Operand::Numeric(edge, Kind::Table(source, Size::Fixed(rows))))
                    if matches!(kind, Kind::Table(..)) =>
                {
                    let count = usize::try_from(*rows)
                        .ok()
                        .and_then(|n| n.checked_mul(source.len()))
                        .ok_or_else(|| self.error("table projection overflow"))?;
                    *self.remaining = self
                        .remaining
                        .checked_sub(count)
                        .ok_or_else(|| self.error("excessive table specialization"))?;
                    // Project each column once. Row indices refer to the same
                    // checked, immutable source edge throughout this store.
                    let columns = source
                        .iter()
                        .map(|(key, _)| self.builder.select_field(*edge, key, self.syntax))
                        .collect::<Result<Vec<_>>>()?;
                    let mut values = Vec::new();
                    for i in 1..=*rows {
                        let index = self
                            .builder
                            .constant(BuiltinSchema::U64, ValueDataDraft::U64(i));
                        let cells = columns
                            .iter()
                            .map(|column| {
                                self.builder
                                    .select_values(*column, vec![Some(index)], self.syntax)
                            })
                            .collect::<Result<Vec<_>>>()?;
                        values.push(cells);
                    }
                    self.store_table(module, source, values, kind)
                }
                Some(Operand::Numeric(edge, actual)) => self.store_member(*edge, actual, kind),
                _ => Err(self.error("a change of aggregate storage kind")),
            },
            (Expr::Axis(base, axis, index, site), Kind::Matrix(..)) => {
                let plan = site
                    .get()
                    .ok_or_else(|| self.error("unchecked matrix axis"))?;
                let data = self.aggregate(module, locals, base, &plan.base, slots)?;
                let i = self.index_ordinal(module, locals, index, slots)?;
                let mut selectors = vec![None; 2];
                selectors[*axis] = Some(i);
                let result = self.builder.select_values(data, selectors, self.syntax)?;
                self.store_matrix(result, &plan.result, kind)
            }
            (Expr::Binary(start, op, end, checked), Kind::Matrix(..))
                if matches!(op.as_str(), "..=" | "..") =>
            {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("missing range decision"))?;
                let Kind::Matrix(element, _) = &plan.result else {
                    return Err(self.error("a range must produce a matrix"));
                };
                let bounds = [start, end]
                    .into_iter()
                    .map(|x| self.cell(module, locals, x, element, Destination::Initializer, slots))
                    .collect::<Result<Vec<_>>>()?;
                let terminal = if op == "..=" {
                    CanonicalOperator::RangeInclusive
                } else {
                    CanonicalOperator::RangeExclusive
                };
                let edge = self.builder.emit_range(self.syntax, bounds, terminal)?;
                self.store_matrix(edge, &plan.result, kind)
            }
            (Expr::Index(base, idx, site), Kind::Matrix(..)) => {
                let plan = site
                    .get()
                    .ok_or_else(|| self.error("unchecked matrix selection"))?;
                let index_kind = plan
                    .indices
                    .as_ref()
                    .ok_or_else(|| self.error("missing gather indices"))?;
                let data = self.aggregate(module, locals, base, &plan.base, slots)?;
                let indices = self.aggregate(module, locals, idx, index_kind, slots)?;
                // Flat access produces a column. Preserve the index axes on
                // the resulting edge, including when it enters retained state.
                let row = |k: &Kind| matches!(k, Kind::Matrix(_, axes) if matches!(axes.as_slice(), [Size::Fixed(1), _]));
                let edge = if row(&plan.result) && row(&plan.base) {
                    self.builder
                        .select_values(data, vec![None, Some(indices)], self.syntax)?
                } else {
                    let flat =
                        self.builder
                            .select_values(data, vec![Some(indices)], self.syntax)?;
                    if row(&plan.result) {
                        self.builder.transpose_value(flat, self.syntax)?
                    } else if matches!(&plan.result,Kind::Matrix(_, axes) if matches!(axes.as_slice(), [_, Size::Fixed(1)]))
                    {
                        flat
                    } else {
                        return Err(self.error("a gather requiring a rectangular reshape"));
                    }
                };
                self.store_matrix(edge, &plan.result, kind)
            }
            (Expr::Binary(left, _, right, resolved), Kind::Matrix(..)) => {
                let checked = resolved
                    .get()
                    .ok_or_else(|| self.error("an unchecked matrix operation"))?;
                let Some(CheckedOperation::Arithmetic(operator, plan)) = &checked.operation else {
                    return Err(self.error("missing matrix lane plan"));
                };
                let a = self.arithmetic_operand(module, locals, left, &checked.left, slots)?;
                let b = self.arithmetic_operand(module, locals, right, &checked.right, slots)?;
                let result = self.lower_binary(a, b, *operator, plan)?.edge();
                self.store_matrix(result, &checked.result, kind)
            }
            (
                Expr::Comprehension {
                    checked,
                    source,
                    value,
                    name,
                    guard,
                },
                Kind::Matrix(..),
            ) => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("missing checked iteration"))?;
                let raw = self.value(
                    module,
                    locals,
                    source,
                    &plan.source,
                    Destination::Operand,
                    slots,
                )?;
                let result = self.iteration(
                    module,
                    locals,
                    slots,
                    plan,
                    raw,
                    name,
                    guard.as_deref(),
                    value,
                    self.builder.collection_identities,
                )?;
                // A filter's physical yield count, not the generator's
                // capacity, must satisfy the receiving declaration.
                let Kind::Matrix(k, _) = &plan.result else {
                    unreachable!()
                };
                let produced = Kind::Matrix(k.clone(), self.matrix_axes(result)?);
                self.store_matrix(result, &produced, kind)
            }
            (Expr::Matrix(rows), Kind::Matrix(element, _)) => {
                // Use the document assembler's physical result. The destination
                // can have any number of open axes and is checked afterwards.
                let value = if rows.first().is_none_or(|row| row.is_empty()) {
                    let empty = Kind::Matrix(
                        element.clone(),
                        vec![Size::Fixed(rows.len().max(1) as u64), Size::Fixed(0)],
                    );
                    self.builder.constant_exact(
                        self.cell_schema(&empty)?.body,
                        ValueDataDraft::Matrix(Box::new([])),
                    )
                } else {
                    let schema = self.cell_schema(element)?;
                    let mut cells = Vec::with_capacity(rows.len());
                    for row in rows {
                        let mut values = Vec::with_capacity(row.len());
                        for cell in row {
                            values.push(Some(self.cell(
                                module,
                                locals,
                                cell,
                                element,
                                Destination::Initializer,
                                slots,
                            )?));
                        }
                        cells.push(values);
                    }
                    self.builder
                        .assemble_matrix(cells, Some(&schema), false, self.syntax)?
                };
                let produced = Kind::Matrix(element.clone(), self.matrix_axes(value)?);
                self.store_matrix(value, &produced, kind)
            }
            (
                Expr::Table {
                    columns: source,
                    rows,
                },
                Kind::Table(columns, _),
            ) => {
                let mut values = Vec::new();
                for row in rows {
                    if row.len() != columns.len() {
                        return Err(self.error("inconsistent table row width"));
                    }
                    let mut cells = Vec::new();
                    for (cell, (_, kind)) in row.iter().zip(source) {
                        cells.push(self.cell(
                            module,
                            locals,
                            cell,
                            kind,
                            Destination::Column,
                            slots,
                        )?);
                    }
                    values.push(cells);
                }
                self.store_table(module, source, values, kind)
            }
            _ => Err(self.error("an unsupported aggregate expression")),
        }
    }

    /// Materialize each argument once at its checked parameter. A row
    /// comprehension driven by its own indices and guarded by a peer
    /// mask is exactly ordinary rectangular selection. The mask producer
    /// owns the live population, even for an empty result.
    pub(super) fn iteration(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        slots: &tick::Slots<'_>,
        plan: &crate::draft16::CheckedIteration,
        source: PendingValue,
        name: &str,
        guard: Option<&Expr>,
        value: &Expr,
        erase_identity: bool,
    ) -> Result<PendingValue> {
        let (Kind::Matrix(input, _), Kind::Matrix(output, _)) = (&plan.source, &plan.result) else {
            return Err(self.error("expected matrix generator and yield"));
        };
        let syntax = self.syntax;
        self.builder.resolved_row(source, syntax, |builder, item| {
            let mut scope = self.aggregates.cloned().unwrap_or_default();
            let mut locals = locals.clone();
            scope.insert(name, Operand::Numeric(item, input));
            if let Some(scalar) = Scalar::declared(item, input) {
                locals.insert(name, scalar);
            }
            let mut body = Scalars {
                builder,
                depth: self.depth,
                aggregates: Some(&scope),
                program: self.program,
                syntax,
                remaining: self.remaining,
            };
            let test = guard
                .map(|g| body.boolean(module, &locals, g, body.depth, slots))
                .transpose()?
                .map(|edge| (body.builder.nodes.len(), edge));
            let result = body.value(module, &locals, value, output, Destination::Operand, slots)?;
            let result = if erase_identity {
                body.builder.elide_integer_identity(result)
            } else {
                result
            };
            Ok((test, result))
        })
    }
}

impl<'a> Inliner<'a, '_> {
    pub(super) fn update_numeric_place(
        &mut self,
        module: &Module,
        scope: &mut Scope<'a>,
        locals: &mut Locals<'a>,
        target: &'a Expr,
        op: &str,
        rhs: &Expr,
        checked: Option<&crate::draft16::CheckedBinary>,
    ) -> Result<Option<Operand<'a>>> {
        let root = match target {
            Expr::Name(name) => name.as_str(),
            _ => address(target).map(|(root, _, _)| root).unwrap_or_default(),
        };
        let Some(Operand::Numeric(current, kind)) = scope.get(root).copied() else {
            return Ok(None);
        };
        let Some(&id) = self.retained.get(root) else {
            return Err(self.unsupported("an update without a retained owner"));
        };
        let mut graph = Scalars {
            depth: 0,
            builder: &mut self.builder,
            aggregates: Some(scope),
            program: self.modules,
            syntax: self.source,
            remaining: &mut self.remaining,
        };
        let value = graph.updated_value(
            module,
            locals,
            target,
            op,
            rhs,
            current,
            kind,
            &BTreeMap::new(),
            checked,
        )?;
        let writer = graph.builder.states[id as usize].producer_node;
        graph.builder.nodes[writer as usize].inputs[0] = value;
        if let Some(scalar) = Scalar::declared(value, kind) {
            locals.insert(root, scalar);
        }
        let next = Operand::Numeric(value, kind);
        scope.insert(root, next);
        Ok(Some(next))
    }
}

/// Matrix cells and both table cell spellings share a single ordinal edge.
/// A table update also needs its parent to write the changed column back.
struct CellAddress<'a> {
    kind: &'a Kind,
    column: PendingValue,
    ordinal: PendingValue,
    parent: Option<(PendingValue, &'a str)>,
}

pub(super) fn address(expr: &Expr) -> Option<(&str, Option<&str>, &Expr)> {
    let (base, field, index) = match expr {
        Expr::Index(base, index, _) => match base.as_ref() {
            Expr::Field(parent, key, _) => (parent, Some(key.as_str()), index),
            _ => (base, None, index),
        },
        Expr::Field(base, key, _) if let Expr::Index(parent, index, _) = base.as_ref() => {
            (parent, Some(key.as_str()), index)
        }
        _ => return None,
    };
    let Expr::Name(name) = base.as_ref() else {
        return None;
    };
    Some((name, field, index))
}

impl<'g> Scalars<'g> {
    /// Each occurrence captures a new candidate matrix. A later occurrence
    /// sees the stored lane, including rounding. The selector and RHS are
    /// evaluated outside the loop and are stable through all the updates.
    fn fold_scatter(
        &mut self,
        current: PendingValue,
        index: PendingValue,
        right: Scalar,
        rhs_kind: &Kind,
        k: &NumericKind,
        operator: CanonicalOperator,
        plan: &mech_core::type_system::quantity::ResolvedBinary<Number>,
    ) -> Result<PendingValue> {
        // A scalar broadcasts. A row must supply exactly one lane
        // for each occurrence, even when some ordinals repeat.
        if matches!(rhs_kind, Kind::Matrix(..)) {
            let a = self.matrix_axes(index)?;
            let b = self.matrix_axes(right.edge())?;
            if a.len() != b.len() {
                return Err(self.error("selector and update ranks differ"));
            }
            for (i, (x, y)) in a.iter().zip(&b).enumerate() {
                if !matches!((x, y), (Size::Fixed(m), Size::Fixed(n)) if m == n) {
                    self.check_extents(
                        &[(
                            Extent::InputAxis(0, MatrixAxis::new(&[], i)),
                            Extent::InputAxis(1, MatrixAxis::new(&[], i)),
                        )],
                        &[index, right.edge()],
                        None,
                    )?;
                }
            }
        }
        let schema = self.builder.schema_draft_of(current)?;
        let syntax = self.syntax;
        self.builder
            .ordered_fold(index, current, &schema, syntax, |builder, state, pos| {
                let ordinal = builder.select_values(index, vec![Some(pos)], syntax)?;
                let (old, _, selectors, operation) = builder.document_assignment_selection(
                    state,
                    vec![Some(ordinal)],
                    syntax,
                    true,
                )?;
                let mut step = Scalars {
                    builder,
                    depth: self.depth,
                    syntax,
                    program: self.program,
                    remaining: self.remaining,
                    aggregates: None,
                };
                let old = old.ok_or_else(|| step.error("missing scatter accumulator"))?;
                let rhs = match rhs_kind {
                    Kind::Matrix(element, _) => {
                        step.lane(right.edge(), pos, step.numeric(element)?)?
                    }
                    _ => right,
                };
                let value = step.lower_binary(Scalar::stored(old, k), rhs, operator, plan)?;
                let stored = step.convert(value, k, Destination::Compound)?.edge();
                Ok(step.builder.emit_addressed_update(
                    state,
                    stored,
                    selectors,
                    operation,
                    schema.clone(),
                    syntax,
                ))
            })
    }

    /// Use the maintained addressed kernel only when it implements the
    /// complete lane plan. Never gather the left side before a compound write.
    fn matrix_update(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        target: &Expr,
        op: &str,
        rhs: &Expr,
        current: PendingValue,
        kind: &Kind,
        slots: &super::tick::Slots<'_>,
        checked: Option<&crate::draft16::CheckedBinary>,
    ) -> Result<Option<PendingValue>> {
        let Kind::Matrix(element, _) = kind else {
            return Ok(None);
        };
        let (selector, target_kind) = match target {
            Expr::Name(_) => (None, kind),
            Expr::Index(_, key, site)
                if let Some(plan) = site.get()
                    && let Some(indices) = plan.indices.as_ref() =>
            {
                let edge = self.aggregate(module, locals, key, indices, slots)?;
                (Some(edge), &plan.result)
            }
            _ => return Ok(None),
        };
        let update = if op == "=" {
            None
        } else {
            let proof = checked.ok_or_else(|| self.error("missing matrix update plan"))?;
            let Some(CheckedOperation::Arithmetic(operator, plan)) = &proof.operation else {
                return Err(self.error("missing checked matrix arithmetic"));
            };
            let right = self.arithmetic_operand(module, locals, rhs, &proof.right, slots)?;
            let Some(index) = selector else {
                let left = Scalar::stored(current, self.numeric(element)?);
                let result = self.lower_binary(left, right, *operator, plan)?;
                return self
                    .store_matrix(result.edge(), &proof.result, kind)
                    .map(Some);
            };
            // Keep the direct kernel for homogeneous additions and subtractions.
            // A fallible conversion of a later RHS lane must not run before an
            // earlier accumulator check.
            let k = self.numeric(element)?;
            let result = plan
                .result
                .kind()
                .ok_or_else(|| self.error("missing matrix result"))?;
            if !matches!(
                operator,
                CanonicalOperator::Add | CanonicalOperator::Subtract
            ) || plan.steps != [mech_core::type_system::quantity::OperandStep::Keep; 2]
                || !k.repr.is_float()
                || k != result
                || k.interval.is_some()
                || !plan.residual.is_scalar()
                || !matches!(proof.right, Kind::Matrix(..))
            {
                return self
                    .ordered_value(|frame| {
                        frame.fold_scatter(current, index, right, &proof.right, k, *operator, plan)
                    })
                    .map(Some);
            }
            let name = operator_name(*operator).0;
            self.builder.verify_resolved_operator(name, self.syntax)?;
            Some((name, right.edge()))
        };
        let Some(index) = selector else {
            return self
                .aggregate(module, locals, rhs, target_kind, slots)
                .map(Some);
        };
        let (_, _, selectors, operation) = self.builder.document_assignment_selection(
            current,
            vec![Some(index)],
            self.syntax,
            false,
        )?;
        let Some((arithmetic, replacement)) = update else {
            let replacement = self.aggregate(module, locals, rhs, target_kind, slots)?;
            let output = self.builder.schema_draft_of(current)?;
            return Ok(Some(self.builder.emit_addressed_update(
                current,
                replacement,
                selectors,
                operation,
                output,
                self.syntax,
            )));
        };
        self.builder
            .emit_resolved_indexed_compound(
                current,
                replacement,
                selectors,
                operation,
                arithmetic,
                self.syntax,
            )
            .map(Some)
    }

    pub(super) fn updated_value(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        target: &Expr,
        op: &str,
        rhs: &Expr,
        current: PendingValue,
        kind: &Kind,
        slots: &super::tick::Slots<'_>,
        checked: Option<&crate::draft16::CheckedBinary>,
    ) -> Result<PendingValue> {
        if let Some(next) = self.matrix_update(
            module, locals, target, op, rhs, current, kind, slots, checked,
        )? {
            return Ok(next);
        }
        if op == "="
            && matches!(target, Expr::Name(_))
            && matches!(
                kind,
                Kind::Option(_)
                    | Kind::Record(_)
                    | Kind::Table(..)
                    | Kind::Tuple(_)
                    | Kind::Atom(_)
                    | Kind::Enum { .. }
            )
        {
            return self.value(module, locals, rhs, kind, Destination::Assignment, slots);
        }
        if matches!(kind, Kind::Nominal { .. }) {
            if op != "=" {
                return Err(self.error("nominal values require whole-value replacement"));
            }
            return self.value(module, locals, rhs, kind, Destination::Assignment, slots);
        }
        let mut layers = Vec::new();
        let (old, destination) = if matches!(kind, Kind::Numeric(_) | Kind::Bool) {
            (Some(current), kind)
        } else {
            let cell = self.cell_address(module, locals, target, slots)?;
            if let Some((table, key)) = cell.parent {
                let field = self
                    .builder
                    .constant_exact(SchemaBody::Id, ValueDataDraft::Id(mech_core::hash_str(key)));
                layers.push((table, vec![field], "core/assign/collection-entry"));
            }
            let (old, _, selectors, operation) = self.builder.document_assignment_selection(
                cell.column,
                vec![Some(cell.ordinal)],
                self.syntax,
                op != "=",
            )?;
            layers.push((cell.column, selectors, operation));
            (old, cell.kind)
        };
        let mut value = if op == "=" {
            self.cell(
                module,
                locals,
                rhs,
                destination,
                Destination::Assignment,
                slots,
            )?
        } else {
            let k = self.numeric(destination)?;
            let old = old.ok_or_else(|| self.error("missing compound update operand"))?;
            let operand = self.expression_in(module, locals, rhs, 0, slots)?;
            let Some(CheckedOperation::Arithmetic(operator, plan)) =
                checked.and_then(|p| p.operation.as_ref())
            else {
                return Err(self.error("missing checked compound operation"));
            };
            let result = self.lower_binary(Scalar::stored(old, k), operand, *operator, plan)?;
            self.convert(result, k, Destination::Assignment)?.edge()
        };
        for (base, selectors, operation) in layers.into_iter().rev() {
            let schema = self.builder.schema_draft_of(base)?;
            value = self.builder.emit_addressed_update(
                base,
                value,
                selectors,
                operation,
                schema,
                self.syntax,
            );
        }
        Ok(value)
    }

    /// Both literal and projected tables arrive with concrete source cells.
    /// Conversion is a second boundary, including for a widening store.
    fn store_table(
        &mut self,
        module: &Module,
        source: &[(String, Kind)],
        values: Vec<Vec<PendingValue>>,
        destination: &Kind,
    ) -> Result<PendingValue> {
        let Kind::Table(columns, count) = destination else {
            return Err(self.error("missing checked table type"));
        };
        if matches!(count, Size::Fixed(n) if *n != values.len() as u64)
            || source.iter().map(|p| &p.0).ne(columns.iter().map(|p| &p.0))
        {
            return Err(self.error("inconsistent checked table shape"));
        }
        let headers = columns
            .iter()
            .map(|(name, k)| Ok((name.clone(), Some(self.cell_schema(k)?))))
            .collect::<Result<Vec<_>>>()?;
        let mut converted = Vec::with_capacity(values.len());
        for row in values {
            if row.len() != columns.len() {
                return Err(self.error("inconsistent table row width"));
            }
            let mut cells = Vec::with_capacity(row.len());
            for (edge, ((_, from), (_, to))) in row.into_iter().zip(source.iter().zip(columns)) {
                let edge = if from == to {
                    edge
                } else {
                    let value = Scalar::declared(edge, from)
                        .ok_or_else(|| self.error("unsupported table conversion"))?;
                    self.convert_kind(module, value, to, Destination::Initializer)?
                        .edge()
                };
                cells.push((edge, self.syntax.clone()));
            }
            converted.push(cells);
        }
        self.builder
            .assemble_table(headers, converted, self.syntax.clone())
    }

    pub(super) fn optional_store(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        kind: &Kind,
        site: Destination,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let Kind::Option(payload) = kind else {
            return Err(self.error("expected an optional destination"));
        };
        // Existing options already carry their presence tag and payload.
        // An empty literal instead uses the ordinary absent-value store.
        let edge = match expr {
            Expr::Call(_, _, _, checked) | Expr::Project(_, _, checked)
                if let Some(plan) = checked.get()
                    && let Kind::Option(source) = plan.signature.result.as_ref() =>
            {
                let (edge, _) = self.invocation(module, locals, expr, slots)?;
                return self.store_optional_payload(edge, source, payload, site);
            }
            Expr::Field(_, _, checked) | Expr::Index(_, _, checked)
                if let Some(plan) = checked.get()
                    && let Kind::Option(source) = &plan.result =>
            {
                let (edge, _) = self.select_cell(module, locals, expr, slots)?;
                return self.store_optional_payload(edge, source, payload, site);
            }
            Expr::Name(name)
                if let Some(Operand::Numeric(edge, Kind::Option(source))) = self
                    .aggregates
                    .and_then(|scope| scope.get(name.as_str()))
                    .copied() =>
            {
                return self.store_optional_payload(edge, source, payload, site);
            }
            Expr::Empty => {
                PendingValue::UnresolvedEmpty(SourceSemanticAnchor::for_node(self.syntax))
            }
            _ => self.value(module, locals, expr, payload, site, slots)?,
        };
        self.conform_optional(edge, payload)
    }

    fn conform_optional(&mut self, edge: PendingValue, payload: &Kind) -> Result<PendingValue> {
        let mut schema = self.cell_schema(payload)?;
        // A matrix store has already converted its lanes and checked the
        // requested axes on this arm. Retain its physical shape through
        // wrapping. An absent value has no input or size to inspect.
        let checked_matrix = matches!(payload, Kind::Matrix(..))
            && !matches!(edge, PendingValue::UnresolvedEmpty(_))
            && self.builder.schema_draft_of(edge).is_ok_and(|actual| {
                matches!((&actual.body, &schema.body),
                    (SchemaBody::Matrix { element: a, .. }, SchemaBody::Matrix { element: b, .. })
                    if a == b && !actual.dimension_parameters.is_empty())
            });
        schema.body = SchemaBody::Option(Box::new(schema.body));
        if checked_matrix {
            return Ok(self.builder.wrap_present(edge, &schema, self.syntax));
        }
        self.builder.conform_schema_draft(
            edge,
            &schema,
            self.syntax,
            "source-semantics/optional-payload",
            "value cannot be stored in this optional payload",
        )
    }

    /// Convert the payload of an already optional value. Its physical schema
    /// suffices for ordinary checked stores, including the whole-number guard.
    /// A scale, refinement or narrowing float needs the scalar conversion on
    /// the present arm only. Never apply it to a surrogate for absence.
    pub(super) fn store_optional_payload(
        &mut self,
        edge: PendingValue,
        from: &Kind,
        to: &Kind,
        site: Destination,
    ) -> Result<PendingValue> {
        if from == to {
            return Ok(edge);
        }
        if let (Kind::Numeric(source), Kind::Numeric(target)) = (from, to)
            && source.unit == target.unit
            && target.interval.is_none()
            && (!target.repr.is_float() || source.repr.lossless_to(target.repr))
        {
            return self.conform_optional(edge, to);
        }

        let syntax = self.syntax;
        let mut inputs = vec![edge];
        let mut captures = Vec::new();
        // A fresh return size may still be symbolic in the signature. The
        // present-arm binding gets its physical layout from this producer.
        let mut schema = self.builder.schema_draft_of(edge)?.into_owned();
        let SchemaBody::Option(inner) = schema.body else {
            return Err(self.error("missing optional producer schema"));
        };
        schema.body = *inner;
        let pattern = crate::MatchPattern::Structural(crate::CollectionPattern::Bind {
            local: 0,
            schema: schema.clone(),
        });
        // Like an ordinary option match, the lexical binding exists during
        // block construction only. The artifact has a pattern parameter.
        let binding = u32::try_from(self.builder.nodes.len())
            .map_err(|_| self.error("too many option conversion bindings"))?;
        self.builder.nodes.push(PendingNode {
            body: PendingNodeBody::CollectionBinding,
            inferable_projection: false,
            inputs: Vec::new(),
            schema: schema.into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: String::new(),
                role: "match-binding",
                detail: None,
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        self.builder.begin_control_tree();
        let present = self.builder.control_block_with(
            syntax,
            &pattern,
            &BTreeMap::from([(binding, 0)]),
            edge,
            &mut inputs,
            &mut captures,
            |builder| {
                let mut graph = Scalars {
                    depth: 0,
                    builder,
                    aggregates: None,
                    program: self.program,
                    syntax,
                    remaining: self.remaining,
                };
                let payload = PendingValue::Node(binding);
                let converted = match (from, to) {
                    (Kind::Numeric(source), Kind::Numeric(target)) => graph
                        .convert(Scalar::stored(payload, source), target, site)?
                        .edge(),
                    _ => graph.store_member(payload, from, to)?,
                };
                graph.conform_optional(converted, to)
            },
        );
        self.builder.nodes.truncate(binding as usize);
        let (body, output) = present?;
        let (empty, _) = self.builder.control_block_with(
            syntax,
            &crate::MatchPattern::Wildcard,
            &BTreeMap::new(),
            edge,
            &mut inputs,
            &mut captures,
            |builder| {
                builder.conform_schema_draft(
                    PendingValue::UnresolvedEmpty(SourceSemanticAnchor::for_node(syntax)),
                    &output,
                    syntax,
                    "source-semantics/optional-payload",
                    "expected an absent option",
                )
            },
        )?;
        let arms = vec![
            PendingMatchArm {
                pattern,
                guard: None,
                body,
            },
            PendingMatchArm {
                pattern: crate::MatchPattern::Wildcard,
                guard: None,
                body: empty,
            },
        ];
        Ok(self
            .builder
            .push_selected(false, inputs, captures, arms, output, syntax))
    }

    pub(super) fn cell_schema(&self, k: &Kind) -> Result<SchemaDraft> {
        if let Some(schema) = k.tag_schema() {
            return Ok(schema);
        }
        let schema = match k {
            Kind::Option(payload) => {
                let mut schema = self.cell_schema(payload)?;
                schema.body = SchemaBody::Option(Box::new(schema.body));
                return Ok(schema);
            }
            Kind::Matrix(element, axes) => {
                return checked_matrix_schema(&self.cell_schema(element)?, axes, 2, self.syntax);
            }
            Kind::Set(element) => {
                let mut schema = self.cell_schema(element)?;
                schema.body = SchemaBody::Set {
                    element: Box::new(schema.body),
                    cardinality: CardinalitySpec::Dynamic { upper_bound: None },
                };
                return Ok(schema);
            }
            Kind::String => BuiltinSchema::String,
            Kind::Bool => BuiltinSchema::Bool,
            _ => return Ok(self.scalar_schema(self.numeric(k)?.repr)),
        };
        Ok(builtin_schema_draft(schema))
    }

    fn cell(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        k: &Kind,
        site: Destination,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        match (expr, k) {
            (Expr::Text(s), Kind::String) => Ok(self
                .builder
                .constant(BuiltinSchema::String, ValueDataDraft::String(s.clone()))),
            (_, Kind::Bool | Kind::Option(_) | Kind::Atom(_) | Kind::Enum { .. }) => {
                self.value(module, locals, expr, k, site, slots)
            }
            _ => {
                let k = self.numeric(k)?;
                let raw = self.expression_in(module, locals, expr, self.depth, slots)?;
                Ok(self.convert(raw, k, site)?.edge())
            }
        }
    }

    fn index_ordinal(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        index: &Expr,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let selector = NumericKind::scalar(Repr::U64);
        let ordinal = self.expression_in(module, locals, index, self.depth, slots)?;
        Ok(self
            .convert(ordinal, &selector, Destination::Operand)?
            .edge())
    }

    pub(super) fn select_cell<'a>(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &'a Expr,
        slots: &super::tick::Slots<'_>,
    ) -> Result<(PendingValue, &'a Kind)>
    where
        'g: 'a,
    {
        // A field has a checked source and result even when the selection
        // starts at a call, another projection or a concrete generic argument.
        // t[i].field uses the same physical column access as t.field[i].
        if let Expr::Field(base, key, site) = expr
            && !matches!(base.as_ref(), Expr::Index(_, _, ix)
                if ix.get().is_some_and(|s| matches!(s.base, Kind::Table(..))))
        {
            let plan = site
                .get()
                .ok_or_else(|| self.error("missing checked field"))?;
            let source = self.aggregate(module, locals, base, &plan.base, slots)?;
            let mut selected = self.builder.select_field(source, key, self.syntax)?;
            if matches!(plan.base, Kind::Table(..)) {
                // Physical columns are exposed as logical rows.
                selected = self.builder.transpose_value(selected, self.syntax)?;
            }
            return Ok((selected, &plan.result));
        }
        let cell = self.cell_address(module, locals, expr, slots)?;
        let value =
            self.builder
                .select_values(cell.column, vec![Some(cell.ordinal)], self.syntax)?;
        Ok((value, cell.kind))
    }

    fn cell_address<'a>(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &'a Expr,
        slots: &super::tick::Slots<'_>,
    ) -> Result<CellAddress<'a>>
    where
        'g: 'a,
    {
        // Select the physical column directly for t.key[i] and t[i].key.
        // Only a whole-column expression needs the logical row transpose.
        let (column, kind, index, parent) = if let Some((name, Some(key), index)) = address(expr)
            && let Some(Operand::Numeric(table, Kind::Table(..))) =
                self.aggregates.and_then(|scope| scope.get(name)).copied()
            && let Expr::Field(_, _, site) | Expr::Index(_, _, site) = expr
        {
            let plan = site
                .get()
                .ok_or_else(|| self.error("missing checked table cell"))?;
            let column = self.builder.select_field(table, key, self.syntax)?;
            (column, &plan.result, index, Some((table, key)))
        } else if let Expr::Index(base, index, site) = expr
            && let Some(plan) = site.get()
            && (matches!(plan.base, Kind::Matrix(..) | Kind::Tuple(_))
                || matches!(&plan.base,Kind::Nominal{repr,..} if matches!(repr.as_ref(),Kind::Matrix(..) | Kind::Tuple(_))))
            && plan.indices.is_none()
        {
            let data = self.aggregate(module, locals, base, &plan.base, slots)?;
            (data, &plan.result, index.as_ref(), None)
        } else {
            return Err(self.error("unsupported cell selection"));
        };
        let ordinal = match expr {
            Expr::Index(_, _, site) if let Some(i) = site.get().and_then(|p| p.tuple_ordinal) => {
                self.builder
                    .constant(BuiltinSchema::U64, ValueDataDraft::U64(i))
            }
            _ => self.index_ordinal(module, locals, index, slots)?,
        };
        Ok(CellAddress {
            kind,
            column,
            ordinal,
            parent,
        })
    }
}
