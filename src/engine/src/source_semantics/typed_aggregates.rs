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
        Kind::Matrix(element, _) => storage_key(element),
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
    pub(super) fn aggregate(
        &mut self,
        module: &Module,
        scope: &Scope<'a>,
        locals: &Locals<'_>,
        expr: &Expr,
        kind: &Kind,
    ) -> Result<PendingValue> {
        match (expr, kind) {
            (Expr::Name(name), _) => match scope.get(name.as_str()) {
                Some(Operand::Numeric(edge, actual)) if *actual == kind => Ok(*edge),
                _ => Err(self.unsupported("a change of aggregate storage kind")),
            },
            (Expr::Binary(left, op, right), Kind::Matrix(..))
                if matches!(op.as_str(), "+" | "-") =>
            {
                let a = self.aggregate(module, scope, locals, left, kind)?;
                let b = self.aggregate(module, scope, locals, right, kind)?;
                let op = if op == "+" {
                    CanonicalOperator::Add
                } else {
                    CanonicalOperator::Subtract
                };
                self.builder.emit_operator(op, a, b, self.source)
            }
            (Expr::Matrix(rows), Kind::Matrix(element, axes)) => {
                let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice() else {
                    return Err(self.unsupported("unresolved matrix axes"));
                };
                if rows.len().max(1) as u64 != *h || rows.iter().any(|row| row.len() as u64 != *w) {
                    return Err(
                        self.unsupported("a matrix shape inconsistent with the checked axes")
                    );
                }
                let mut graph = Scalars {
                    builder: &mut self.builder,
                    aggregates: Some(scope),
                    program: self.modules,
                    syntax: self.source,
                    remaining: &mut self.remaining,
                };
                let schema = graph.cell_schema(element)?;
                if *w == 0 {
                    return Ok(graph.builder.constant_exact(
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
                        values.push(Some(graph.cell(
                            module,
                            locals,
                            cell,
                            element,
                            Destination::Initializer,
                        )?));
                    }
                    cells.push(values);
                }
                graph
                    .builder
                    .assemble_matrix(cells, Some(&schema), false, self.source)
            }
            (Expr::Table { rows, .. }, Kind::Table(columns, _)) => {
                let mut graph = Scalars {
                    builder: &mut self.builder,
                    aggregates: Some(scope),
                    program: self.modules,
                    syntax: self.source,
                    remaining: &mut self.remaining,
                };
                let headers = columns
                    .iter()
                    .map(|(name, k)| Ok((name.clone(), Some(graph.cell_schema(k)?))))
                    .collect::<Result<Vec<_>>>()?;
                let mut values = Vec::new();
                for row in rows {
                    if row.len() != columns.len() {
                        return Err(graph.error("inconsistent table row width"));
                    }
                    let mut cells = Vec::new();
                    for (cell, (_, kind)) in row.iter().zip(columns) {
                        cells.push((
                            graph.cell(module, locals, cell, kind, Destination::Column)?,
                            self.source.clone(),
                        ));
                    }
                    values.push(cells);
                }
                graph
                    .builder
                    .assemble_table(headers, values, self.source.clone())
            }
            _ => Err(self.unsupported("an unsupported aggregate expression")),
        }
    }

    pub(super) fn update_numeric_place(
        &mut self,
        module: &Module,
        scope: &mut Scope<'a>,
        locals: &mut Locals<'a>,
        target: &'a Expr,
        op: &str,
        rhs: &Expr,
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
            builder: &mut self.builder,
            aggregates: Some(scope),
            program: self.modules,
            syntax: self.source,
            remaining: &mut self.remaining,
        };
        let place = if let Kind::Numeric(k) = kind {
            Place {
                kind: k,
                cell: current,
                layers: Vec::new(),
            }
        } else {
            graph.selected_place(module, locals, target)?
        };
        let k = place.kind;
        let result = if op == "=" {
            graph.expression(module, locals, rhs, Some(k), Destination::Assignment, 0)?
        } else {
            let operand = graph.expression(module, locals, rhs, None, Destination::Operand, 0)?;
            let binary = op
                .strip_suffix('=')
                .ok_or_else(|| graph.error("invalid update operator"))?;
            graph.binary(Scalar::stored(place.cell, k), binary, operand, Some(k))?
        };
        let mut value = graph.convert(result, k, Destination::Assignment)?.edge();
        for (base, selectors, operation) in place.layers.into_iter().rev() {
            let schema = graph.builder.schema_draft_of(base)?;
            value = graph.builder.emit_addressed_update(
                base,
                value,
                selectors,
                operation,
                schema,
                self.source,
            );
        }
        let writer = graph.builder.states[id as usize].producer_node;
        graph.builder.nodes[writer as usize].inputs[0] = value;
        if let Kind::Numeric(k) = kind {
            locals.insert(root, Scalar::stored(value, k));
        }
        let next = Operand::Numeric(value, kind);
        scope.insert(root, next);
        Ok(Some(next))
    }
}

/// A projection is evaluated once, then rebuilt from the inside out. The
/// selector edges used by the read are also the ones used by the write.
pub(super) struct Place<'a> {
    pub(super) kind: &'a NumericKind,
    pub(super) cell: PendingValue,
    layers: Vec<(PendingValue, Vec<PendingValue>, &'static str)>,
}

fn address(expr: &Expr) -> Option<(&str, Option<&str>, &Expr)> {
    let (base, field, index) = match expr {
        Expr::Index(base, index) => match base.as_ref() {
            Expr::Field(parent, key) => (parent, Some(key.as_str()), index),
            _ => (base, None, index),
        },
        Expr::Field(base, key) if let Expr::Index(parent, index) = base.as_ref() => {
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
            (Expr::Bool(b), Kind::Bool) => Ok(self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(*b))),
            _ => {
                let k = self.numeric(k)?;
                let raw = self.expression(module, locals, expr, Some(k), site, 0)?;
                Ok(self.convert(raw, k, site)?.edge())
            }
        }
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
        let selector = NumericKind::scalar(Repr::U64);
        let ordinal = self.expression(
            module,
            locals,
            index,
            Some(&selector),
            Destination::Operand,
            0,
        )?;
        let ordinal = self
            .convert(ordinal, &selector, Destination::Operand)?
            .edge();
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
