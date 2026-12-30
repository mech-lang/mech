//! Linked aggregates use the document builder for layout, selection,
//! addressing and publication. Only the semantic kind of each cell is
//! needed here to select its numeric conversion.
use super::*;
use crate::draft16::{Extent, MatrixAxis, SizeChecks};
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, SourceSemanticError>;

pub(in crate::source_semantics) fn storage_key(kind: &Kind) -> Option<[u8; 32]> {
    if kind.has_nominal_payload() {
        // Include enclosing structure, type arguments and declaration origin.
        // A list of tickets and a ticket must never share a public key.
        let mut hash = Sha256::new();
        hash.update(b"mech-nominal-state-v1");
        hash.update(serde_json::to_vec(kind).expect("serializable checked nominal identity"));
        return Some(hash.finalize().into());
    }
    match kind {
        Kind::Meta(_) => {
            // All reified kinds use the same physical schema. A retained
            // slot must still reject migration between different witnesses.
            let mut hash = Sha256::new();
            hash.update(b"mech-kind-state-v1");
            hash.update(serde_json::to_vec(kind).expect("serializable checked kind"));
            Some(hash.finalize().into())
        }
        Kind::QuantityKey(k) => {
            let mut hash = Sha256::new();
            hash.update(b"mech-quantity-key-v1");
            hash.update(numeric_boundaries::unit_key(k));
            hash.update(k.repr.name().as_bytes());
            Some(hash.finalize().into())
        }
        Kind::Numeric(k) if k.repr == Repr::Cr64 => Some(numeric_boundaries::complex_key(k)),
        Kind::Numeric(k) if !k.unit.is_scalar() || k.interval.is_some() => {
            Some(numeric_boundaries::unit_key(k))
        }
        Kind::Matrix(element, _)
        | Kind::Option(element)
        | Kind::Set(element)
        | Kind::ExactSet(element, _) => storage_key(element),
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

impl SemanticBuilder {
    /// Initializers and later writes must agree on the state schema. Keep a
    /// scalar integer's declared bounds at the slot, using its physical
    /// representation only at arithmetic operands.
    pub(super) fn retained_storage(
        &mut self,
        edge: PendingValue,
        kind: &Kind,
        state: Option<u32>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let Kind::Numeric(k) = kind else {
            return Ok(edge);
        };
        let Some(bounds) = &k.interval else {
            return Ok(edge);
        };
        let base = crate::numeric_storage::schema(k.repr);
        if !k.unit.is_scalar() {
            return self.checked_numeric_edge(edge, k, syntax);
        }
        // Arithmetic closes the upper endpoint. Keep the declaration's
        // original spelling in the public schema and reuse that same schema
        // on every write, even when the new edge has a narrower domain.
        let declared = match state {
            Some(id) => match self.schema_draft(PendingValue::State(id))?.body {
                SchemaBody::IntegerInterval(interval) => Some(interval),
                _ => None,
            },
            None => VariableDefineSyntax::cast(syntax.clone())
                .and_then(|d| d.variable()?.annotation())
                .and_then(|a| self.types.literal_interval(&a, false)),
        };
        let Some(interval) = declared.or_else(|| bounds.as_interval(&base)) else {
            return self.checked_numeric_edge(edge, k, syntax);
        };
        if interval.base_body() != base
            || &mech_core::type_system::quantity::Bounds::from_interval(interval) != bounds
        {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "state interval differs from the checked receiver".to_owned(),
            ));
        }
        let body = SchemaBody::IntegerInterval(interval);
        if self.schema_draft(edge)?.body == body {
            return Ok(edge);
        }
        self.integer_view(
            edge,
            &SchemaDraft {
                body,
                dimension_parameters: Box::new([]),
            },
            syntax,
        )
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
        declaration: &SyntaxNode,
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
        let value = self
            .builder
            .retained_storage(value, kind, None, declaration)?;
        self.builder.declare_state(name, value, self.source)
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
        // A symbolic or unranked source may already have constant axes
        // on this edge. Only producer metadata can discharge a live check.
        let physical;
        let actual = if !axes.is_empty()
            && (actual.is_empty()
                || actual.iter().zip(axes).any(|(from, to)| {
                    matches!(to, Size::Fixed(_)) && !matches!(from, Size::Fixed(_))
                })) {
            physical = self.builder.matrix_axes(edge, self.syntax)?;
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
        let mut checks = SizeChecks::default();
        for (axis, (from, to)) in actual.iter().zip(axes).enumerate() {
            if let Size::Fixed(width) = to
                && !matches!(from, Size::Fixed(_))
            {
                checks.require(
                    Extent::InputAxis(0, MatrixAxis::new(&[], axis)),
                    Extent::Constant(*width),
                );
            }
        }
        let edge = if checks.is_empty() {
            edge
        } else {
            self.ordered_value(|frame| {
                frame.builder.require_extents(
                    &checks,
                    |i| (i == 0).then_some(edge),
                    None,
                    frame.syntax,
                )?;
                Ok(edge)
            })?
        };
        // Open inner matrix axes accept the producer's actual extents.
        // Keep its entire schema and its turn-local witnesses together.
        if a == b || (matches!(**b, Kind::Matrix(..)) && b.accepts(a)) {
            return Ok(edge);
        }
        if **b == Kind::String && matches!(**a, Kind::Numeric(_) | Kind::Bool) {
            let mut expected = self.builder.schema_draft_of(edge)?.into_owned();
            let SchemaBody::Matrix { element, .. } = &mut expected.body else {
                return Err(self.error("expected matrix storage"));
            };
            **element = SchemaBody::String;
            return self.builder.conform_schema_draft(
                edge,
                &expected,
                self.syntax,
                "source-semantics/incompatible-definition-kind",
                "matrix elements cannot be stored as text",
            );
        }
        let (Kind::Numeric(a), Kind::Numeric(b)) = (&**a, &**b) else {
            return Err(self.error("a change of matrix element kind"));
        };
        self.builder.numeric_conversion(edge, a, b, self.syntax)
    }

    pub(super) fn lane(
        &mut self,
        edge: PendingValue,
        ordinal: PendingValue,
        kind: &NumericKind,
    ) -> Result<Scalar> {
        let lane = self
            .builder
            .select_values(edge, vec![Some(ordinal)], self.syntax)?;
        Ok(Scalar::stored(lane, kind))
    }

    pub(super) fn check_arguments(
        &mut self,
        checks: &crate::draft16::SizeChecks,
        inputs: &[Operand<'_>],
        result: Option<PendingValue>,
    ) -> Result<()> {
        self.builder
            .require_extents(
                checks,
                |i| match inputs.get(i)? {
                    Operand::Value(edge, ..) => Some(*edge),
                    _ => None,
                },
                result,
                self.syntax,
            )
            .map(|_| ())
    }

    /// Reuse one producer edge. Its physical schema cannot distinguish
    /// two positions with different units and the same representation.
    pub(super) fn store_member(
        &mut self,
        module: &Module,
        edge: PendingValue,
        from: &Kind,
        to: &Kind,
        site: Destination,
    ) -> Result<PendingValue> {
        if from == to {
            return Ok(edge);
        }
        match (from, to) {
            (Kind::Table(source, Size::Fixed(rows)), Kind::Table(..)) => {
                let count = usize::try_from(*rows)
                    .ok()
                    .and_then(|n| n.checked_mul(source.len()))
                    .ok_or_else(|| self.error("table projection overflow"))?;
                self.emission.remaining = self
                    .emission
                    .remaining
                    .checked_sub(count)
                    .ok_or_else(|| self.error("excessive table specialization"))?;
                // Project each column once. Row indices refer to the same
                // checked, immutable source edge throughout this store.
                let columns = self.builder.table_columns(
                    edge,
                    source.iter().map(|(name, _)| name.as_str()),
                    self.syntax,
                )?;
                let mut values = Vec::new();
                for i in 1..=*rows {
                    let index = self
                        .builder
                        .constant(BuiltinSchema::U64, ValueDataDraft::U64(i));
                    values.push(
                        self.builder
                            .select_table_cells(&columns, index, self.syntax)?,
                    );
                }
                self.store_table(module, source, values, to, site, None)
            }
            _ if let Some(raw) = Scalar::declared(edge, from) => {
                Ok(self.convert_kind(module, raw, to, site)?.edge())
            }
            (Kind::Matrix(..), Kind::Matrix(..)) => self.store_matrix(edge, from, to),
            (Kind::Nominal { repr: source, .. }, Kind::Nominal { repr: target, .. })
                if to.can_check_nominal_sizes(from) =>
            {
                self.store_member(module, edge, source, target, site)
            }
            (Kind::Set(_) | Kind::ExactSet(..), Kind::Set(_)) if to.accepts(from) => {
                let target = self.cell_schema(to)?;
                let actual = self.builder.schema_draft(edge)?;
                if row_set_peer([actual, &target]) != Some((0, 1)) {
                    return Err(self.error("a change of aggregate storage kind"));
                }
                self.builder.conform_schema_draft(
                    edge,
                    &target,
                    self.syntax,
                    "source-semantics/incompatible-set-element-kind",
                    "set keys do not share a row kind",
                )
            }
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
                self.store_optional_payload(module, edge, a, b, site)
            }
            (Kind::Tuple(a), Kind::Tuple(b)) if a.len() == b.len() => {
                self.emission.remaining = self
                    .emission
                    .remaining
                    .checked_sub(a.len())
                    .ok_or_else(|| self.error("excessive tuple specialization"))?;
                let mut members = Vec::with_capacity(a.len());
                for (i, (source, dest)) in a.iter().zip(b).enumerate() {
                    let item = self.builder.tuple_member(edge, i, self.syntax)?;
                    members.push(self.store_member(module, item, source, dest, site)?);
                }
                self.builder.pack_tuple(members, self.syntax)
            }
            _ => Err(self.error("a change of aggregate storage kind")),
        }
    }

    pub(super) fn aggregate(
        &mut self,
        module: &Module,
        expr: &Expr,
        kind: &Kind,
        site: Destination,
    ) -> Result<PendingValue> {
        match (expr, kind) {
            (Expr::Set(entries, checked), Kind::Set(element)) => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("missing checked set keys"))?;
                if let Some(schema) = &plan.empty_set {
                    if &plan.domain != element.as_ref() {
                        return Err(self.error("incompatible empty set keys"));
                    }
                    return Ok(self.builder.empty_set(*schema.clone()));
                }
                // Materialize the producer's keys before widening the
                // completed set. Never relabel the individual matrix edges.
                let values = entries
                    .iter()
                    .zip(&plan.inputs)
                    .map(|(e, projection)| {
                        self.key_value(
                            module,
                            e,
                            &plan.domain,
                            projection,
                            Destination::Initializer,
                        )
                        .map(Some)
                    })
                    .collect::<Result<Vec<_>>>()?;
                let edge = self.builder.pack_set(values, self.syntax)?;
                if &plan.domain == element.as_ref() {
                    return Ok(edge);
                }
                self.store_member(
                    module,
                    edge,
                    &Kind::Set(Box::new(plan.domain.clone())),
                    kind,
                    site,
                )
            }
            (
                Expr::Map {
                    entries, checked, ..
                },
                Kind::Map(k, v),
            ) => {
                let plan = checked
                    .get()
                    .filter(|p| &p.domain == k.as_ref())
                    .ok_or_else(|| self.error("missing checked map keys"))?;
                let values = entries
                    .iter()
                    .zip(&plan.inputs)
                    .map(|((key, value), projection)| {
                        let a =
                            self.key_value(module, key, k, projection, Destination::Initializer)?;
                        let b = self.value(module, value, v, Destination::Initializer)?;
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
                        self.value(module, entry, field, Destination::Initializer)
                    })
                    .collect::<Result<Vec<_>>>()?;
                self.builder.pack_tuple(members, self.syntax)
            }
            (Expr::Record(entries), Kind::Record(fields)) => {
                let mut members = Vec::with_capacity(fields.len());
                for (key, annotation, expr) in entries {
                    let (_, field) = fields
                        .iter()
                        .find(|(name, _)| name == key)
                        .ok_or_else(|| self.error("unknown record field"))?;
                    let input = annotation.as_ref().unwrap_or(field);
                    let value = self.value(module, expr, input, Destination::Initializer)?;
                    let value = self.store_member(module, value, input, field, site)?;
                    members.push((key.clone(), value));
                }
                self.builder.pack_record(members, self.syntax)
            }
            (
                Expr::Comprehension {
                    checked,
                    clauses,
                    value,
                    target,
                },
                _,
            ) => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("missing checked iteration"))?;
                use crate::draft16::Clause;
                let steps = plan.steps(clauses).map_err(|e| self.error(e))?;
                let (element, set) = match &plan.result {
                    Kind::Matrix(element, _) => (element, false),
                    Kind::Set(element) | Kind::ExactSet(element, _) => (element, true),
                    _ => return Err(self.error("expected collection yield")),
                };
                // Inline ranges are evaluated at the generator, after
                // collection setup. A previously bound range is a capture.
                let first = match steps.first() {
                    Some(Clause::Generator(_, source)) if !matches!(source, Expr::Range(..)) => {
                        Some(self.value(
                            module,
                            source,
                            &plan.sources[0].source,
                            Destination::Operand,
                        )?)
                    }
                    _ => None,
                };
                let syntax = self.syntax;
                let erase = self.builder.collection_identities;
                // A refutable pattern has a fixed count only for an entirely
                // closed source. Never infer it from the outer source length.
                let expected = if plan.sources.iter().any(|g| g.refutable) {
                    Some(&plan.result)
                } else {
                    (site == Destination::Return).then_some(kind)
                };
                let return_columns = match expected {
                    Some(Kind::Matrix(_, axes)) => match axes.as_slice() {
                        [Size::Fixed(1), Size::Fixed(columns)] => Some(*columns),
                        _ => None,
                    },
                    _ => None,
                };
                let output = plan
                    .blocks
                    .as_ref()
                    .map_or(element.as_ref(), |blocks| &blocks.item);
                let shape = comprehension::CollectionShape {
                    blocks: plan.blocks.is_some(),
                    rows: match kind {
                        Kind::Matrix(_, axes) => match axes.first() {
                            Some(Size::Fixed(rows)) => Some(*rows),
                            _ => None,
                        },
                        _ => None,
                    },
                    columns: return_columns,
                };
                let result = self.builder.resolved_collection(
                    syntax,
                    set,
                    shape,
                    |builder, start, events| {
                        let mut scope = self.scope.clone();
                        let mut sources = plan.sources.iter();
                        for (i, step) in steps.into_iter().enumerate() {
                            let mut frame = Scalars {
                                builder,
                                depth: self.depth,
                                scope: &scope,
                                program: self.program,
                                syntax,
                                emission: self.emission,
                            };
                            let (pattern, source) = match step {
                                Clause::Filter(test) => {
                                    let test = frame.value(
                                        module,
                                        test,
                                        &Kind::Bool,
                                        Destination::Operand,
                                    )?;
                                    events.push((
                                        builder.nodes.len(),
                                        comprehension::Qualifier::Filter(test),
                                    ));
                                    continue;
                                }
                                Clause::Define(stmt) => {
                                    let (name, edge) =
                                        frame.lexical_statement(module, stmt, &scope)?;
                                    let name = name
                                        .ok_or_else(|| frame.error("missing comprehension name"))?;
                                    scope.insert(name, edge);
                                    continue;
                                }
                                Clause::Generator(pattern, source) => (pattern, source),
                            };
                            let binding = sources
                                .next()
                                .ok_or_else(|| frame.error("missing generator evidence"))?;
                            let edge = if i == 0
                                && let Some(edge) = first
                            {
                                edge
                            } else {
                                frame.value(
                                    module,
                                    source,
                                    &binding.source,
                                    Destination::Operand,
                                )?
                            };
                            let edge = if let Some(cast) = &binding.conversion {
                                frame.checked_cast(edge, cast, false, pattern.syntax.syntax())?
                            } else {
                                edge
                            };
                            let anchor = SourceSemanticAnchor::for_node(pattern.syntax.syntax());
                            let fields = &binding.fields;
                            let items = builder.resolved_generator(
                                edge,
                                &pattern.syntax,
                                &binding.layout,
                                start,
                                events,
                            )?;
                            for (name, field) in binding.names.iter().zip(fields) {
                                let item = items.get(name).ok_or_else(|| {
                                    internal(
                                        anchor,
                                        format!("missing checked pattern binding {name}"),
                                    )
                                })?;
                                scope.insert(name, Operand::Value(*item, field, None));
                            }
                        }
                        let mut body = Scalars {
                            builder,
                            depth: self.depth,
                            scope: &scope,
                            program: self.program,
                            syntax,
                            emission: self.emission,
                        };
                        let edge = body.value(module, value, output, Destination::Operand)?;
                        Ok(if erase {
                            body.builder.elide_integer_identity(edge)
                        } else {
                            edge
                        })
                    },
                )?;

                if let crate::draft16::IterationTarget::Map { store, .. } = target {
                    let cast = store.get().ok_or_else(|| self.error("missing map yield"))?;
                    let map = self.checked_cast(result, cast, false, syntax)?;
                    return self.store_member(module, map, &cast.result, kind, site);
                }
                if set {
                    return self.store_member(module, result, &plan.result, kind, site);
                }
                // A filter's physical yield count, not the generator's
                // capacity, must satisfy the receiving declaration.
                let produced = Kind::Matrix(
                    element.clone(),
                    self.builder.matrix_axes(result, self.syntax)?,
                );
                self.store_member(module, result, &produced, kind, site)
            }
            (Expr::Matrix(rows, checked), Kind::Matrix(element, _) | Kind::Set(element)) => {
                if let Some(crate::draft16::CheckedAssembly::Blocks { rows: joins, stack }) =
                    checked.get().map(Box::as_ref)
                {
                    let syntax = checked.source.as_ref().unwrap_or(self.syntax);
                    let mut outputs = Vec::with_capacity(rows.len());
                    for (row, join) in rows.iter().zip(joins) {
                        let edge =
                            self.checked_call(module, HORIZONTAL_CONCAT, row, join, syntax)?;
                        outputs.push(edge);
                    }
                    let (edge, produced) = if let Some(stack) = stack {
                        let mut values = Vec::with_capacity(outputs.len());
                        for ((edge, from), param) in outputs
                            .into_iter()
                            .zip(&stack.inputs)
                            .zip(&stack.signature.inputs)
                        {
                            let edge = self.store_matrix(edge, from, &param.kind)?;
                            values.push(Operand::Value(edge, &param.kind, None));
                        }
                        let edge = self.invoke(VERTICAL_CONCAT, stack, values, None, syntax)?;
                        (edge, &stack.signature.result)
                    } else {
                        (outputs[0], &joins[0].signature.result)
                    };
                    return self.store_member(module, edge, produced, kind, site);
                }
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
                            values.push(Some(self.value(
                                module,
                                cell,
                                element,
                                Destination::Initializer,
                            )?));
                        }
                        cells.push(values);
                    }
                    self.builder
                        .assemble_matrix(cells, Some(&schema), false, self.syntax)?
                };
                let produced = Kind::Matrix(
                    element.clone(),
                    self.builder.matrix_axes(value, self.syntax)?,
                );
                self.store_member(module, value, &produced, kind, site)
            }
            (
                Expr::Table {
                    columns: declaration,
                    rows,
                    checked,
                },
                Kind::Table(columns, _),
            ) => {
                use crate::draft16::TablePlan;
                let table = checked
                    .get()
                    .ok_or_else(|| self.error("missing table assembly"))?;
                let source = &table.fields;
                let mut dynamic = match &table.plan {
                    TablePlan::Rows { dynamic } => dynamic.iter(),
                    TablePlan::Columns { inputs, extent } => {
                        let syntax = checked.source.as_ref().unwrap_or(self.syntax);
                        let headers = source
                            .iter()
                            .map(|(name, k)| Ok((name.clone(), Some(self.cell_schema(k)?))))
                            .collect::<Result<Vec<_>>>()?;
                        let vectors = rows[0]
                            .iter()
                            .zip(inputs)
                            .map(|(expr, input)| {
                                Ok((
                                    self.value(module, expr, input, Destination::Column)?,
                                    syntax.clone(),
                                ))
                            })
                            .collect::<Result<Vec<_>>>()?;
                        let table =
                            self.builder
                                .assemble_table(headers, vec![vectors], syntax.clone())?;
                        let produced = Kind::Table(source.clone(), extent.clone());
                        return self.store_member(
                            module,
                            table,
                            &produced,
                            kind,
                            Destination::Initializer,
                        );
                    }
                };
                let mut values = Vec::new();
                for row in rows {
                    if row.len() != columns.len() {
                        return Err(self.error("inconsistent table row width"));
                    }
                    let mut cells = Vec::new();
                    for (cell, (_, kind)) in row.iter().zip(source) {
                        let input = if kind == &Kind::Dynamic {
                            dynamic
                                .next()
                                .ok_or_else(|| self.error("missing dynamic table input"))?
                        } else {
                            kind
                        };
                        cells.push(self.value(module, cell, input, Destination::Column)?);
                    }
                    values.push(cells);
                }
                self.store_table(
                    module,
                    source,
                    values,
                    kind,
                    Destination::Initializer,
                    Some(declaration),
                )
            }
            _ => Err(self.error("an unsupported aggregate expression")),
        }
    }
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
        operation: &CheckedOperation,
    ) -> Result<PendingValue> {
        // A scalar broadcasts. A row must supply exactly one lane
        // for each occurrence, even when some ordinals repeat.
        if matches!(rhs_kind, Kind::Matrix(..)) {
            let a = self.builder.matrix_axes(index, self.syntax)?;
            let b = self.builder.matrix_axes(right.edge(), self.syntax)?;
            if a.len() != b.len() {
                return Err(self.error("selector and update ranks differ"));
            }
            let mut checks = SizeChecks::default();
            for (i, (x, y)) in a.iter().zip(&b).enumerate() {
                if !matches!((x, y), (Size::Fixed(m), Size::Fixed(n)) if m == n) {
                    let axis = MatrixAxis::new(&[], i);
                    checks.require(
                        Extent::InputAxis(0, axis.clone()),
                        Extent::InputAxis(1, axis),
                    );
                }
            }
            let inputs = [index, right.edge()];
            self.builder
                .require_extents(&checks, |i| inputs.get(i).copied(), None, self.syntax)?;
        }
        let schema = self.builder.schema_draft_of(current)?;
        let syntax = self.syntax;
        self.builder
            .ordered_fold(index, current, &schema, syntax, |builder, state, pos| {
                let ordinal = builder.select_values(index, vec![Some(pos)], syntax)?;
                let (old, _, place) = builder.document_assignment_selection(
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
                    emission: self.emission,
                    scope: &Scope::new(),
                };
                let old = old.ok_or_else(|| step.error("missing scatter accumulator"))?;
                let rhs = match rhs_kind {
                    Kind::Matrix(element, _) => {
                        step.lane(right.edge(), pos, step.numeric(element)?)?
                    }
                    _ => right,
                };
                let value = step.compound_result(old, rhs, operation)?;
                let stored = step.convert(value, k, Destination::Compound)?.edge();
                step.builder.emit_addressed_update(place, stored, syntax)
            })
    }

    /// Use the maintained addressed kernel only when it implements the
    /// complete lane plan. Never gather the left side before a compound write.
    fn matrix_update(
        &mut self,
        module: &Module,
        target: &Expr,
        op: &str,
        rhs: &Expr,
        current: PendingValue,
        kind: &Kind,
        checked: Option<&crate::draft16::CheckedBinary>,
        assignment: Option<&Kind>,
    ) -> Result<Option<PendingValue>> {
        let Kind::Matrix(element, _) = kind else {
            return Ok(None);
        };
        let Some((_, path)) = target.place_path() else {
            return Ok(None);
        };
        if path.iter().any(|stage| matches!(stage, Expr::Field(..))) {
            return Ok(None);
        }
        let single = path.len() == 1;
        let mut nested = (path.len() > 1)
            .then(|| MatrixAssignment::new(self.builder, current))
            .transpose()?;
        let mut place = None;
        let mut linear = None;
        for stage in path {
            let source = |builder: &mut SemanticBuilder| match &mut nested {
                Some(chain) => chain.view(builder),
                None => current,
            };
            let (selectors, syntax) = match stage {
                Expr::Index(_, key, site) => {
                    let plan = site
                        .get()
                        .ok_or_else(|| self.error("missing checked matrix index"))?;
                    if single && plan.indices.is_none() {
                        return Ok(None);
                    }
                    let kind = plan
                        .indices
                        .as_ref()
                        .or(plan.ordinal.as_ref())
                        .ok_or_else(|| self.error("missing checked selector kind"))?;
                    let edge = self.matrix_selector(module, source, 0, key, kind)?;
                    if single && !matches!(kind, Kind::Matrix(cell, _) if **cell == Kind::Bool) {
                        linear = Some(edge);
                    }
                    (vec![Some(edge)], site.source.as_ref())
                }
                Expr::Axis(_, indices, site) => {
                    let plan = site
                        .get()
                        .ok_or_else(|| self.error("missing checked matrix axes"))?;
                    if single {
                        if !matches!(plan.result, Kind::Matrix(..)) {
                            return Ok(None);
                        }
                        if op != "=" && plan.inputs.iter().all(Option::is_none) {
                            continue;
                        }
                    }
                    (
                        self.axis_selectors(module, source, indices, &plan.inputs)?,
                        site.source.as_ref(),
                    )
                }
                _ => unreachable!("subscript path"),
            };
            let syntax = syntax.unwrap_or(self.syntax);
            if let Some(chain) = &mut nested {
                chain.push(self.builder, selectors, syntax)?;
            } else {
                place = Some(
                    self.builder
                        .document_assignment_selection(current, selectors, syntax, false)?
                        .2,
                );
            }
        }
        let place = nested.map(|chain| chain.place).or(place);
        if op == "=" {
            let receiver =
                assignment.ok_or_else(|| self.error("missing indexed assignment receiver"))?;
            let replacement = self.value(module, rhs, receiver, Destination::Assignment)?;
            let place = place.ok_or_else(|| self.error("missing matrix selector"))?;
            return self
                .builder
                .emit_addressed_update(place, replacement, self.syntax)
                .map(Some);
        }
        let proof = checked.ok_or_else(|| self.error("missing matrix update plan"))?;
        let Some(operation @ CheckedOperation::Arithmetic(operator, plan)) = &proof.operation
        else {
            return Err(self.error("missing checked matrix arithmetic"));
        };
        let right = self.arithmetic_operand(module, rhs, &proof.right)?;
        let Some(place) = place else {
            let result = self.compound_result(current, right, operation)?;
            return self
                .store_matrix(result.edge(), &proof.result, kind)
                .map(Some);
        };
        // The addressed owner applies each occurrence to the current
        // candidate. Do not preconvert a matrix of later RHS lanes before
        // an earlier accumulator or store check can fail.
        let k = self.numeric(element)?;
        let incoming = plan
            .right
            .kind()
            .ok_or_else(|| self.error("missing checked update operand"))?;
        if !place.accepts_arithmetic(
            k,
            *operator,
            plan,
            linear.is_some(),
            matches!(proof.right, Kind::Matrix(..)),
        ) {
            let Some(index) = linear else {
                return Err(self.error("selection requires an ordered per-lane conversion"));
            };
            return self
                .ordered_value(|frame| {
                    frame.fold_scatter(current, index, right, &proof.right, k, operation)
                })
                .map(Some);
        }
        let name = operator_name(*operator).0;
        self.builder.verify_resolved_operator(name, self.syntax)?;
        let replacement = if matches!(proof.right, Kind::Matrix(..)) {
            right.edge()
        } else {
            let input = plan.steps[1]
                .target(
                    incoming,
                    plan.result
                        .kind()
                        .ok_or_else(|| self.error("missing matrix result"))?,
                )
                .map_err(|e| self.error(e))?;
            self.convert(right, &input, Destination::Operand)?.edge()
        };
        self.builder
            .emit_resolved_indexed_compound(place, replacement, name, self.syntax)
            .map(Some)
    }

    pub(super) fn updated_value(
        &mut self,
        module: &Module,
        target: &Expr,
        op: &str,
        rhs: &Expr,
        current: PendingValue,
        kind: &Kind,
        checked: Option<&crate::draft16::CheckedBinary>,
        assignment: Option<&Kind>,
    ) -> Result<PendingValue> {
        // A whole-place store consumes the same checked destination as a
        // declaration. Only a selection needs the containing value's address.
        if op == "=" && matches!(target, Expr::Name(_)) {
            return self.value(module, rhs, kind, Destination::Assignment);
        }
        if let Some(next) =
            self.matrix_update(module, target, op, rhs, current, kind, checked, assignment)?
        {
            return Ok(next);
        }
        if matches!(kind, Kind::Nominal { .. }) {
            return Err(self.error("nominal values require whole-value replacement"));
        }
        let mut layers = Vec::new();
        let mut fields = None;
        let (old, destination) = if matches!(kind, Kind::Numeric(_) | Kind::Bool | Kind::String) {
            (Some(current), kind)
        } else if let Expr::Field(base, names, site) = target
            && names.len() > 1
        {
            let plan = site
                .get()
                .ok_or_else(|| self.error("missing checked fields"))?;
            let source = self.address_base(module, base, &plan.base, &mut layers)?;
            fields = Some((source, names, site.source.as_ref().unwrap_or(self.syntax)));
            (None, &plan.result)
        } else {
            self.resolve_cell(module, target, Some((&mut layers, op != "=")))?
        };
        let mut value = if op == "=" {
            self.value(module, rhs, destination, Destination::Assignment)?
        } else if matches!(
            checked.and_then(|c| c.operation.as_ref()),
            Some(CheckedOperation::Concatenate)
        ) {
            let old = old.ok_or_else(|| self.error("missing string update operand"))?;
            let right = self.value(module, rhs, destination, Destination::Compound)?;
            self.builder
                .emit_string_concatenation(old, right, self.syntax)?
        } else {
            let k = self.numeric(destination)?;
            let old = old.ok_or_else(|| self.error("missing compound update operand"))?;
            let checked = checked.ok_or_else(|| self.error("missing compound decision"))?;
            let operation = checked
                .operation
                .as_ref()
                .ok_or_else(|| self.error("missing checked compound operation"))?;
            let operand = self.arithmetic_operand(module, rhs, &checked.right)?;
            let result = self.compound_result(old, operand, operation)?;
            self.convert(result, k, Destination::Compound)?.edge()
        };
        if let Some((source, names, syntax)) = fields {
            value = self
                .builder
                .replace_fields(source, names, value, syntax, self.syntax)?;
        }
        for place in layers.into_iter().rev() {
            value = self
                .builder
                .emit_addressed_update(place, value, self.syntax)?;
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
        site: Destination,
        declaration: Option<&[(String, Option<Kind>)]>,
    ) -> Result<PendingValue> {
        let Kind::Table(columns, count) = destination else {
            return Err(self.error("missing checked table type"));
        };
        if matches!(count, Size::Fixed(n) if *n != values.len() as u64)
            || source.iter().map(|p| &p.0).ne(columns.iter().map(|p| &p.0))
        {
            return Err(self.error("inconsistent checked table shape"));
        }
        // An inferred field has the actual producer's dimension bindings.
        // Rebuilding them from the erased axis would lose live witnesses.
        let headers = columns
            .iter()
            .enumerate()
            .map(|(i, (name, k))| {
                let infer = declaration.is_some_and(|d| d[i].1.is_none() && source[i].1 == *k);
                Ok((
                    name.clone(),
                    if infer {
                        None
                    } else {
                        Some(self.cell_schema(k)?)
                    },
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        let mut converted = Vec::with_capacity(values.len());
        for row in values {
            if row.len() != columns.len() {
                return Err(self.error("inconsistent table row width"));
            }
            let mut cells = Vec::with_capacity(row.len());
            for (edge, ((_, from), (_, to))) in row.into_iter().zip(source.iter().zip(columns)) {
                let edge = self.store_member(module, edge, from, to, site)?;
                cells.push((edge, self.syntax.clone()));
            }
            converted.push(cells);
        }
        self.builder
            .assemble_table(headers, converted, self.syntax.clone())
    }

    pub(super) fn conform_optional(
        &mut self,
        edge: PendingValue,
        payload: &Kind,
    ) -> Result<PendingValue> {
        // A tuple retains each member's axes in the private frame, even
        // when no present value supplies a schema on this arm.
        let mut schema = match payload {
            Kind::Tuple(_) => self.frame_schema(payload)?,
            _ => self.cell_schema(payload)?,
        };
        // The storage schema of a plain numeric lane omits refinements.
        // Preserve the producer's exact endpoint when the checked payload
        // has the same domain. Presence alone cannot erase that contract.
        if let Kind::Numeric(kind) = payload
            && kind.unit.is_scalar()
            && let Some(bounds) = &kind.interval
            && !matches!(edge, PendingValue::UnresolvedEmpty(_))
            && let SchemaBody::IntegerInterval(interval) = self.builder.schema_draft_of(edge)?.body
            && schema.body == interval.base_body()
            && *bounds == mech_core::type_system::quantity::Bounds::from_interval(interval)
        {
            schema.body = SchemaBody::IntegerInterval(interval);
        }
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
    fn store_optional_payload(
        &mut self,
        module: &Module,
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

        // A conversion of a present matrix to a set, including extra
        // optional wrappers, has one checked recursive store. Preserve
        // the absent branch at its original depth.
        let mut inner = to;
        while let Kind::Option(next) = inner {
            inner = next;
        }
        if matches!((from, inner), (Kind::Matrix(a, _), Kind::Set(b)) if a == b && !a.affine()) {
            return self.conform_optional(edge, to);
        }

        let syntax = self.syntax;
        // A fresh return size can still be symbolic in the signature.
        // Bind its actual producer layout and use the converted arm's
        // result schema for absence, without executing a surrogate store.
        let producer = self.builder.schema_draft_of(edge)?;
        let SchemaBody::Option(inner) = &producer.body else {
            return Err(self.error("missing optional producer schema"));
        };
        let pattern = crate::MatchPattern::Structural(crate::CollectionPattern::Bind {
            local: 0,
            schema: schema_component(&producer, inner),
        });
        self.builder.case_values(
            edge,
            [pattern, crate::MatchPattern::Wildcard],
            syntax,
            |builder, _, payload, output| {
                let Some(payload) = payload else {
                    let anchor = SourceSemanticAnchor::for_node(syntax);
                    return builder.conform_schema_draft(
                        PendingValue::UnresolvedEmpty(anchor),
                        output
                            .ok_or_else(|| internal(anchor, "missing present option arm".into()))?,
                        syntax,
                        "source-semantics/optional-payload",
                        "expected an absent option",
                    );
                };
                let mut graph = Scalars {
                    depth: 0,
                    builder,
                    scope: &Scope::new(),
                    program: self.program,
                    syntax,
                    emission: self.emission,
                };
                let converted = graph.store_member(module, payload, from, to, site)?;
                graph.conform_optional(converted, to)
            },
        )
    }

    pub(super) fn cell_schema(&self, k: &Kind) -> Result<SchemaDraft> {
        SemanticBuilder::checked_payload_schema(k, self.syntax)
    }

    fn key_value(
        &mut self,
        module: &Module,
        expr: &Expr,
        domain: &Kind,
        projection: &crate::draft16::CheckedKey,
        site: Destination,
    ) -> Result<PendingValue> {
        let crate::draft16::CheckedKey::Exact(source) = projection else {
            return self.value(module, expr, domain, site);
        };
        let edge = self.value(module, expr, &Kind::Numeric(source.as_ref().clone()), site)?;
        let (Kind::QuantityKey(target) | Kind::Numeric(target)) = domain else {
            return Err(self.error("invalid numeric key domain"));
        };
        let [n, d] = self
            .builder
            .numeric_scale(&source.unit, &target.unit, self.syntax)?;
        Ok(self.builder.emit_with_schema_draft(
            "core/quantity-key",
            vec![edge, n, d],
            self.cell_schema(domain)?,
            self.syntax,
            "key",
            None,
        ))
    }

    fn index_ordinal(
        &mut self,
        module: &Module,
        index: &Expr,
        kind: Option<&Kind>,
    ) -> Result<PendingValue> {
        let kind = kind.ok_or_else(|| self.error("missing checked selector representation"))?;
        self.value(module, index, kind, Destination::Operand)
    }

    /// Only relative bounds need the actual edge of an intermediate view.
    fn matrix_selector(
        &mut self,
        module: &Module,
        source: impl FnOnce(&mut SemanticBuilder) -> PendingValue,
        axis: usize,
        index: &Expr,
        kind: &Kind,
    ) -> Result<PendingValue> {
        if let Expr::Range(bounds, _, site) = index
            && let Some(plan) = site.get()
            && plan.relative
        {
            let values = bounds
                .iter()
                .zip(&plan.inputs)
                .map(|(bound, input)| self.value(module, bound, input, Destination::Operand))
                .collect::<Result<Vec<_>>>()?;
            let source = source(self.builder);
            return self.builder.matrix_selector_range(
                source,
                axis,
                values,
                plan.terminal,
                site.source.as_ref().unwrap_or(self.syntax),
            );
        }
        let selector = self.value(module, index, kind, Destination::Operand)?;
        if matches!(kind, Kind::Matrix(cell, _) if matches!(cell.as_ref(), Kind::Tuple(_))) {
            // Convert once against this view, before either the gather or
            // the ordered compound store consumes the ordinal sequence.
            let base = source(self.builder);
            return self.builder.coordinate_indices(base, selector, self.syntax);
        }
        Ok(selector)
    }

    fn axis_selectors(
        &mut self,
        module: &Module,
        mut source: impl FnMut(&mut SemanticBuilder) -> PendingValue,
        indices: &[Option<Expr>],
        inputs: &[Option<Kind>],
    ) -> Result<Vec<Option<PendingValue>>> {
        indices
            .iter()
            .zip(inputs)
            .enumerate()
            .map(|(axis, (index, kind))| match (index, kind) {
                (None, None) => Ok(None),
                (Some(index), Some(kind)) => self
                    .matrix_selector(module, &mut source, axis + 1, index, kind)
                    .map(Some),
                _ => Err(self.error("inconsistent matrix selector")),
            })
            .collect()
    }

    pub(super) fn select_cell<'a>(
        &mut self,
        module: &Module,
        expr: &'a Expr,
    ) -> Result<(PendingValue, &'a Kind)>
    where
        'g: 'a,
    {
        let (value, kind) = self.resolve_cell(module, expr, None)?;
        Ok((
            value.ok_or_else(|| self.error("missing selected value"))?,
            kind,
        ))
    }

    /// Keep each parent address so a scalar store can rebuild the containing
    /// values in reverse order without evaluating a selector a second time.
    fn address_base<'a>(
        &mut self,
        module: &Module,
        base: &'a Expr,
        kind: &Kind,
        path: &mut Vec<AssignmentPlace>,
    ) -> Result<PendingValue>
    where
        'g: 'a,
    {
        if matches!(base, Expr::Name(_)) {
            return self.value(module, base, kind, Destination::Operand);
        }
        let (value, _) = self.resolve_cell(module, base, Some((path, true)))?;
        value.ok_or_else(|| self.error("missing parent selection"))
    }

    /// Resolve the occurrence once, using the document builder's projection and
    /// assignment operations. A simple store needs the address but no old value.
    fn resolve_cell<'a>(
        &mut self,
        module: &Module,
        expr: &'a Expr,
        mut write: Option<(&mut Vec<AssignmentPlace>, bool)>,
    ) -> Result<(Option<PendingValue>, &'a Kind)>
    where
        'g: 'a,
    {
        if let Expr::Axis(base, indices, site) = expr {
            let plan = site
                .get()
                .ok_or_else(|| self.error("missing checked matrix axes"))?;
            let source = if let Some((path, _)) = &mut write {
                self.address_base(module, base, &plan.base, path)?
            } else {
                self.value(module, base, &plan.base, Destination::Operand)?
            };
            let selectors = self.axis_selectors(module, |_| source, indices, &plan.inputs)?;
            let syntax = site.source.as_ref().unwrap_or(self.syntax);
            let value = if let Some((path, read)) = write {
                let (value, _, place) = self
                    .builder
                    .document_assignment_selection(source, selectors, syntax, read)?;
                path.push(place);
                value
            } else {
                Some(self.builder.select_values(source, selectors, syntax)?)
            };
            return Ok((value, &plan.result));
        }
        let plan = match expr {
            Expr::Field(_, _, site) | Expr::Index(_, _, site) => site.get(),
            _ => None,
        }
        .ok_or_else(|| self.error("missing checked selection"))?;
        // A gather is a matrix producer even when its receiver is a set.
        // Resolve it before fusing a scalar t.column[i] into one cell.
        if let Some(indices) = &plan.indices {
            let Expr::Index(base, index, _) = expr else {
                return Err(self.error("missing gather selector"));
            };
            if write.is_some() {
                return Err(self.error("a scatter requires a matrix place"));
            }
            let data = self.value(module, base, &plan.base, Destination::Operand)?;
            let selector = self.matrix_selector(module, |_| data, 0, index, indices)?;
            let result = if plan.base == Kind::String || plan.column_gather() {
                self.builder
                    .select_values(data, vec![Some(selector)], self.syntax)?
            } else {
                self.builder.gather_values(data, selector, self.syntax)?
            };
            return Ok((Some(result), &plan.result));
        }
        let (source, selectors) = if let Some((base, key, index, first, _)) = expr.table_cell()
            && let Some(producer) = first.get()
            && matches!(producer.base, Kind::Table(..))
        {
            // Fuse either spelling of a single cell without materializing
            // the other columns.
            let table = self.value(module, base, &producer.base, Destination::Operand)?;
            let (column, parent) = self.builder.addressed_field(table, key, self.syntax)?;
            if let Some((path, _)) = &mut write {
                path.push(parent);
            }
            (
                column,
                vec![Some(self.index_ordinal(
                    module,
                    index,
                    producer.ordinal.as_ref().or(plan.ordinal.as_ref()),
                )?)],
            )
        } else if let Expr::Field(base, names, site) = expr {
            if let Some((path, read)) = write {
                let [key] = names.as_slice() else {
                    return Err(self.error("expected one parent field"));
                };
                let source = self.address_base(module, base, &plan.base, path)?;
                let (selected, parent) = self.builder.addressed_field(
                    source,
                    key,
                    site.source.as_ref().unwrap_or(self.syntax),
                )?;
                path.push(parent);
                return Ok((read.then_some(selected), &plan.result));
            }
            let source = self.value(module, base, &plan.base, Destination::Operand)?;
            let mut selected = self.builder.select_fields(
                source,
                names,
                site.source.as_ref().unwrap_or(self.syntax),
            )?;
            if plan.transpose_column() {
                selected = self.builder.transpose_value(selected, self.syntax)?;
            }
            return Ok((Some(selected), &plan.result));
        } else if let Expr::Index(base, index, _) = expr {
            let source = if let Some((path, _)) = &mut write {
                self.address_base(module, base, &plan.base, path)?
            } else {
                self.value(module, base, &plan.base, Destination::Operand)?
            };
            let selector = if let Kind::Map(key, _) = &plan.base {
                let projection = plan
                    .key
                    .as_ref()
                    .ok_or_else(|| self.error("missing map key"))?;
                self.key_value(module, index, key, projection, Destination::Operand)?
            } else if let Some(i) = plan.tuple_ordinal {
                self.builder
                    .constant(BuiltinSchema::U64, ValueDataDraft::U64(i))
            } else {
                self.index_ordinal(module, index, plan.ordinal.as_ref())?
            };
            if let Kind::Table(columns, _) = &plan.base {
                let Kind::Record(fields) = &plan.result else {
                    return Err(self.error("missing checked table row"));
                };
                if write.is_some() || fields != columns || fields.is_empty() {
                    return Err(self.error("invalid checked table row"));
                }
                self.emission.remaining = self
                    .emission
                    .remaining
                    .checked_sub(fields.len())
                    .ok_or_else(|| self.error("excessive table specialization"))?;
                let values = self.builder.table_columns(
                    source,
                    fields.iter().map(|(name, _)| name.as_str()),
                    self.syntax,
                )?;
                let cells = self
                    .builder
                    .select_table_cells(&values, selector, self.syntax)?;
                let members = fields
                    .iter()
                    .map(|(name, _)| name.clone())
                    .zip(cells)
                    .collect();
                let row = self.builder.pack_record(members, self.syntax)?;
                return Ok((Some(row), &plan.result));
            }
            (source, vec![Some(selector)])
        } else {
            return Err(self.error("unsupported cell selection"));
        };
        let value = if let Some((path, read)) = write {
            let (value, _, place) =
                self.builder
                    .document_assignment_selection(source, selectors, self.syntax, read)?;
            path.push(place);
            value
        } else {
            Some(self.builder.select_values(source, selectors, self.syntax)?)
        };
        Ok((value, &plan.result))
    }
}

impl SemanticBuilder {
    /// A column slice is equivalent to a gather only when both actual
    /// edges are rows. Otherwise preserve the selector's full shape.
    fn gather_values(
        &mut self,
        data: PendingValue,
        indices: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let row = |edge| -> Result<bool> {
            Ok(matches!(
                self.matrix_axes(edge, syntax)?.as_slice(),
                [Size::Fixed(1), _]
            ))
        };
        if self.collection_identities && row(data)? && row(indices)? {
            return self.select_values(data, vec![None, Some(indices)], syntax);
        }
        self.lift_collection(indices, "gather", syntax, |builder, ordinal| {
            builder.select_values(data, vec![Some(ordinal)], syntax)
        })
    }

    pub(in crate::source_semantics) fn checked_payload_schema(
        k: &Kind,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft> {
        if let Some(schema) = k.tag_schema() {
            return Ok(schema);
        }
        let schema = match k {
            Kind::Option(payload) => {
                let mut schema = Self::checked_payload_schema(payload, syntax)?;
                schema.body = SchemaBody::Option(Box::new(schema.body));
                return Ok(schema);
            }
            Kind::Matrix(element, axes) => {
                return checked_matrix_schema(
                    &Self::checked_payload_schema(element, syntax)?,
                    axes,
                    2,
                    syntax,
                );
            }
            Kind::Record(fields) | Kind::Table(fields, _) => {
                let members = fields.iter().map(|(name, kind)| {
                    Ok((
                        name.clone(),
                        Self::checked_payload_schema(kind, syntax)?.into(),
                    ))
                });
                let rows = match k {
                    Kind::Table(_, Size::Fixed(n)) => {
                        CardinalitySpec::Exact(DimensionExpr::Constant(*n))
                    }
                    Kind::Table(_, Size::Any) => CardinalitySpec::Dynamic { upper_bound: None },
                    Kind::Table(_, size) => {
                        return Err(SourceSemanticError {
                            code: "source-semantics/missing-size-witness",
                            message: format!("unresolved table row count {size:?}"),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        });
                    }
                    _ => return Self::record_schema(members, syntax),
                };
                return Self::named_schema(members, Some(rows), syntax);
            }
            Kind::Tuple(fields) => {
                return function_argument_shape::tuple(
                    fields
                        .iter()
                        .map(|field| Self::checked_payload_schema(field, syntax))
                        .collect::<Result<Vec<_>>>()?,
                    SourceSemanticAnchor::for_node(syntax),
                );
            }
            Kind::Map(key, value) => {
                let mut parameters = Vec::new();
                let mut field = |kind| {
                    function_argument_shape::embed(
                        &Self::checked_payload_schema(kind, syntax)?,
                        &mut parameters,
                        SourceSemanticAnchor::for_node(syntax),
                    )
                    .map(Box::new)
                };
                return Ok(SchemaDraft {
                    body: SchemaBody::Map {
                        key: field(key)?,
                        value: field(value)?,
                        cardinality: CardinalitySpec::Dynamic { upper_bound: None },
                    },
                    dimension_parameters: parameters.into_boxed_slice(),
                });
            }
            Kind::Set(element) | Kind::ExactSet(element, _) => {
                let mut schema = Self::checked_payload_schema(element, syntax)?;
                schema.body = SchemaBody::Set {
                    element: Box::new(schema.body),
                    cardinality: match k {
                        Kind::ExactSet(_, n) => CardinalitySpec::Exact(DimensionExpr::Constant(*n)),
                        _ => CardinalitySpec::Dynamic { upper_bound: None },
                    },
                };
                return Ok(schema);
            }
            Kind::String => BuiltinSchema::String,
            Kind::Bool => BuiltinSchema::Bool,
            Kind::Index => BuiltinSchema::Index,
            Kind::Dynamic => BuiltinSchema::Dynamic,
            Kind::Id => {
                return Ok(SchemaDraft {
                    body: SchemaBody::Id,
                    dimension_parameters: Box::new([]),
                });
            }
            Kind::Numeric(number) => return Ok(Self::numeric_schema(number.repr)),
            Kind::QuantityKey(_) => {
                return Ok(SchemaDraft {
                    body: crate::numeric_storage::quantity_key_schema(),
                    dimension_parameters: Box::new([]),
                });
            }
            Kind::Meta(_) => {
                return Ok(SchemaDraft {
                    body: SchemaBody::ReifiedType,
                    dimension_parameters: Box::new([]),
                });
            }
            _ => {
                return Err(SourceSemanticError {
                    code: "source-semantics/unsupported-checked-call",
                    message: format!("unsupported payload kind {k:?}"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        };
        Ok(builtin_schema_draft(schema))
    }
}
