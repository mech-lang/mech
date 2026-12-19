//! Shape witnesses and direct calls for the thin host's dense matrix operations.
use super::{Action, D, Flow, Helper, Id, IntCC, MemFlags, P, Read, Result, S, Scalar, U64, Value, backend, types};
use cranelift_codegen::ir::InstBuilder;
use cranelift_frontend::Variable;
use mech_engine::{ComprehensionKind, MatrixBlockRows, native_artifact::{NativeCollectionResult, NativeProgramCollection}};
use mech_core::{FloatWidth, IntegerWidth};

const F64: S = S::FloatingPoint(FloatWidth::W64);

pub(super) fn is_float_matrix(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if element.as_ref() == &F64 && dimensions.len() == 2)
}

fn selector_kind(body: &S) -> Option<u64> {
    match body {
        S::UnsignedInteger(
            IntegerWidth::W8 | IntegerWidth::W16 | IntegerWidth::W32 | IntegerWidth::W64,
        )
        | S::Index => Some(0),
        S::SignedInteger(IntegerWidth::W64) => Some(1),
        S::FloatingPoint(FloatWidth::W64) => Some(2),
        _ => None,
    }
}

pub(super) fn is_word_matrix(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if dimensions.len() == 2 && is_matrix_word(element))
}

fn is_matrix_word(body: &S) -> bool {
    *body == S::Index || mech_engine::native_artifact::NativeScalarKind::from_schema_body(body).is_some()
}

fn matrix_element(body: &S) -> &S {
    match body {
        S::Matrix { element, .. } => element,
        scalar => scalar,
    }
}

pub(super) fn borrows_transposed_vector(source: &S, target: &S) -> bool {
    is_word_matrix(source) && super::words(source) && is_word_matrix(target) && super::words(target)
}

#[derive(Clone, Copy, Eq, PartialEq)]
#[repr(u64)]
pub(super) enum TextShape {
    Scalar,
    Row,
    Column,
}

pub(super) fn text_shape(body: &S) -> Option<TextShape> {
    match body {
        S::String => Some(TextShape::Scalar),
        S::Matrix { element, dimensions } if element.as_ref() == &S::String => {
            match dimensions.as_ref() {
                [D::Constant(1), _] => Some(TextShape::Row),
                [_, D::Constant(1)] => Some(TextShape::Column),
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn is_text_vector(body: &S) -> bool {
    matches!(text_shape(body), Some(TextShape::Row | TextShape::Column))
}

// A private product can keep sparse storage when every alias is private
// and its final read is a single argument to a solve. This also permits
// a solve to use both factors before either product has been allocated.
fn feeds_only_solve(facts: &super::NativeProgramFacts<'_>, mut value: Id) -> bool {
    let plan = facts.plan();
    for _ in 0..plan.blocks().len() {
        let Ok([Read::Action(consumer)]) = facts.read_roles(value) else {
            return false;
        };
        match plan.blocks()[*consumer as usize].action() {
            Action::Scalar(Scalar::Copy { source, output }) if *source == value => {
                value = *output;
            }
            Action::LibraryCall { template, operands, .. } => {
                return template.primitive() == P::MatrixSolve
                    && matches!(operands.as_ref(), [left, right]
                        if *left != *right && (*left == value || *right == value));
            }
            _ => return false,
        }
    }
    false
}

impl Flow<'_, '_, '_> {
    pub(super) fn text_operand(&mut self, value: Id) -> Vec<Value> {
        let mode = self.word_views.view(value).map_or(0, |view| view.separator + 1);
        let mut args = self.get(value);
        args.push(self.iconst(mode));
        args
    }

    pub(super) fn reserve_matrix_blocks(
        &mut self, index: usize, collection: &NativeProgramCollection,
    ) -> Result<()> {
        if collection.parent().is_some()
            || !matches!(collection.result(), NativeCollectionResult::Materialized)
            || !is_word_matrix(self.schema(collection.output()).body())
        {
            return Err(backend("thin matrix block builder requires a root word matrix"));
        }
        let zero = self.iconst(0);
        let handle = self.new_matrix_value("mech_thin_matrix_zeroed", &[zero, zero])?;
        self.buffers[collection.output().get() as usize] = Some(handle);
        self.matrix_blocks[index] = Some(self.body.b.declare_var(types::I64));
        Ok(())
    }

    pub(super) fn start_matrix_blocks(&mut self, index: u32, known: Variable) -> Result<()> {
        let collection = &self.plan.collections()[index as usize];
        let ComprehensionKind::MatrixHorizontalBlocks { rows } = collection.kind() else {
            return Err(backend("thin block geometry requires a matrix block builder"));
        };
        let rows = match rows {
            MatrixBlockRows::InferOrZero => None,
            MatrixBlockRows::Fixed(rows) => Some(self.iconst(rows)),
            MatrixBlockRows::InputMatrixElements { .. } => {
                let source = self.plan.block_row_source(index)
                    .ok_or_else(|| backend("thin block row input is absent"))?;
                Some(self.matrix_source_elements(source)?)
            }
        };
        let initialized = self.iconst(u64::from(rows.is_some()));
        self.body.b.def_var(known, initialized);
        let target = self.buffer(collection.output())?;
        let rows = rows.unwrap_or_else(|| self.iconst(0));
        let status = self.call("mech_thin_matrix_reset_blocks", &[target, rows])?;
        self.check_status(status);
        Ok(())
    }

    pub(super) fn matrix_source_elements(&mut self, source: Id) -> Result<Value> {
        if self.lengths[source.get() as usize] {
            return self.word(source);
        }
        if is_text_vector(self.schema(source).body()) {
            let mut operands = self.get(source);
            let mode = self.word_views.view(source).map_or(0, |view| view.separator + 1);
            operands.push(self.iconst(mode));
            let count = self.call("mech_thin_text_row_count", &operands)?;
            let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, count, -1);
            self.body.reject(invalid, self.body.failure);
            return Ok(count);
        }
        let handle = self.word(source)?;
        self.buffer_length(source, handle)
    }

    pub(super) fn append_matrix_block(
        &mut self, index: u32, known: Variable, source: Id,
    ) -> Result<()> {
        let output = self.plan.collections()[index as usize].output();
        let block = self.schema(source).body();
        if !is_word_matrix(block)
            || matrix_element(block) != matrix_element(self.schema(output).body())
        {
            return Err(backend("thin matrix block and builder must have the same word element kind"));
        }
        let target = self.buffer(output)?;
        let [source, rows, columns] = self.matrix_argument(source)?;
        let initialized = self.body.b.use_var(known);
        let status = self.call(
            "mech_thin_matrix_append_block", &[target, source, rows, columns, initialized],
        )?;
        self.check_status(status);
        let yes = self.iconst(1);
        self.body.b.def_var(known, yes);
        Ok(())
    }

    pub(super) fn finish_matrix_blocks(&mut self, index: u32) -> Result<()> {
        let output = self.plan.collections()[index as usize].output();
        let target = self.buffer(output)?;
        self.verify_matrix_axes(output, target)?;
        self.write(output, &[target])
    }

    pub(super) fn verify_matrix_axes(&mut self, output: Id, target: Value) -> Result<()> {
        let S::Matrix { dimensions, .. } = self.schema(output).body() else {
            return Err(backend("thin result has no matrix geometry"));
        };
        let [row_axis, column_axis] = dimensions.as_ref() else {
            return Err(backend("thin matrix result requires two axes"));
        };
        let fixed = |axis: &D| match axis {
            D::Constant(size) => Some(*size),
            _ => None,
        };
        let witnesses = [fixed(row_axis), fixed(column_axis)];
        if witnesses.iter().any(Option::is_some) {
            let geometry = self.call("mech_thin_matrix_geometry", &[target])?;
            let rows = self.body.b.ins().ushr_imm(geometry, 32);
            let columns = self.body.b.ins().band_imm(geometry, i64::from(u32::MAX));
            for (actual, expected) in [rows, columns].into_iter().zip(witnesses) {
                if let Some(expected) = expected {
                    let different = self.body.b.ins().icmp_imm(IntCC::NotEqual, actual, expected as i64);
                    self.body.reject(different, self.body.failure);
                }
            }
        }
        Ok(())
    }

    fn matrix_argument(&mut self, id: Id) -> Result<[Value; 3]> {
        let handle = self.word(id)?;
        if is_matrix_word(self.schema(id).body()) {
            return Ok([handle, self.iconst(u64::MAX), self.iconst(0)]);
        }
        let S::Matrix { dimensions, .. } = self.schema(id).body() else {
            return Err(backend("thin matrix operation requires a matrix"));
        };
        let [rows, columns] = dimensions.as_ref() else {
            return Err(backend("thin matrix operation requires two axes"));
        };
        Ok(match (rows, columns) {
            (D::Constant(rows), D::Constant(columns)) => {
                let (rows, columns) = (*rows, *columns);
                [handle, self.iconst(rows), self.iconst(columns)]
            }
            (D::Constant(1), _) => {
                let n = self.body.raw(Helper::Length, &[handle])?;
                [handle, self.iconst(1), n]
            }
            (_, D::Constant(1)) => {
                let n = self.body.raw(Helper::Length, &[handle])?;
                [handle, n, self.iconst(1)]
            }
            _ => {
                if !is_word_matrix(self.schema(id).body()) {
                    return Err(backend("thin matrix has no live shape witness"));
                }
                let geometry = self.call("mech_thin_matrix_geometry", &[handle])?;
                let failed = self.body.b.ins().icmp_imm(IntCC::Equal, geometry, -1);
                self.body.reject(failed, self.body.failure);
                let rows = self.body.b.ins().ushr_imm(geometry, 32);
                let columns = self.body.b.ins().band_imm(geometry, i64::from(u32::MAX));
                [handle, rows, columns]
            }
        })
    }

    pub(super) fn new_matrix_value(&mut self, helper: &str, args: &[Value]) -> Result<Value> {
        let handle = self.call(helper, args)?;
        let failed = self.body.b.ins().icmp_imm(IntCC::Equal, handle, 0);
        self.body.reject(failed, self.body.failure);
        self.body.value_slots += 1;
        Ok(handle)
    }

    pub(super) fn matrix_axis(&mut self, index: Id, extent: Value) -> Result<Value> {
        let kind = selector_kind(self.schema(index).body())
            .ok_or_else(|| backend("unsupported thin matrix selector kind"))?;
        // A bare literal may still be an f64. Normalize it once with the
        // same rules as dynamic selection, retaining the runtime extent check.
        if kind != 0
            && let Some(value) = self.constant(index)
            && let Ok(position) = mech_core::selector::signed_positional_ordinal(value)
        {
            let magnitude = self.iconst(position.unsigned_abs());
            let offset = self.unsigned_position(magnitude, extent);
            return Ok(if position < 0 {
                self.body.b.ins().isub(extent, magnitude)
            } else {
                offset
            });
        }
        let ordinal = self.word(index)?;
        if kind == 0 {
            return Ok(self.unsigned_position(ordinal, extent));
        }
        let args = [ordinal, self.iconst(kind), extent];
        let offset = self.call("mech_thin_matrix_axis_index", &args)?;
        let failed = self.body.b.ins().icmp_imm(IntCC::Equal, offset, -1);
        self.body.reject(failed, self.body.failure);
        Ok(offset)
    }

    pub(super) fn unsigned_position(&mut self, ordinal: Value, extent: Value) -> Value {
        let portable = mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX;
        let limit = match crate::native_artifact::program::codegen::cfg_cleanup::integer_literal(
            self.body.b.func, extent,
        ) {
            Some(n) => self.iconst(n.min(portable)),
            None => {
                let cap = self.iconst(portable);
                self.body.b.ins().umin(extent, cap)
            }
        };
        let b = &mut self.body.b;
        let position = b.ins().iadd_imm(ordinal, -1);
        let invalid = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, position, limit);
        self.body.reject(invalid, self.body.failure);
        position
    }

    pub(super) fn matrix_library(
        &mut self,
        op: P,
        operands: &[Id],
        output: Id,
        repeating: bool,
    ) -> Result<bool> {
        let f64_matrix = |id: Id| is_float_matrix(self.schema(id).body());
        let reject_repeating = || {
            if repeating {
                Err(backend(
                    "thin dense matrix operation requires an invariant storage scope",
                ))
            } else {
                Ok(())
            }
        };
        let (helper, operands) = match (op, operands) {
            (P::MatrixCoordinateIndices, &[base, pairs]) => {
                reject_repeating()?;
                let S::Matrix { element, .. } = self.schema(pairs).body() else {
                    unreachable!()
                };
                let S::Tuple(fields) = element.as_ref() else {
                    unreachable!()
                };
                let [row, column] = fields.as_ref() else {
                    unreachable!()
                };
                let (row, column) = selector_kind(row)
                    .zip(selector_kind(column))
                    .ok_or_else(|| backend("unsupported thin coordinate selector kind"))?;
                if !super::aggregate_buffer(self.schema(pairs).body()) {
                    return Err(backend(
                        "thin coordinate selectors require a row or column of pairs",
                    ));
                }
                let [_, rows, columns] = self.matrix_argument(base)?;
                (
                    "mech_thin_matrix_coordinate_indices",
                    vec![
                        rows,
                        columns,
                        self.word(pairs)?,
                        self.iconst(row),
                        self.iconst(column),
                    ],
                )
            }
            (P::MatrixTranspose, &[source]) if is_text_vector(self.schema(source).body()) => {
                let source = self.get(source);
                self.write(output, &source)?;
                return Ok(true);
            }
            (P::MatrixTranspose, &[source]) if is_word_matrix(self.schema(source).body()) => {
                if borrows_transposed_vector(
                    self.schema(source).body(), self.schema(output).body(),
                ) {
                    let handle = self.word(source)?;
                    self.write(output, &[handle])?;
                    return Ok(true);
                }
                reject_repeating()?;
                (
                    "mech_thin_matrix_transpose",
                    self.matrix_argument(source)?.to_vec(),
                )
            }
            (P::MatrixHorizontal(_) | P::MatrixVertical(_), blocks)
                if f64_matrix(output)
                    && !blocks.is_empty()
                    && blocks.iter().all(|&block| f64_matrix(block) || self.schema(block).body() == &F64) =>
            {
                reject_repeating()?;
                if let &[source] = blocks
                    && self.schema(source).body() == self.schema(output).body()
                {
                    let handle = self.word(source)?;
                    self.write(output, &[handle])?;
                    return Ok(true);
                }
                let mut shapes = Vec::new();
                for &block in blocks {
                    shapes.extend(self.matrix_argument(block)?);
                }
                let (shapes, _) = self.body.array(&shapes)?;
                let count = self.iconst(blocks.len() as u64);
                let vertical = self.iconst(u64::from(matches!(op, P::MatrixVertical(_))));
                ("mech_thin_matrix_concatenate", vec![shapes, count, vertical])
            }
            (
                P::MatrixAdd | P::MatrixSubtract | P::MatrixMultiply
                    | P::MatrixMatmul | P::MatrixSolve | P::MatrixDot,
                &[left, right],
            ) if f64_matrix(left) || f64_matrix(right) => {
                let mut args = self.matrix_argument(left)?.to_vec();
                args.extend(self.matrix_argument(right)?);
                if op == P::MatrixDot {
                    args.push(self.scratch);
                    let status = self.call("mech_thin_matrix_dot", &args)?;
                    self.check_status(status);
                    let value =
                        self.body
                            .b
                            .ins()
                            .load(types::I64, MemFlags::trusted(), self.scratch, 0);
                    self.write(output, &[value])?;
                    return Ok(true);
                }
                reject_repeating()?;
                let helper = match op {
                    P::MatrixAdd => "mech_thin_matrix_add",
                    P::MatrixSubtract => "mech_thin_matrix_subtract",
                    P::MatrixMultiply => "mech_thin_matrix_multiply_elements",
                    P::MatrixMatmul if feeds_only_solve(self.facts, output) => {
                        "mech_thin_matrix_multiply_for_solve"
                    }
                    P::MatrixMatmul => "mech_thin_matrix_multiply",
                    P::MatrixSolve => "mech_thin_matrix_solve",
                    _ => unreachable!(),
                };
                (helper, args)
            }
            (P::MatrixAdd | P::MatrixSubtract | P::MatrixMultiply, &[left, right])
                if matrix_element(self.schema(output).body()) == &U64 =>
            {
                reject_repeating()?;
                let mut args = self.matrix_argument(left)?.to_vec();
                args.extend(self.matrix_argument(right)?);
                let helper = match op {
                    P::MatrixAdd => "mech_thin_u64_matrix_add",
                    P::MatrixSubtract => "mech_thin_u64_matrix_subtract",
                    P::MatrixMultiply => "mech_thin_u64_matrix_multiply",
                    _ => unreachable!(),
                };
                (helper, args)
            }
            (P::MatrixEqual, &[left, right])
                if matrix_element(self.schema(left).body()) == &S::String =>
            {
                reject_repeating()?;
                let shape = |id| text_shape(self.schema(id).body())
                    .ok_or_else(|| backend("thin text equality requires scalar or vector operands"));
                let (left_shape, right_shape) = (shape(left)?, shape(right)?);
                let mut args = self.text_operand(left);
                args.extend(self.text_operand(right));
                args.extend([self.iconst(left_shape as u64), self.iconst(right_shape as u64)]);
                ("mech_thin_matrix_equal_text", args)
            }
            (P::MatrixEqual, &[left, right]) => {
                reject_repeating()?;
                let floating = matrix_element(self.schema(left).body()) == &F64;
                let mut args = self.matrix_argument(left)?.to_vec();
                args.extend(self.matrix_argument(right)?);
                args.push(self.iconst(u64::from(floating)));
                ("mech_thin_matrix_equal", args)
            }
            (P::MatrixConversion, &[source])
                if f64_matrix(output)
                    && matrix_element(self.schema(source).body()) == &S::Bool =>
            {
                reject_repeating()?;
                ("mech_thin_matrix_bool_to_f64", self.matrix_argument(source)?.to_vec())
            }
            (P::MatrixColumns, &[source, column]) if f64_matrix(source) => {
                reject_repeating()?;
                let (helper, kind) = match self.schema(column).body() {
                    kind @ S::Matrix { element, .. } if super::words(kind) => {
                        ("mech_thin_matrix_columns", selector_kind(element))
                    }
                    kind => ("mech_thin_matrix_column", selector_kind(kind)),
                };
                let kind = kind.ok_or_else(|| backend("unsupported thin matrix column selector"))?;
                let mut args = self.matrix_argument(source)?.to_vec();
                args.extend([self.word(column)?, self.iconst(kind)]);
                (helper, args)
            }
            (P::MatrixRangeAccess, &[source, indices]) if f64_matrix(source) => {
                reject_repeating()?;
                let S::Matrix { element, .. } = self.schema(indices).body() else {
                    return Err(backend("thin matrix range requires positional indices"));
                };
                let kind = selector_kind(element)
                    .ok_or_else(|| backend("unsupported thin matrix range selector"))?;
                (
                    "mech_thin_matrix_gather",
                    vec![self.word(source)?, self.word(indices)?, self.iconst(kind)],
                )
            }
            (P::MatrixCellAccess, &[source, row, column])
                if is_word_matrix(self.schema(source).body()) =>
            {
                let [handle, rows, columns] = self.matrix_argument(source)?;
                let row = self.matrix_axis(row, rows)?;
                let column = self.matrix_axis(column, columns)?;
                let column_start = self.body.b.ins().imul(column, rows);
                let address = self.body.b.ins().iadd(column_start, row);
                let word = self.checked_word_at(handle, address)?;
                self.write(output, &[word])?;
                return Ok(true);
            }
            // The flat-word reader can use the backing view proved for a
            // private or stable row, and knows the layout of byte projections.
            (P::MatrixScalarAccess, &[source, index])
                if super::wide::is_direct_word_vector(self.schema(source).body()) =>
            {
                let word = self.matrix_word(source, index, output)?;
                self.write(output, &[word])?;
                return Ok(true);
            }
            (P::MatrixScalarAccess, &[source, index])
                if is_word_matrix(self.schema(source).body()) =>
            {
                let handle = self.word(source)?;
                let length = self.body.raw(Helper::Length, &[handle])?;
                let index = self.matrix_axis(index, length)?;
                let word = self.checked_word_at(handle, index)?;
                self.write(output, &[word])?;
                return Ok(true);
            }
            (
                P::MatrixIndexedReplace | P::MatrixIndexedAdd | P::MatrixIndexedSubtract,
                &[base, replacement, selector],
            ) if f64_matrix(base) => {
                reject_repeating()?;
                let (kind, selector_vector) = match self.schema(selector).body() {
                    S::Matrix { element, .. } => (selector_kind(element), true),
                    body => (selector_kind(body), false),
                };
                let kind =
                    kind.ok_or_else(|| backend("unsupported thin matrix update selector"))?;
                // A closed dense matrix routes a compact RHS by occurrence,
                // even if it happens to have the same size as the base.
                let dense = self.schema(base).dimension_parameters().is_empty();
                let flags = u64::from(selector_vector) | (u64::from(dense) << 1);
                let mut args = self.matrix_argument(base)?.to_vec();
                args.extend(self.matrix_argument(replacement)?);
                args.extend([self.word(selector)?, self.iconst(kind), self.iconst(flags)]);
                let helper = match op {
                    P::MatrixIndexedReplace => "mech_thin_matrix_replace",
                    P::MatrixIndexedAdd => "mech_thin_matrix_add_at",
                    P::MatrixIndexedSubtract => "mech_thin_matrix_subtract_at",
                    _ => unreachable!(),
                };
                (helper, args)
            }
            (P::NumberFormat, &[number, precision])
                if self.schema(number).body() == &F64 && self.schema(precision).body() == &U64 =>
            {
                let args = [self.word(number)?, self.word(precision)?];
                self.transform_text("mech_thin_flow_format_decimal", &args, output)?;
                return Ok(true);
            }
            _ => return Ok(false),
        };
        let value = self.new_matrix_value(helper, &operands)?;
        if matches!(
            op,
            P::MatrixEqual | P::MatrixConversion | P::MatrixHorizontal(_) | P::MatrixVertical(_)
        ) {
            self.verify_matrix_axes(output, value)?;
        }
        self.write(output, &[value])?;
        Ok(true)
    }
}
