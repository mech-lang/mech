//! Affine updates over one private matrix with row broadcasts.
//! A row coefficient is acquired before the first store in its row. If cells
//! from one shared row feed other rows, evaluate that row last. Within its
//! own visit each varying read still names the current column. No restriction
//! on the arithmetic DAG or the values stored in the matrix is needed.
use super::*;

impl<'p> CellWrite<'p> {
    pub(in crate::native_artifact::program::codegen) fn private_rows(
        plan: &'p Plan,
        region: &'p Region,
        matrix: usize,
    ) -> Option<Self> {
        if !region.range
            || region.output_width != 8
            || region.reduction.is_some()
            || !region.nested.is_empty()
            || region.transpose.is_some()
            || region.matrices.get(matrix)?.width != 8
        {
            return None;
        }
        let value = region.matrices[matrix].value;
        let [_, rows, columns] = super::super::super::numeric_map::fixed_geometry(
            plan.values().get(value as usize)?.definition().body(),
        )?;
        let [first, _, inner] = region.rectangle.as_ref()?.fixed()?;
        if first != 1 || inner != rows || rows == 0 || columns == 0 {
            return None;
        }
        let recipe = CellProgram::derive(plan, region)?;
        let [path] = recipe.paths.as_slice() else {
            return None;
        };
        // Multiple clipped windows could overwrite a coefficient before
        // the next window read it. Admit only a complete unmasked rectangle.
        if !path.predicates.is_empty() {
            return None;
        }
        let mut shared = None;
        let mut broadcast = false;
        for read in path.reads.iter().filter(|read| read.matrix == matrix) {
            let [row, column] = read.indices.as_slice() else {
                return None;
            };
            if row.expr != Expr::Coordinate(1) {
                if row.dependencies != [false, false]
                    || shared.as_ref().is_some_and(|other| other != row)
                {
                    return None;
                }
                shared = Some(row.clone());
                broadcast = true;
            }
            // The generic and paired row emitters hoist invariant streams.
            // Otherwise the previous value must be loaded at its own column.
            if column.expr != Expr::Coordinate(0) {
                if column.dependencies[0] {
                    return None;
                }
                broadcast = true;
            }
        }
        broadcast.then_some(Self {
            plan,
            region,
            matrix,
            recipe,
            maximum: [columns, rows],
            order: Dependency::Rows { shared },
        })
    }
}

#[derive(Clone, Copy)]
pub(super) enum RowOrder {
    Forward,
    Defer { shared: Value, last: Value },
}

impl RowOrder {
    pub(super) fn checked(
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        shared: Option<&Index>,
        rows: Value,
    ) -> Result<Self, NativeCompileError> {
        let Some(index) = shared else {
            return Ok(Self::Forward);
        };
        let one = b.ins().iconst(types::I64, 1);
        let row = streams::expression(b, context, index, [one, one])?;
        let shared = b.ins().iadd_imm(row, -1);
        let valid = b.ins().icmp(IntCC::UnsignedLessThan, shared, rows);
        require(b, valid, context.slow);
        let last = b.ins().iadd_imm(rows, -1);
        Ok(Self::Defer { shared, last })
    }

    pub(super) fn physical(self, b: &mut FunctionBuilder<'_>, ordinal: Value) -> Value {
        let Self::Defer { shared, last } = self else {
            return ordinal;
        };
        // Swapping the two ordinals is a bijection, including the case
        // shared == last. Paired rows acquire both inputs before either store.
        let earlier = b.ins().icmp(IntCC::Equal, ordinal, shared);
        let final_row = b.ins().icmp(IntCC::Equal, ordinal, last);
        let ordinary = b.ins().select(earlier, last, ordinal);
        b.ins().select(final_row, shared, ordinary)
    }
}
