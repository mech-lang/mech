//! Preserve the term order of two independent F64 rows in SIMD lanes.
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    ConstantData, Endianness, Immediate, InstBuilder, MemFlags, Value, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp as Op;

pub(in crate::native_artifact::program) struct OrderedRows([Immediate; 2]);

impl OrderedRows {
    pub(in crate::native_artifact::program) fn new(b: &mut FunctionBuilder<'_>) -> Self {
        Self([0, 8].map(|part| {
            let bytes: Vec<u8> = (part..part + 8).chain(part + 16..part + 24).collect();
            b.func.dfg.immediates.push(ConstantData::from(bytes))
        }))
    }

    /// Inputs are two consecutive terms from each row, already rounded.
    /// Accumulate the first column in both lanes, then the second column.
    pub(in crate::native_artifact::program) fn apply(
        &self,
        b: &mut FunctionBuilder<'_>,
        op: Op,
        mut sum: Value,
        contributions: [Value; 2],
    ) -> Value {
        debug_assert!(matches!(op, Op::F64Add | Op::F64Sub));
        let rows = Self::row_bytes(b, contributions);
        for mask in self.0 {
            let terms = Self::term(b, rows, mask);
            sum = f64_arithmetic(b, op, sum, terms);
        }
        sum
    }

    /// Read the two terms at a given position in independent row lanes.
    pub(in crate::native_artifact::program) fn columns(
        &self,
        b: &mut FunctionBuilder<'_>,
        rows: [Value; 2],
    ) -> [Value; 2] {
        let rows = Self::row_bytes(b, rows);
        self.0.map(|mask| Self::term(b, rows, mask))
    }

    /// Multiply two rows by the same ordered pair of right operands.
    /// The row shuffle depends only on the left loads. AArch64 can use
    /// a lane of the shared register without a separate broadcast.
    pub(in crate::native_artifact::program) fn add_shared_right(
        &self,
        b: &mut FunctionBuilder<'_>,
        mut sum: Value,
        inputs: [Value; 2],
        right: Value,
    ) -> Value {
        let rows = Self::row_bytes(b, inputs);
        for (lane, mask) in self.0.into_iter().enumerate() {
            let left = Self::term(b, rows, mask);
            let coefficient = b.ins().extractlane(right, lane as u8);
            let right = b.ins().splat(types::F64X2, coefficient);
            let product = f64_arithmetic(b, Op::F64Mul, left, right);
            sum = f64_arithmetic(b, Op::F64Add, sum, product);
        }
        sum
    }

    fn row_bytes(b: &mut FunctionBuilder<'_>, rows: [Value; 2]) -> [Value; 2] {
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        rows.map(|value| b.ins().bitcast(types::I8X16, flags, value))
    }

    fn term(b: &mut FunctionBuilder<'_>, [first, second]: [Value; 2], mask: Immediate) -> Value {
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let bytes = b.ins().shuffle(first, second, mask);
        b.ins().bitcast(types::F64X2, flags, bytes)
    }
}
