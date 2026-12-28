//! Linked aggregates use the document builder for layout, selection,
//! addressing and publication. Only the semantic kind of each cell is
//! needed here to select its numeric conversion.
use super::*;
use crate::draft16::Extent;
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, SourceSemanticError>;

pub(super) fn storage_key(kind: &Kind) -> Option<[u8; 32]> {
    match kind {
        Kind::Numeric(k) if !k.unit.is_scalar() || k.interval.is_some() => {
            Some(events::unit_key(k))
        }
        Kind::Nominal { .. } => {
            let mut hash = Sha256::new();
            hash.update(b"mech-nominal-state-v1");
            hash.update(serde_json::to_vec(kind).expect("serializable checked nominal identity"));
            Some(hash.finalize().into())
        }
        Kind::Matrix(element, _) | Kind::Option(element) => storage_key(element),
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

impl<'a> Inliner<'a, '_> {
    pub(super) fn initial_value(
        &mut self,
        module: &'a Module,
        scope: &Scope<'a>,
        locals: &Locals<'a>,
        expr: &'a Expr,
        checked: &'a crate::draft16::CheckedValue,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let kind = &checked.kind;
        let constructor = if let Kind::Nominal { repr, .. } = kind
            && matches!(repr.as_ref(), Kind::Matrix(..) | Kind::Table(..))
        {
            match expr {
                Expr::Call(name, args, _) if module.constructor(name) == Some(kind) => {
                    let [raw] = args.as_slice() else {
                        return Err(self.unsupported("invalid aggregate constructor arity"));
                    };
                    Some((raw, repr.as_ref()))
                }
                _ => {
                    return forwarded_place(self.modules, module, scope, expr, kind).ok_or_else(
                        || {
                            self.unsupported(
                                "a nominal aggregate requiring a representation change",
                            )
                        },
                    );
                }
            }
        } else {
            None
        };
        let mut graph = Scalars {
            depth: 0,
            builder: &mut self.builder,
            aggregates: Some(scope),
            program: self.modules,
            syntax: self.source,
            remaining: &mut self.remaining,
        };
        if let Some((raw, repr)) = constructor {
            graph.aggregate(module, locals, raw, repr, slots)
        } else {
            graph.checked_value(module, locals, expr, checked, slots)
        }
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
        let mut edge = edge;
        for (axis, (from, to)) in actual.iter().zip(axes).enumerate() {
            if let Size::Fixed(width) = to
                && !matches!(from, Size::Fixed(_))
            {
                edge = self.ordered_value(|frame| {
                    frame.check_extents(
                        &[(Extent::InputAxis(0, axis), Extent::Constant(*width))],
                        &[edge],
                        None,
                    )?;
                    Ok(edge)
                })?;
            }
        }
        if a == b {
            return Ok(edge);
        }
        let (Kind::Numeric(a), Kind::Numeric(b)) = (&**a, &**b) else {
            return Err(self.error("a change of matrix element kind"));
        };
        if a.unit != b.unit || b.interval.is_some() && a.interval != b.interval {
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
        let cell = if matches!(
            self.builder.schema_draft_of(edge)?.body,
            SchemaBody::Matrix { .. }
        ) {
            self.builder
                .select_values(edge, vec![Some(ordinal)], self.syntax)?
        } else {
            edge
        };
        Ok(Scalar::stored(cell, kind))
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
        let schema = builtin_schema_draft(self.schema(repr)?);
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
    fn axis_extent(&mut self, row: PendingValue, axis: usize) -> Result<PendingValue> {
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
            return Err(self.error("a live matrix axis without a checked extent"));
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
            Extent::InputAxis(i, axis) => self.axis_extent(get(*i)?, *axis),
            Extent::ResultAxis(axis) => self.axis_extent(
                result.ok_or_else(|| self.error("missing result extent"))?,
                *axis,
            ),
            Extent::Constant(n) => Ok(self
                .builder
                .constant(BuiltinSchema::U64, ValueDataDraft::U64(*n))),
            Extent::Computed(operation, terms) => {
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
        self.check_arguments(
            checks,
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
        checks: &[(Extent, Extent)],
        inputs: &[Operand<'_>],
        result: Option<PendingValue>,
    ) -> Result<()> {
        for (a, b) in checks {
            let left = self.extent_value(a, inputs, result)?;
            let right = self.extent_value(b, inputs, result)?;
            if left != right {
                let value = self.builder.emit_operator(
                    CanonicalOperator::EqualTo,
                    left,
                    right,
                    self.syntax,
                )?;
                self.builder
                    .lexical_assertion(value, "row-width".to_owned(), self.syntax)?;
            }
        }
        Ok(())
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
            (_, Kind::Bool) => self.boolean(module, locals, expr, self.depth, slots),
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
            (Expr::Field(base, key), _)
                if let Expr::Name(name) = base.as_ref()
                    && let Some(Operand::Numeric(record, Kind::Record(fields))) =
                        scope.get(name.as_str()).copied() =>
            {
                let (_, source) = fields
                    .iter()
                    .find(|(k, _)| k == key)
                    .ok_or_else(|| self.error("unknown record field"))?;
                let value = self.builder.select_field(record, key, self.syntax)?;
                if source == kind {
                    Ok(value)
                } else {
                    self.store_matrix(value, source, kind)
                }
            }
            (Expr::Call(name, args, checked), Kind::Matrix(..)) => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("an unchecked aggregate call"))?;
                self.matrix_call(module, locals, name, args, plan, kind, slots)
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
                Some(Operand::Numeric(edge, actual @ Kind::Matrix(..))) => {
                    self.store_matrix(*edge, actual, kind)
                }
                _ => Err(self.error("a change of aggregate storage kind")),
            },
            (Expr::Field(base, field), Kind::Matrix(..))
                if let Expr::Name(table) = base.as_ref()
                    && let Some(Operand::Numeric(edge, Kind::Table(columns, rows))) =
                        scope.get(table.as_str()).copied() =>
            {
                let (_, element) = columns
                    .iter()
                    .find(|(key, _)| key == field)
                    .ok_or_else(|| self.error("unresolved table column"))?;
                // Physical table access produces a column. A checked field
                // expression exposes those cells as a row, even if named.
                let column = self.builder.select_field(edge, field, self.syntax)?;
                let row = self.builder.transpose_value(column, self.syntax)?;
                let source = Kind::Matrix(
                    Box::new(element.clone()),
                    vec![Size::Fixed(1), rows.clone()],
                );
                self.store_matrix(row, &source, kind)
            }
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
            (Expr::Binary(left, op, right, resolved), Kind::Matrix(..)) => {
                let checked = resolved
                    .get()
                    .ok_or_else(|| self.error("an unchecked matrix operation"))?;
                let Some(CheckedOperation::Arithmetic(plan)) = &checked.operation else {
                    return Err(self.error("missing matrix lane plan"));
                };
                let a = self.arithmetic_operand(module, locals, left, &checked.left, slots)?;
                let b = self.arithmetic_operand(module, locals, right, &checked.right, slots)?;
                let result = self.lower_binary(a, op, b, plan)?.edge();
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
                    false,
                )?;
                // A filter's physical yield count, not the generator's
                // capacity, must satisfy the receiving declaration.
                let Kind::Matrix(k, _) = &plan.result else {
                    unreachable!()
                };
                let produced = Kind::Matrix(k.clone(), self.matrix_axes(result)?);
                self.store_matrix(result, &produced, kind)
            }
            (Expr::Matrix(rows), Kind::Matrix(element, axes)) => {
                let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice() else {
                    return Err(self.error("unresolved matrix axes"));
                };
                if rows.len().max(1) as u64 != *h || rows.iter().any(|row| row.len() as u64 != *w) {
                    return Err(self.error("a matrix shape inconsistent with the checked axes"));
                }
                let schema = self.cell_schema(element)?;
                if *w == 0 {
                    return Ok(self.builder.constant_exact(
                        SchemaBody::Matrix {
                            element: Box::new(schema.body),
                            dimensions: Box::new([
                                DimensionExpr::Constant(*h),
                                DimensionExpr::Constant(*w),
                            ]),
                        },
                        ValueDataDraft::Matrix(Box::new([])),
                    ));
                }
                let mut cells = Vec::new();
                for row in rows {
                    let mut values = Vec::new();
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
                    .assemble_matrix(cells, Some(&schema), false, self.syntax)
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

    fn matrix_call(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        name: &str,
        args: &[Expr],
        plan: &crate::draft16::CheckedCall,
        target: &Kind,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        if let (
            Some(op @ "combinatorics/n-choose-k"),
            [arg, count],
            [param, k],
            [input, _],
            Kind::Matrix(element, axes),
        ) = (
            plan.catalog,
            args,
            plan.signature.inputs.as_slice(),
            plan.inputs.as_slice(),
            plan.signature.result.as_ref(),
        ) {
            self.verify_catalog(op)?;
            let value = self.aggregate(module, locals, arg, input, slots)?;
            let value = self.store_matrix(value, input, &param.kind)?;
            let count = self.cell(module, locals, count, &k.kind, Destination::Argument, slots)?;
            let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice() else {
                return Err(self.error("missing combination result axes"));
            };
            let schema = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: SchemaBody::Matrix {
                    element: Box::new(self.cell_schema(element)?.body),
                    dimensions: Box::new([
                        DimensionExpr::Constant(*h),
                        DimensionExpr::Constant(*w),
                    ]),
                },
            };
            let result = self.builder.emit_checked_operation(
                op,
                vec![value, count],
                schema,
                self.syntax,
                "call",
                None,
            )?;
            return self.store_matrix(result, &plan.signature.result, target);
        }
        if let (Some(op), [arg], [param], [input]) = (
            plan.catalog,
            args,
            plan.signature.inputs.as_slice(),
            plan.inputs.as_slice(),
        ) {
            self.verify_catalog(op)?;
            let value = self.aggregate(module, locals, arg, input, slots)?;
            let value = self.store_matrix(value, input, &param.kind)?;
            if param.kind != *plan.signature.result {
                return Err(self.error("a shape-changing unary operation"));
            }
            let schema = self.builder.schema_draft_of(value)?;
            let result = self.builder.emit_checked_operation(
                op,
                vec![value],
                schema,
                self.syntax,
                "call",
                None,
            )?;
            return self.store_matrix(result, &plan.signature.result, target);
        }
        let edge = self.checked_call(module, name, args, plan, locals, slots)?;
        self.store_matrix(edge, &plan.signature.result, target)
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

/// Affinity and successor obligations are checked in source order. An
/// exact whole-place transfer needs no physical copy. Do not drop a call
/// if it contains another evaluation, a conversion, or a changed identity.
fn forwarded_place(
    program: &Program,
    module: &Module,
    scope: &Scope<'_>,
    expr: &Expr,
    target: &Kind,
) -> Option<PendingValue> {
    let mut expr = expr;
    while let Expr::Call(name, args, checked) = expr {
        let [arg] = args.as_slice() else {
            return None;
        };
        let plan = checked.get()?;
        let [param] = plan.signature.inputs.as_slice() else {
            return None;
        };
        if &param.kind != target
            || plan.signature.result.as_ref() != target
            || (target.affine() && !param.consume)
        {
            return None;
        }
        let origin = module.callable_origin(name)?;
        let (home, key) = origin.rsplit_once('/')?;
        let implementation = program.module(home)?.implementation(key)?;
        let Body::Block(body) = &implementation.body else {
            return None;
        };
        let [
            Statement {
                form: Form::Evaluate(Expr::Name(binding)),
                ..
            },
        ] = body.as_slice()
        else {
            return None;
        };
        if implementation.signature.inputs.first()?.name.as_ref() != Some(binding) {
            return None;
        }
        expr = arg;
    }
    let Expr::Name(place) = expr else {
        return None;
    };
    match scope.get(place.as_str())? {
        Operand::Numeric(edge, k) if *k == target => Some(*edge),
        _ => None,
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
            Expr::Field(parent, key) => (parent, Some(key.as_str()), index),
            _ => (base, None, index),
        },
        Expr::Field(base, key) if let Expr::Index(parent, index, _) = base.as_ref() => {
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
    /// All selected stores use the same resident ordered read/modify/write
    /// operation as document assignments. No gather of the left side occurs.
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
        if op != "=" {
            let proof = checked.ok_or_else(|| self.error("missing matrix update plan"))?;
            // The indexed kernel checks after each occurrence. It can only
            // implement a plan with no intermediate scaling or narrowing.
            if !matches!(op, "+=" | "-=")
                || !matches!(element.as_ref(),Kind::Numeric(k) if k.repr.is_float() && k.interval.is_none())
                || !matches!(&proof.operation,Some(CheckedOperation::Arithmetic(lane)) if lane.residual.is_scalar())
                || [&proof.left, &proof.right, &proof.result]
                    .iter()
                    .any(|source| !matches!(source,Kind::Matrix(k,_) if k==element))
            {
                return Err(self.error("a matrix compound update requiring a separate conversion"));
            }
        }
        let Some(index) = selector else {
            let replacement = self.aggregate(module, locals, rhs, target_kind, slots)?;
            if op == "=" {
                return Ok(Some(replacement));
            }
            let operator = self.arithmetic_operator(op.trim_end_matches('='))?;
            return self
                .builder
                .emit_operator(operator, current, replacement, self.syntax)
                .map(Some);
        };
        let (_, schema, selectors, operation) = self.builder.document_assignment_selection(
            current,
            vec![Some(index)],
            self.syntax,
            false,
        )?;
        let replacement = self.aggregate(module, locals, rhs, target_kind, slots)?;
        if op == "=" {
            let output = self.builder.schema_draft_of(current)?;
            return Ok(Some(self.builder.emit_addressed_update(
                current,
                replacement,
                selectors,
                operation,
                output,
                self.syntax,
            )));
        }
        let arithmetic = if op == "+=" { "math/add" } else { "math/sub" };
        self.builder
            .emit_indexed_compound(
                current,
                replacement,
                selectors,
                operation,
                arithmetic,
                schema,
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
            && matches!(kind, Kind::Option(_) | Kind::Record(_) | Kind::Table(..))
        {
            return self.value(module, locals, rhs, kind, Destination::Assignment, slots);
        }
        if matches!(kind, Kind::Nominal { .. }) {
            if op != "=" {
                return Err(self.error("nominal values require whole-value replacement"));
            }
            if let Some(scope) = self.aggregates
                && let Some(edge) = forwarded_place(self.program, module, scope, rhs, kind)
            {
                return Ok(edge);
            }
            let next = self.expression_in(module, locals, rhs, 0, slots)?;
            return Ok(self
                .convert_kind(module, next, kind, Destination::Assignment)?
                .edge());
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
            let binary = op
                .strip_suffix('=')
                .ok_or_else(|| self.error("invalid update operator"))?;
            let Some(CheckedOperation::Arithmetic(plan)) =
                checked.and_then(|p| p.operation.as_ref())
            else {
                return Err(self.error("missing checked compound operation"));
            };
            let result = self.lower_binary(Scalar::stored(old, k), binary, operand, plan)?;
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
            Expr::Call(name, args, checked)
                if let Some(plan) = checked.get()
                    && let Kind::Option(source) = plan.signature.result.as_ref() =>
            {
                let edge = self.checked_call(module, name, args, plan, locals, slots)?;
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
        schema.body = SchemaBody::Option(Box::new(schema.body));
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
        let (source, target) = (self.numeric(from)?, self.numeric(to)?);
        if source.unit == target.unit
            && target.interval.is_none()
            && (!target.repr.is_float() || source.repr.lossless_to(target.repr))
        {
            return self.conform_optional(edge, to);
        }

        let syntax = self.syntax;
        let mut inputs = vec![edge];
        let mut captures = Vec::new();
        let schema = self.cell_schema(from)?;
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
        if self.builder.control_depth == 0 {
            self.builder.next_control_block = 0;
        }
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
                let value = Scalar::stored(PendingValue::Node(binding), source);
                let converted = graph.convert(value, target, site)?;
                graph.conform_optional(converted.edge(), to)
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

    fn cell_schema(&self, k: &Kind) -> Result<SchemaDraft> {
        let schema = match k {
            Kind::String => BuiltinSchema::String,
            Kind::Bool => BuiltinSchema::Bool,
            _ => self.schema(self.numeric(k)?.repr)?,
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
            (_, Kind::Bool) => self.boolean(module, locals, expr, self.depth, slots),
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
        let (column, kind, index, parent) = if let Some((name, Some(key), index)) = address(expr) {
            let Some(Operand::Numeric(table, Kind::Table(fields, _))) =
                self.aggregates.and_then(|scope| scope.get(name)).copied()
            else {
                return Err(self.error("unresolved table"));
            };
            let (_, element) = fields
                .iter()
                .find(|(field, _)| field == key)
                .ok_or_else(|| self.error("unknown column"))?;
            let column = self.builder.select_field(table, key, self.syntax)?;
            (column, element, index, Some((table, key)))
        } else if let Expr::Index(base, index, site) = expr
            && let Some(plan) = site.get()
            && matches!(plan.base, Kind::Matrix(..))
            && plan.indices.is_none()
        {
            let data = self.aggregate(module, locals, base, &plan.base, slots)?;
            (data, &plan.result, index.as_ref(), None)
        } else {
            return Err(self.error("unsupported cell selection"));
        };
        let ordinal = self.index_ordinal(module, locals, index, slots)?;
        Ok(CellAddress {
            kind,
            column,
            ordinal,
            parent,
        })
    }
}
