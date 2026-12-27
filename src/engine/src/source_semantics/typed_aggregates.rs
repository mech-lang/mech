//! Linked aggregates use the document builder for layout, selection,
//! addressing and publication. Only the semantic kind of each cell is
//! needed here to select its numeric conversion.
use super::*;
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
        Kind::Table(columns, _) if columns.iter().any(|(_, k)| storage_key(k).is_some()) => {
            let mut hash = Sha256::new();
            hash.update(b"mech-table-state-v1");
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
        kind: &'a Kind,
    ) -> Result<PendingValue> {
        if let Kind::Nominal { repr, .. } = kind
            && matches!(repr.as_ref(), Kind::Matrix(..) | Kind::Table(..))
        {
            match expr {
                Expr::Call(name, args, _) if module.constructor(name) == Some(kind) => {
                    let [raw] = args.as_slice() else {
                        return Err(self.unsupported("invalid aggregate constructor arity"));
                    };
                    return self.aggregate(module, scope, locals, raw, repr);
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
        }
        let mut graph = Scalars {
            depth: 0,
            builder: &mut self.builder,
            aggregates: Some(scope),
            program: self.modules,
            syntax: self.source,
            remaining: &mut self.remaining,
        };
        graph.value(
            module,
            locals,
            expr,
            kind,
            Destination::Initializer,
            &BTreeMap::new(),
        )
    }

    pub(super) fn aggregate(
        &mut self,
        module: &Module,
        scope: &Scope<'a>,
        locals: &Locals<'_>,
        expr: &Expr,
        kind: &Kind,
    ) -> Result<PendingValue> {
        Scalars {
            depth: 0,
            builder: &mut self.builder,
            program: self.modules,
            syntax: self.source,
            aggregates: Some(scope),
            remaining: &mut self.remaining,
        }
        .aggregate(module, scope, locals, expr, kind)
    }
}

impl Scalars<'_> {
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
        // An unranked parameter can hide an already known shape. Recover
        // only constant axes from its producer, never from the receiver.
        let physical;
        let actual = if actual.is_empty() && !axes.is_empty() {
            let schema = self.builder.schema_draft_of(edge)?;
            let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
                return Err(self.error("expected a matrix operand"));
            };
            physical = dimensions
                .iter()
                .map(|d| {
                    match mech_core::normalize_dimension(d, schema.dimension_parameters.len()) {
                        Ok(DimensionExpr::Constant(n)) => Size::Fixed(n),
                        _ => Size::Any,
                    }
                })
                .collect::<Vec<_>>();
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
        for (axis, (from, to)) in actual.iter().zip(axes).enumerate() {
            if let Size::Fixed(width) = to
                && !matches!(from, Size::Fixed(_))
            {
                if axis != 1 || !matches!(actual.as_slice(), [Size::Fixed(1), _]) {
                    return Err(self.error("a live matrix axis without a checked extent"));
                }
                let measured = self.row_width(edge)?;
                let expected = self
                    .builder
                    .constant(BuiltinSchema::U64, ValueDataDraft::U64(*width));
                self.require_width(measured, expected)?;
            }
        }
        if a == b {
            return Ok(edge);
        }
        let (Kind::Numeric(a), Kind::Numeric(b)) = (&**a, &**b) else {
            return Err(self.error("a change of matrix element kind"));
        };
        if a.unit != b.unit || b.interval.is_some() && a.interval != b.interval {
            return Err(
                self.error("a matrix conversion requiring per-element scaling or refinement")
            );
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

    pub(super) fn row_width(&mut self, row: PendingValue) -> Result<PendingValue> {
        let (args, schema) = self
            .builder
            .resolve_maintained_call("sequence/length", vec![row], self.syntax)?
            .ok_or_else(|| self.error("an unavailable sequence/length"))?;
        Ok(self.builder.emit_with_schema_draft(
            "sequence/length",
            args,
            schema,
            self.syntax,
            "fresh-row-width",
            None,
        ))
    }

    pub(super) fn require_width(
        &mut self,
        measured: PendingValue,
        expected: PendingValue,
    ) -> Result<()> {
        let value = self.builder.emit_operator(
            CanonicalOperator::EqualTo,
            measured,
            expected,
            self.syntax,
        )?;
        if self.builder.control_depth != 0 {
            return self
                .builder
                .lexical_assertion(value, "row-width".to_owned(), self.syntax);
        }
        self.builder.constraints.push(PendingConstraint {
            name: format!("row-width-{}", self.builder.constraints.len()),
            value,
        });
        Ok(())
    }

    pub(super) fn aggregate(
        &mut self,
        module: &Module,
        scope: &Scope<'_>,
        locals: &Locals<'_>,
        expr: &Expr,
        kind: &Kind,
    ) -> Result<PendingValue> {
        match (expr, kind) {
            (_, Kind::Bool) => self.boolean(module, locals, expr, self.depth, &BTreeMap::new()),
            (Expr::Call(name, args, checked), Kind::Matrix(..)) => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("an unchecked aggregate call"))?;
                self.matrix_call(module, scope, locals, name, args, plan, kind)
            }
            (_, Kind::Option(_)) => self.optional_store(
                module,
                locals,
                expr,
                kind,
                Destination::Initializer,
                &BTreeMap::new(),
            ),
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
                let data = self.aggregate(module, scope, locals, base, &plan.base)?;
                let i = self.index_ordinal(module, locals, index)?;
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
                    .map(|x| self.cell(module, locals, x, element, Destination::Initializer))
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
                let data = self.aggregate(module, scope, locals, base, &plan.base)?;
                let indices = self.aggregate(module, scope, locals, idx, index_kind)?;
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
                let lane = plan
                    .result
                    .kind()
                    .ok_or_else(|| self.error("unknown arithmetic lane"))?;
                if !plan.residual.is_scalar() || (op == "/" && lane.repr == Repr::R64) {
                    return Err(self.error("a scaled or exact rational matrix operation"));
                }
                let mut operand = |expr: &Expr,
                                   source: &Kind,
                                   resolved: &crate::draft16::Number|
                 -> Result<PendingValue> {
                    let expected = resolved
                        .kind()
                        .ok_or_else(|| self.error("unresolved lane"))?;
                    if matches!(op.as_str(), "+" | "-") && expected.unit != lane.unit {
                        return Err(self.error("mixed-scale matrix arithmetic"));
                    }
                    if matches!(source, Kind::Matrix(..)) {
                        self.aggregate(module, scope, locals, expr, source)
                    } else {
                        let scalar = self.expression(module, locals, expr, 0)?;
                        Ok(self.convert(scalar, expected, Destination::Operand)?.edge())
                    }
                };
                let a = operand(left, &checked.left, &plan.left)?;
                let b = operand(right, &checked.right, &plan.right)?;
                let operation = self.arithmetic_operator(op)?;
                let result = self.builder.emit_operator(operation, a, b, self.syntax)?;
                let schema = self.builder.schema_draft_of(result)?;
                if !matches!(&schema.body,SchemaBody::Matrix{element,..} if **element==builtin_schema_draft(self.schema(lane.repr)?).body)
                {
                    return Err(self.error("catalog and matrix lane representations disagree"));
                }
                self.store_matrix(result, &checked.result, kind)
            }
            (
                Expr::Comprehension {
                    value,
                    name,
                    source,
                    guard: Some(condition),
                },
                Kind::Matrix(..),
            ) => {
                let lookup = |name: &str| match scope.get(name).copied() {
                    Some(Operand::Numeric(edge, k)) => Some((edge, k)),
                    _ => None,
                };
                let Expr::Binary(lo, range, hi, _) = source.as_ref() else {
                    return Err(self.error("an unindexed generator"));
                };
                let Expr::Project(receiver, member) = hi.as_ref() else {
                    return Err(self.error("a non-axis generator extent"));
                };
                let indexed = |e: &Expr| match e {
                    Expr::Index(base, idx, _) if matches!(idx.as_ref(),Expr::Name(n) if n==name) => {
                        match base.as_ref() {
                            Expr::Name(key) => lookup(key),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                let (Some((data, row)), Some((mask, mask_kind))) =
                    (indexed(value), indexed(condition))
                else {
                    return Err(self.error("a non-positional mask or yield"));
                };
                let row_element = |k: &Kind| matches!(k, Kind::Matrix(_,axes) if matches!(axes.as_slice(), [Size::Fixed(1),_]));
                if !row_element(row)
                    || !row_element(mask_kind)
                    || !matches!(mask_kind,Kind::Matrix(k,_) if **k==Kind::Bool)
                    || !matches!(lo.as_ref(),Expr::Number(n,_) if n.as_u64()==Some(1))
                    || range != "..="
                    || member != "length"
                    || !matches!(value.as_ref(),Expr::Index(base,_,_) if matches!(base.as_ref(),Expr::Name(n) if n==receiver))
                {
                    return Err(self.error("a mask without a matching input axis"));
                }
                // Filtering preserves the element type, not the population.
                // Check the actual return before applying any caller context.
                let (Kind::Matrix(element, axes), Kind::Matrix(_, mask_axes)) = (row, mask_kind)
                else {
                    unreachable!()
                };
                // The population of the entire mask is evidence only if
                // this generator visits precisely that many positions.
                let width = match (&axes[1], &mask_axes[1]) {
                    (Size::Fixed(a), Size::Fixed(b)) if a == b => {
                        self.builder.mask_population(mask)
                    }
                    _ => None,
                }
                .map_or(Size::Any, Size::Fixed);
                let selected = if matches!(width, Size::Fixed(_)) {
                    self.builder
                        .select_values(data, vec![None, Some(mask)], self.syntax)?
                } else {
                    self.builder.filtered_row(data, mask, self.syntax)?
                };
                let fresh = Kind::Matrix(element.clone(), vec![Size::Fixed(1), width]);
                self.store_matrix(selected, &fresh, kind)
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
                        cells.push(self.cell(module, locals, cell, kind, Destination::Column)?);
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
    fn matrix_call(
        &mut self,
        module: &Module,
        scope: &Scope<'_>,
        locals: &Locals<'_>,
        name: &str,
        args: &[Expr],
        plan: &crate::draft16::CheckedCall,
        target: &Kind,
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
            let value = self.aggregate(module, scope, locals, arg, input)?;
            let value = self.store_matrix(value, input, &param.kind)?;
            let count = self.cell(module, locals, count, &k.kind, Destination::Argument)?;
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
            let value = self.aggregate(module, scope, locals, arg, input)?;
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
        let edge = self.checked_call(module, name, args, plan, locals, &BTreeMap::new())?;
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

/// A projection is evaluated once, then rebuilt from the inside out. The
/// selector edges used by the read are also the ones used by the write.
pub(super) struct Place<'a> {
    pub(super) kind: &'a NumericKind,
    pub(super) cell: PendingValue,
    layers: Vec<(PendingValue, Vec<PendingValue>, &'static str)>,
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
        checked: Option<&crate::draft16::CheckedBinary>,
    ) -> Result<Option<PendingValue>> {
        let Kind::Matrix(element, _) = kind else {
            return Ok(None);
        };
        let scope = self
            .aggregates
            .ok_or_else(|| self.error("missing matrix scope"))?;
        let (selector, target_kind) = match target {
            Expr::Name(_) => (None, kind),
            Expr::Index(_, key, site)
                if let Some(plan) = site.get()
                    && let Some(indices) = plan.indices.as_ref() =>
            {
                let edge = self.aggregate(module, scope, locals, key, indices)?;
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
            let replacement = self.aggregate(module, scope, locals, rhs, target_kind)?;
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
        let replacement = self.aggregate(module, scope, locals, rhs, target_kind)?;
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
        if let Some(next) =
            self.matrix_update(module, locals, target, op, rhs, current, kind, checked)?
        {
            return Ok(next);
        }
        if *kind == Kind::Bool && op == "=" && matches!(target, Expr::Name(_)) {
            return self.boolean(module, locals, rhs, self.depth, slots);
        }
        if matches!(kind, Kind::Option(_)) && op == "=" && matches!(target, Expr::Name(_)) {
            return self.optional_store(module, locals, rhs, kind, Destination::Assignment, slots);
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
        if let Kind::Matrix(element, _) = kind
            && **element == Kind::Bool
            && let Expr::Index(_, index, _) = target
            && op == "="
        {
            let ordinal = self.index_ordinal(module, locals, index)?;
            let (_, _, selectors, operation) = self.builder.document_assignment_selection(
                current,
                vec![Some(ordinal)],
                self.syntax,
                false,
            )?;
            let value = self.cell(module, locals, rhs, element, Destination::Assignment)?;
            let schema = self.builder.schema_draft_of(current)?;
            return Ok(self.builder.emit_addressed_update(
                current,
                value,
                selectors,
                operation,
                schema,
                self.syntax,
            ));
        }
        let place = if let Kind::Numeric(k) = kind {
            Place {
                kind: k,
                cell: current,
                layers: Vec::new(),
            }
        } else {
            self.selected_place(module, locals, target)?
        };
        let k = place.kind;
        let result = if op == "=" {
            self.expression_in(module, locals, rhs, 0, slots)?
        } else {
            let operand = self.expression_in(module, locals, rhs, 0, slots)?;
            let binary = op
                .strip_suffix('=')
                .ok_or_else(|| self.error("invalid update operator"))?;
            let Some(CheckedOperation::Arithmetic(plan)) =
                checked.and_then(|p| p.operation.as_ref())
            else {
                return Err(self.error("missing checked compound operation"));
            };
            self.lower_binary(Scalar::stored(place.cell, k), binary, operand, plan)?
        };
        let mut value = self.convert(result, k, Destination::Assignment)?.edge();
        for (base, selectors, operation) in place.layers.into_iter().rev() {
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
    ) -> Result<PendingValue> {
        match (expr, k) {
            (Expr::Text(s), Kind::String) => Ok(self
                .builder
                .constant(BuiltinSchema::String, ValueDataDraft::String(s.clone()))),
            (_, Kind::Bool) => self.boolean(module, locals, expr, self.depth, &BTreeMap::new()),
            _ => {
                let k = self.numeric(k)?;
                let raw = self.expression(module, locals, expr, 0)?;
                Ok(self.convert(raw, k, site)?.edge())
            }
        }
    }

    pub(super) fn index_ordinal(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        index: &Expr,
    ) -> Result<PendingValue> {
        let selector = NumericKind::scalar(Repr::U64);
        let ordinal = self.expression(module, locals, index, 0)?;
        Ok(self
            .convert(ordinal, &selector, Destination::Operand)?
            .edge())
    }

    pub(super) fn selected_place(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
    ) -> Result<Place<'g>> {
        let (name, field, index) =
            address(expr).ok_or_else(|| self.error("unsupported cell selection"))?;
        let Some(Operand::Numeric(base, kind)) =
            self.aggregates.and_then(|values| values.get(name)).copied()
        else {
            return Err(self.error("unresolved aggregate"));
        };
        let mut layers = Vec::new();
        let (column, element) = match (kind, field) {
            (Kind::Table(fields, _), Some(key)) => {
                let (_, element) = fields
                    .iter()
                    .find(|(name, _)| name == key)
                    .ok_or_else(|| self.error("unknown column"))?;
                let column = self.builder.select_field(base, key, self.syntax)?;
                let selector = self
                    .builder
                    .constant_exact(SchemaBody::Id, ValueDataDraft::Id(mech_core::hash_str(key)));
                layers.push((base, vec![selector], "core/assign/collection-entry"));
                (column, element)
            }
            (Kind::Matrix(element, _), None) => (base, element.as_ref()),
            _ => return Err(self.error("expected a table column or matrix")),
        };
        let ordinal = self.index_ordinal(module, locals, index)?;
        let (selected, _, selectors, operation) = self.builder.document_assignment_selection(
            column,
            vec![Some(ordinal)],
            self.syntax,
            true,
        )?;
        layers.push((column, selectors, operation));
        Ok(Place {
            cell: selected.ok_or_else(|| self.error("missing cell"))?,
            kind: self.numeric(element)?,
            layers,
        })
    }
}
