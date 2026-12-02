//! Dense F64 operations over the compact path's borrowed and private array views.
use super::{
    arrays::{self, Arrays},
    layout::Layout,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::common::ssa_words::Words,
    compact_runtime::INVALID,
    compiler::{backend, guard},
    program::codegen::{numeric_product, numeric_transpose},
};
use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC};
use cranelift_frontend::FunctionBuilder;
use mech_core::{DimensionExpr, SchemaBody};
use mech_engine::native_artifact::{NativeMatchValue as Source, NativeProgramLibraryTemplate};

#[derive(Clone, Copy, Debug)]
enum Kernel {
    Product,
    Transpose,
}

#[derive(Clone, Copy, Debug)]
enum Axis {
    Fixed(u64),
    Parameter {
        ordinal: u32,
        minimum: u64,
        maximum: Option<u64>,
    },
}

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact) struct Operation {
    kernel: Kernel,
    shape: [Axis; 2],
}

impl Operation {
    /// The exact selected factory determines both the numerical operation
    /// and its output schema. Compound dimensions keep their ordinary route.
    pub(super) fn derive(template: &NativeProgramLibraryTemplate) -> Option<Self> {
        let kernel = if template.f64_matrix_product() {
            Kernel::Product
        } else if template.f64_matrix_transpose() {
            Kernel::Transpose
        } else {
            return None;
        };
        let output = template.output();
        let SchemaBody::Matrix { dimensions, .. } = output.body() else {
            return None;
        };
        let [rows, columns] = dimensions.as_ref() else {
            return None;
        };
        let parameters = output.dimension_parameters();
        if parameters.iter().enumerate().any(|(i, _)| {
            ![rows, columns]
                .into_iter()
                .any(|axis| matches!(axis, DimensionExpr::Parameter(id) if id.get() as usize == i))
        }) {
            return None;
        }
        let axis = |dimension: &DimensionExpr| match dimension {
            DimensionExpr::Constant(value) => Some(Axis::Fixed(*value)),
            DimensionExpr::Parameter(id) => {
                let parameter = parameters.get(id.get() as usize)?;
                let DimensionExpr::Constant(minimum) = parameter.lower_bound() else {
                    return None;
                };
                let maximum = match parameter.upper_bound() {
                    Some(DimensionExpr::Constant(value)) => Some(*value),
                    Some(_) => return None,
                    None => None,
                };
                Some(Axis::Parameter {
                    ordinal: id.get(),
                    minimum: *minimum,
                    maximum,
                })
            }
            _ => None,
        };
        Some(Self {
            kernel,
            shape: [axis(rows)?, axis(columns)?],
        })
    }

    fn check_shape(&self, b: &mut FunctionBuilder<'_>, axes: [Value; 2], error: Block) {
        for (extent, axis) in axes.into_iter().zip(self.shape) {
            match axis {
                Axis::Fixed(fixed) => {
                    let valid = b.ins().icmp_imm(IntCC::Equal, extent, fixed as i64);
                    guard(b, valid, error, INVALID);
                }
                Axis::Parameter {
                    minimum, maximum, ..
                } => {
                    if minimum != 0 {
                        let valid = b.ins().icmp_imm(
                            IntCC::UnsignedGreaterThanOrEqual,
                            extent,
                            minimum as i64,
                        );
                        guard(b, valid, error, INVALID);
                    }
                    if let Some(maximum) = maximum {
                        let valid = b.ins().icmp_imm(
                            IntCC::UnsignedLessThanOrEqual,
                            extent,
                            maximum as i64,
                        );
                        guard(b, valid, error, INVALID);
                    }
                }
            }
        }
        if matches!(self.shape, [Axis::Parameter { ordinal: a, .. }, Axis::Parameter { ordinal: c, .. }] if a == c)
        {
            let valid = b.ins().icmp(IntCC::Equal, axes[0], axes[1]);
            guard(b, valid, error, INVALID);
        }
    }
}

fn cell_count(b: &mut FunctionBuilder<'_>, rows: Value, columns: Value, error: Block) -> Value {
    let (count, overflow) = b.ins().umul_overflow(rows, columns);
    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    guard(b, valid, error, INVALID);
    count
}

struct View {
    data: Value,
    rows: Value,
    columns: Value,
}
impl View {
    fn read(
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        source: Source,
        error: Block,
    ) -> Result<Self, NativeCompileError> {
        let [data, len, capacity, rows, columns, _owner] = arrays::read(words, b, layout, source)
            .try_into()
            .map_err(|_| backend("compact F64 operation requires a typed array view"))?;
        let count = cell_count(b, rows, columns, error);
        let size = b.ins().icmp(IntCC::Equal, count, len);
        let initialized = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, len, capacity);
        let representable =
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, len, (isize::MAX / 8) as i64);
        let size = b.ins().band(size, initialized);
        let size = b.ins().band(size, representable);
        guard(b, size, error, INVALID);

        // The compact ABI caller owns each complete input span for the
        // synchronous entry. Internal views have the same shape contract.
        let empty = b.ins().icmp_imm(IntCC::Equal, len, 0);
        let nonnull = b.ins().icmp_imm(IntCC::NotEqual, data, 0);
        let address = b.ins().bor(empty, nonnull);
        let low = b.ins().band_imm(data, 7);
        let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
        let address = b.ins().band(address, aligned);
        let bytes = b.ins().imul_imm(len, 8);
        let (_, overflow) = b.ins().uadd_overflow(data, bytes);
        let in_range = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        let address = b.ins().band(address, in_range);
        guard(b, address, error, INVALID);
        Ok(Self {
            data,
            rows,
            columns,
        })
    }
}

pub(super) fn emit(
    operation: &Operation,
    arrays: &Arrays,
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    layout: &Layout,
    operands: &[Source],
    output: Source,
    error: Block,
) -> Result<(), NativeCompileError> {
    let (left, right, rows, columns) = match (operation.kernel, operands) {
        (Kernel::Product, [lhs, rhs]) => {
            let left = View::read(b, words, layout, *lhs, error)?;
            let right = View::read(b, words, layout, *rhs, error)?;
            let aligned = b.ins().icmp(IntCC::Equal, left.columns, right.rows);
            guard(b, aligned, error, INVALID);
            let (rows, columns) = (left.rows, right.columns);
            (left, Some(right), rows, columns)
        }
        (Kernel::Transpose, [source]) => {
            let input = View::read(b, words, layout, *source, error)?;
            let (rows, columns) = (input.columns, input.rows);
            (input, None, rows, columns)
        }
        _ => return Err(backend("compact F64 operation source arity differs")),
    };
    operation.check_shape(b, [rows, columns], error);
    let count = cell_count(b, rows, columns, error);
    let element = layout.ty(output.get()).element()?;
    // Every cell is initialized by the shared kernel before any result word
    // is installed. The compact heap retains ownership on every error exit.
    let mut result = arrays.allocate(b, count, element, false, error)?;
    let done = b.create_block();
    if let Some(right) = right {
        numeric_product::emit(
            b,
            left.data,
            right.data,
            result[0],
            count,
            columns,
            left.columns,
            true,
            true,
            done,
        );
    } else {
        numeric_transpose::emit(b, left.data, result[0], count, columns, left.columns, done);
    }
    b.switch_to_block(done);
    result[1] = count;
    result[3] = rows;
    result[4] = columns;
    arrays::write(words, b, layout.slot(output.get()), &result);
    Ok(())
}
