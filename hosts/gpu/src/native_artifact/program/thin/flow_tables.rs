//! A thin table of column vectors shares those vectors with each projection.
use super::{D, Flow, Id, Result, S, ValueData, backend, matrix};
use cranelift_codegen::ir::{InstBuilder, condcodes::IntCC};
use mech_core::{CardinalitySpec, SchemaField};
use mech_engine::native_artifact::NativeScalarKind;

fn column_width(element: &S) -> Result<usize> {
    if *element == S::String {
        Ok(3)
    } else if *element == S::Index || NativeScalarKind::from_schema_body(element).is_some() {
        Ok(1)
    } else {
        Err(backend("unsupported thin table column kind"))
    }
}

pub(super) fn width(columns: &[SchemaField]) -> Result<usize> {
    columns.iter().try_fold(0_usize, |total, column| {
        total.checked_add(column_width(&column.schema)?)
            .ok_or_else(|| backend("thin table width overflows"))
    })
}

impl Flow<'_, '_, '_> {
    pub(super) fn pack_table_columns(&mut self, inputs: &[Id], output: Id) -> Result<()> {
        let S::Table { columns, rows: CardinalitySpec::Exact(rows) } = self.schema(output).body() else {
            return Err(backend("thin table requires an exact row count"));
        };
        if columns.len() != inputs.len() || inputs.is_empty() {
            return Err(backend("thin table requires one vector per column"));
        }
        for (column, &input) in columns.iter().zip(inputs) {
            let body = self.schema(input).body();
            if !matches!(body, S::Matrix { element, dimensions }
                if element.as_ref() == &column.schema && mech_core::table_vector_axis(dimensions).is_some())
                || !(matrix::is_text_vector(body) || matrix::is_word_matrix(body))
            {
                return Err(backend("thin table requires typed column vectors"));
            }
        }
        let fixed = if let D::Constant(fixed) = rows { Some(*fixed) } else { None };
        let [first, rest @ ..] = inputs else { unreachable!() };
        let length = self.matrix_source_elements(*first)?;
        if let Some(fixed) = fixed {
            let different = self.body.b.ins().icmp_imm(IntCC::NotEqual, length, fixed as i64);
            self.body.reject(different, self.body.failure);
        }
        for &input in rest {
            let found = self.matrix_source_elements(input)?;
            let different = self.body.b.ins().icmp(IntCC::NotEqual, found, length);
            self.body.reject(different, self.body.failure);
        }
        let lanes = inputs.iter().flat_map(|&input| self.get(input)).collect::<Vec<_>>();
        self.write(output, &lanes)
    }

    pub(super) fn project_table_column(&mut self, table: Id, field: Id, output: Id) -> Result<()> {
        let S::Table { columns, .. } = self.schema(table).body() else {
            return Err(backend("thin table projection requires a table"));
        };
        let Some(ValueData::Id(field)) = self.constant(field) else {
            return Err(backend("thin table projection requires a constant field"));
        };
        let mut offset = 0;
        let mut selected = None;
        for column in columns {
            let lanes = column_width(&column.schema)?;
            if mech_core::hash_str(&column.name) == *field {
                if selected.is_some() {
                    return Err(backend("ambiguous thin table field"));
                }
                selected = Some((offset, lanes));
            }
            offset += lanes;
        }
        let (offset, len) = selected.ok_or_else(|| backend("unknown thin table field"))?;
        let lanes = self.get(table);
        self.write(output, &lanes[offset..offset + len])
    }
}
