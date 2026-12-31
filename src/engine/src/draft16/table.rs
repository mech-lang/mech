//! Rows are ordered records. Column initializers receive their own expected
//! kinds. Reading or updating a cell keeps the checked destination boundary.

use super::*;

fn column<'a>(columns: &'a [(String, Kind)], name: &str) -> Result<(usize, &'a Kind)> {
    columns
        .iter()
        .enumerate()
        .find(|(_, (label, _))| label == name)
        .map(|(position, (_, kind))| (position, kind))
        .ok_or_else(|| format!("missing field {name}").into())
}

fn cell(row: &Value, position: usize, kind: &Kind) -> Result<Value> {
    match row.items() {
        Some(cells) => cells
            .get(position)
            .cloned()
            .ok_or("invalid row width".into()),
        None => Ok(Value::unknown(kind)),
    }
}

impl Frame<'_> {
    pub(super) fn table(
        &mut self,
        header: &[(String, Option<Kind>)],
        rows: &[Vec<Expr>],
        checked: &instruction::Site<CheckedTable>,
        hint: Option<&Kind>,
    ) -> Result<Value> {
        let mut fields = Vec::with_capacity(header.len());
        let declared = header.iter().all(|(_, kind)| kind.is_some());
        for (index, (name, annotation)) in header.iter().enumerate() {
            let kind = annotation.as_ref().or_else(|| match hint {
                Some(Kind::Table(columns, _)) => columns
                    .get(index)
                    .filter(|(key, _)| key == name)
                    .map(|(_, k)| k),
                _ => None,
            });
            if matches!(kind, Some(Kind::Context(_))) {
                return Err(format!("column {name} cannot store a context").into());
            }
            fields.push((name.clone(), kind.cloned().unwrap_or(Kind::Any)));
        }
        let mut items = Vec::with_capacity(rows.len());
        let mut dynamic = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            if row.len() != fields.len() {
                return Err(format!("invalid width in table row {}", i + 1).into());
            }
            let mut cells = Vec::with_capacity(fields.len());
            let mut vectors = false;
            for ((name, kind), expr) in fields.iter_mut().zip(row) {
                let value = (|| -> Result<Value> {
                    // A matrix-valued cell still uses its declared store.
                    // Discover a vector from the same evaluation as a scalar.
                    let site = Destination::Column;
                    if kind == &Kind::Any {
                        let cell = self.receive(expr, None, site)?;
                        if cell.kind.affine()
                            || cell.kind.has_parameters()
                            || matches!(cell.kind, Kind::Context(_) | Kind::Function(_) | Kind::Any)
                        {
                            return Err("cannot infer a storable table field".into());
                        }
                        *kind = cell.kind.clone();
                        if kind == &Kind::Dynamic {
                            dynamic.push(cell.kind.clone());
                        }
                        self.transfer(expr, &cell, "aggregate")?;
                        return Ok(cell);
                    }
                    if kind == &Kind::Dynamic {
                        let payload = self.receive(expr, None, site)?;
                        if !crate::source_semantics::dynamic_table_input(&payload.kind) {
                            return Err(
                                "dynamic table cell would lose its checked kind or ownership"
                                    .into(),
                            );
                        }
                        dynamic.push(payload.kind);
                        return Ok(Value::unknown(kind));
                    }
                    let raw = self.expr(expr, Some(kind), site)?;
                    if declared
                        && rows.len() == 1
                        && matches!(raw.kind, Kind::Matrix(..))
                        && !matches!(kind, Kind::Matrix(..) | Kind::Option(_))
                    {
                        vectors = true;
                        return Ok(raw);
                    }
                    let value = self.finish_receiver(expr, raw, Some(kind), site)?;
                    self.transfer(expr, &value, "aggregate")?;
                    Ok(value)
                })()
                .map_err(|e| e.context(format_args!("table row {}, column {name}", i + 1)))?;
                cells.push(value);
            }
            if vectors {
                let inputs = cells.into_iter().map(|v| v.kind).collect::<Vec<_>>();
                let syntax = checked.source.as_ref().ok_or("missing table location")?;
                let extent =
                    crate::source_semantics::checked_table_extent(&fields, &inputs, syntax)?;
                if self.recording && self.checking() {
                    let _ = checked.set(Box::new(CheckedTable {
                        fields: fields.clone(),
                        plan: TablePlan::Columns {
                            inputs,
                            extent: extent.clone(),
                        },
                    }));
                }
                return Ok(Value::unknown(&Kind::Table(fields, extent)));
            }
            items.push(Value {
                kind: Kind::Record(fields.clone()),
                data: Data::Items(cells),
            });
        }
        if fields.iter().any(|(_, k)| *k == Kind::Any) {
            return Err(CheckError::new(
                "source-semantics/unresolved-table-column-kind",
                "a table field requires a kind or an input".to_owned(),
            ));
        }
        if self.recording && self.checking() {
            let _ = checked.set(Box::new(CheckedTable {
                fields: fields.clone(),
                plan: TablePlan::Rows { dynamic },
            }));
        }
        Ok(Value {
            kind: Kind::Table(fields, Size::Fixed(rows.len() as u64)),
            data: Data::Items(items),
        })
    }

    pub(super) fn convert_table(
        &mut self,
        mut value: Value,
        target: &[(String, Kind)],
        rows: &Size,
        site: Destination,
    ) -> Result<Value> {
        let Kind::Table(source, actual) = &value.kind else {
            return Err("expected a table".into());
        };
        if matches!((actual,rows),(Size::Fixed(n), Size::Fixed(m)) if n!=m) {
            return Err(
                format!("table row count mismatch, expected {rows:?}, found {actual:?}").into(),
            );
        }
        if !source
            .iter()
            .map(|(k, _)| k)
            .eq(target.iter().map(|(k, _)| k))
        {
            return Err("table column names or order do not match".into());
        }
        if target != source {
            if let Data::Items(items) = &mut value.data
                && !items.is_empty()
            {
                for row in items {
                    let Data::Items(cells) = &mut row.data else {
                        return Err("expected a table row".into());
                    };
                    if cells.len() != target.len() {
                        return Err("invalid table row width".into());
                    }
                    for (value, (_, kind)) in cells.iter_mut().zip(target) {
                        *value = self.convert(value.clone(), kind, site)?;
                    }
                    row.kind = Kind::Record(target.to_vec());
                }
            } else {
                for ((_, from), (_, to)) in source.iter().zip(target) {
                    self.convert(Value::unknown(from), to, site)?;
                }
            }
        }
        value.kind = Kind::Table(target.to_vec(), actual.clone());
        Ok(value)
    }

    pub(in crate::draft16) fn field(
        &mut self,
        base: &Expr,
        names: &[String],
        site: &instruction::SelectionSite,
        usage: FieldUse,
    ) -> Result<Value> {
        if usage != FieldUse::Write {
            self.open_input(base)?;
        }
        let value = self.expr(base, None, Destination::Operand)?;
        if value.kind == Kind::Dynamic && usage != FieldUse::Write && names.len() == 1 {
            self.flow.may_fail = true;
            self.record_selection(site, &value.kind, None, &Kind::Dynamic);
            return Ok(Value::unknown(&Kind::Dynamic));
        }
        self.project_fields(&value, names, site, usage)
            .map(|(selected, _)| selected)
    }

    /// One field selects the member itself. A swizzle constructs a tuple in
    /// selector order, including repeated reads of copyable fields.
    pub(super) fn project_fields(
        &self,
        value: &Value,
        names: &[String],
        site: &instruction::SelectionSite,
        usage: FieldUse,
    ) -> Result<(Value, Vec<usize>)> {
        let write = usage == FieldUse::Write;
        let (fields, rows) = match self.repr(&value.kind)? {
            Kind::Record(fields) => (fields, None),
            Kind::Table(fields, rows) if !write => (fields, Some(rows)),
            _ => return Err("expected a record or table".into()),
        };
        let mut offsets = Vec::with_capacity(names.len());
        let mut items = Vec::with_capacity(names.len());
        for name in names {
            let (i, kind) = column(fields, name)?;
            if kind.affine() && offsets.contains(&i) {
                return Err(format!("stale owner, repeated field {name}").into());
            }
            let member = if let Some(rows) = rows {
                let axes = usage.axes(rows, names.len()).to_vec();
                let data = if let Some(items) = value.items() {
                    Data::Items(
                        items
                            .iter()
                            .map(|row| cell(row, i, kind))
                            .collect::<Result<_>>()?,
                    )
                } else {
                    Data::Unknown
                };
                Value {
                    kind: Kind::Matrix(Box::new(kind.clone()), axes),
                    data,
                }
            } else {
                let mut member = cell(value, i, kind)?;
                if write {
                    member.kind = kind.clone();
                }
                member
            };
            offsets.push(i);
            items.push(member);
        }
        let selected = match items.len() {
            0 => return Err("empty field selection".into()),
            1 => items.pop().unwrap(),
            _ => Value {
                kind: Kind::Tuple(items.iter().map(|item| item.kind.clone()).collect()),
                data: Data::Items(items),
            },
        };
        self.record_selection(site, &value.kind, None, &selected.kind);
        Ok((selected, offsets))
    }

    /// Tables have one physical layout for both t[i].x and t.x[i]. Resolve
    /// the column once and keep the two semantic views in source order.
    pub(super) fn table_place(&mut self, owner: &Value, target: &Expr) -> Result<IndexedPlace> {
        let (base, key, index, first, last) = target.table_cell().ok_or("expected a table cell")?;
        let Kind::Table(fields, rows) = self.repr(&owner.kind)? else {
            return Err("expected a mutable table".into());
        };
        let (j, kind) = column(fields, key)?;
        let selection = self.selection(index, owner)?;
        let Selection::Scalar(i, _) = selection else {
            return Err("expected a scalar selector".into());
        };
        let row_first = matches!(target, Expr::Field(..));
        let intermediate = if row_first {
            Kind::Record(fields.clone())
        } else {
            Kind::Matrix(
                Box::new(kind.clone()),
                FieldUse::Member.axes(rows, 1).to_vec(),
            )
        };
        self.record_selection(
            first,
            &owner.kind,
            row_first.then_some(&selection),
            &intermediate,
        );
        self.record_selection(
            last,
            &intermediate,
            (!row_first).then_some(&selection),
            kind,
        );
        self.ensure_live_place(base)?;
        let mut selected = cell(&self.element(owner, i)?, j, kind)?;
        selected.kind = kind.clone();
        Ok(IndexedPlace {
            parents: vec![i],
            selected,
            layout: Layout::Cell,
            offsets: Some(vec![j]),
            logical: None,
        })
    }
}
