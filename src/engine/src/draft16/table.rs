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
    pub(super) fn table(&mut self, header: &[(String, Kind)], rows: &[Vec<Expr>]) -> Result<Value> {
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
            for ((name, kind), expr) in fields.iter().zip(row) {
                let value = self
                    .member(expr, Some(kind), Destination::Column)
                    .map_err(|e| format!("table row {}, column {name}: {e}", i + 1))?;
                cells.push(value);
            }
            items.push(Value {
                kind: Kind::Record(fields.clone()),
                data: Data::Items(cells),
            });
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

    /// Both t[i].field and t.field[i] resolve the same cell. Evaluate the
    /// selector once, then check the RHS and convert before replacing the row.
    pub fn update_cell(
        &mut self,
        target: &Expr,
        op: &str,
        rhs: &Expr,
        checked: &std::sync::OnceLock<Box<CheckedBinary>>,
    ) -> Result<bool> {
        let (base, key, index, first, last) = match target {
            Expr::Field(base, key, field) if let Expr::Index(table, i, site) = base.as_ref() => {
                (table, key, i, site, field)
            }
            Expr::Index(base, i, site) if let Expr::Field(table, key, field) = base.as_ref() => {
                (table, key, i, field, site)
            }
            _ => return Ok(false),
        };
        let Expr::Name(name) = base.as_ref() else {
            return Err("expected a mutable table".into());
        };
        let mut table = self.read(name)?;
        if !self.locals.bindings.get(name).is_some_and(|b| b.mutable) {
            return Err(format!("{name} is immutable"));
        }
        let Kind::Table(fields, rows) = self.repr(&table.kind)? else {
            return Err("expected a mutable table".into());
        };
        let (j, kind) = column(fields, key)?;
        let i = self.index(index, &table)?;
        // Store both steps even when the graph can select the physical
        // column directly. A row and a logical column have different kinds.
        let intermediate = if matches!(target, Expr::Field(..)) {
            Kind::Record(fields.clone())
        } else {
            Kind::Matrix(Box::new(kind.clone()), vec![Size::Fixed(1), rows.clone()])
        };
        self.record_selection(first, &table.kind, None, &intermediate);
        self.record_selection(last, &intermediate, None, kind);
        self.ensure_live_place(base)?;
        let replacement = match op {
            "=" => {
                let next = self.receive(rhs, Some(kind), Destination::Assignment)?;
                self.transfer(rhs, &next, name)?;
                next
            }
            "+=" | "-=" | "*=" | "/=" | "%=" => {
                let old = cell(&self.element(&table, i)?, j, kind)?;
                let operand = self.expr(rhs, None, Destination::Operand)?;
                let result = self.check_binary(
                    checked,
                    &old,
                    op.trim_end_matches('='),
                    &operand,
                    Some(kind),
                )?;
                self.convert(result, kind, Destination::Compound)?
            }
            _ => return Err(format!("invalid table update {op}")),
        };
        if let (Some(i), Data::Items(rows)) = (i, &mut table.data) {
            let row = rows.get_mut(i).ok_or("table row out of bounds")?;
            let Data::Items(cells) = &mut row.data else {
                return Err("expected a table row".into());
            };
            *cells.get_mut(j).ok_or("table column out of bounds")? = replacement;
        } else {
            table.data = Data::Unknown;
        }
        let binding = self.locals.bindings.get_mut(name).ok_or("missing table")?;
        if binding.moved.is_some() {
            return Err(format!("stale owner {name}"));
        }
        binding.value = table.clone();
        self.locals.last = Some(table);
        Ok(true)
    }
}
