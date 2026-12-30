//! Rows are ordered records. Column initializers receive their own expected
//! kinds. Reading or updating a cell keeps the checked destination boundary.

use super::*;

fn column<'a>(columns: &'a [(String, Kind)], name: &str) -> Result<(usize, &'a Kind)> {
    columns
        .iter()
        .enumerate()
        .find(|(_, (label, _))| label == name)
        .map(|(position, (_, kind))| (position, kind))
        .ok_or_else(|| format!("missing field {name}"))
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
        header: &[(String, Kind)],
        rows: &[Vec<Expr>],
        checked: &instruction::Site<CheckedTable>,
    ) -> Result<Value> {
        let mut fields = Vec::with_capacity(header.len());
        for (name, kind) in header {
            if matches!(kind, Kind::Context(_)) {
                return Err(format!("column {name} cannot store a context"));
            }
            fields.push((name.clone(), kind.clone()));
        }
        let mut items = Vec::with_capacity(rows.len());
        for (i, row) in rows.iter().enumerate() {
            if row.len() != fields.len() {
                return Err(format!("invalid width in table row {}", i + 1));
            }
            let mut cells = Vec::with_capacity(fields.len());
            let mut vectors = false;
            for ((name, kind), expr) in fields.iter().zip(row) {
                let value = (|| -> Result<Value> {
                    // A matrix-valued cell still uses its declared store.
                    // Discover a vector from the same evaluation as a scalar.
                    let site = Destination::Column;
                    let raw = self.expr(expr, Some(kind), site)?;
                    if rows.len() == 1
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
                .map_err(|e| format!("table row {}, column {name}: {e}", i + 1))?;
                cells.push(value);
            }
            if vectors {
                let inputs = cells.into_iter().map(|v| v.kind).collect::<Vec<_>>();
                let syntax = checked.source.as_ref().ok_or("missing table location")?;
                let extent =
                    crate::source_semantics::checked_table_extent(&fields, &inputs, syntax)?;
                if self.recording && self.checking() {
                    let _ = checked.set(Box::new(CheckedTable::Columns {
                        inputs,
                        extent: extent.clone(),
                    }));
                }
                return Ok(Value::unknown(&Kind::Table(fields, extent)));
            }
            items.push(Value {
                kind: Kind::Record(fields.clone()),
                data: Data::Items(cells),
            });
        }
        if self.recording && self.checking() {
            let _ = checked.set(Box::new(CheckedTable::Rows));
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
            return Err(format!(
                "table row count mismatch, expected {rows:?}, found {actual:?}"
            ));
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

    pub fn field(
        &mut self,
        base: &Expr,
        key: &str,
        site: &instruction::SelectionSite,
    ) -> Result<Value> {
        let value = self.expr(base, None, Destination::Operand)?;
        let selected = match self.repr(&value.kind)? {
            Kind::Record(fields) => {
                let (i, kind) = column(fields, key)?;
                cell(&value, i, kind)?
            }
            Kind::Table(fields, rows) => {
                let (i, kind) = column(fields, key)?;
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
                    kind: Kind::Matrix(Box::new(kind.clone()), vec![Size::Fixed(1), rows.clone()]),
                    data,
                }
            }
            _ => return Err("expected a record or table".into()),
        };
        self.record_selection(site, &value.kind, None, &selected.kind);
        Ok(selected)
    }

    /// A record field and a cell in a table row have the same destination
    /// contract. Evaluate the optional row selector once, before the RHS.
    pub fn update_cell(
        &mut self,
        target: &Expr,
        op: &str,
        rhs: &Expr,
        checked: &std::sync::OnceLock<Box<CheckedBinary>>,
    ) -> Result<bool> {
        let (base, key, row, last) = match target.table_cell() {
            Some((base, key, index, first, last)) => (base, key, Some((index, first)), last),
            None => match target {
                Expr::Field(base, key, site) => (base.as_ref(), key.as_str(), None, site),
                _ => return Ok(false),
            },
        };
        let Expr::Name(name) = base else {
            return Err("expected a mutable record or table".into());
        };
        let mut owner = self.read(name)?;
        if !self.locals.bindings.get(name).is_some_and(|b| b.mutable) {
            return Err(format!("{name} is immutable"));
        }
        let (position, kind, index) = if let Some((index, first)) = row {
            let Kind::Table(fields, rows) = self.repr(&owner.kind)? else {
                return Err("expected a mutable table".into());
            };
            let (j, kind) = column(fields, key)?;
            let selection = self.selection(index, &owner)?;
            let Selection::Scalar(i, _) = selection else {
                return Err("expected a scalar selector".into());
            };
            // Keep both selectors, including the logical column's row axes.
            let row_first = matches!(target, Expr::Field(..));
            let intermediate = if row_first {
                Kind::Record(fields.clone())
            } else {
                Kind::Matrix(Box::new(kind.clone()), vec![Size::Fixed(1), rows.clone()])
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
            (j, kind, i)
        } else {
            let Kind::Record(fields) = &owner.kind else {
                return Err("expected a mutable record".into());
            };
            let (j, kind) = column(fields, key)?;
            self.record_selection(last, &owner.kind, None, kind);
            (j, kind, None)
        };
        self.ensure_live_place(base)?;
        let replacement = match op {
            "=" => {
                let next = self.receive(rhs, Some(kind), Destination::Assignment)?;
                self.transfer(rhs, &next, name)?;
                next
            }
            "+=" | "-=" | "*=" | "/=" | "%=" => {
                let old = if row.is_some() {
                    cell(&self.element(&owner, index)?, position, kind)?
                } else {
                    cell(&owner, position, kind)?
                };
                let op = op.trim_end_matches('=');
                let operand = self.right_operand(rhs, op)?;
                let result = self.check_binary(checked, &old, op, &operand, Some(kind))?;
                self.convert(result, kind, Destination::Compound)?
            }
            _ => return Err(format!("invalid field update {op}")),
        };
        self.ensure_live_place(base)?;
        let record = if row.is_none() {
            &mut owner.data
        } else if let (Some(i), Data::Items(rows)) = (index, &mut owner.data) {
            &mut rows.get_mut(i).ok_or("table row out of bounds")?.data
        } else {
            owner.data = Data::Unknown;
            &mut owner.data
        };
        if let Data::Items(cells) = record {
            *cells.get_mut(position).ok_or("field out of bounds")? = replacement;
        } else if !matches!(record, Data::Unknown) {
            return Err("expected a record".into());
        }
        let binding = self
            .locals
            .bindings
            .get_mut(name)
            .ok_or("missing field owner")?;
        binding.value = owner.clone();
        self.facts.update(name);
        self.locals.result_name = Some(name.to_owned());
        self.locals.last = Some(owner);
        Ok(true)
    }
}
