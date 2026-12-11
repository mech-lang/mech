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
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let [first, second] = contributions.map(|v| b.ins().bitcast(types::I8X16, flags, v));
        for mask in self.0 {
            let bytes = b.ins().shuffle(first, second, mask);
            let terms = b.ins().bitcast(types::F64X2, flags, bytes);
            sum = f64_arithmetic(b, op, sum, terms);
        }
        sum
    }
}
