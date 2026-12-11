//! Preserve the term order of two independent F64 rows in SIMD lanes.
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    ConstantData, Endianness, Immediate, InstBuilder, MemFlags, Value, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::F64Add;

pub(in crate::native_artifact::program) struct OrderedRows([Immediate; 2]);

impl OrderedRows {
    pub(in crate::native_artifact::program) fn new(b: &mut FunctionBuilder<'_>) -> Self {
        Self([0, 8].map(|part| {
            let bytes: Vec<u8> = (part..part + 8).chain(part + 16..part + 24).collect();
            b.func.dfg.immediates.push(ConstantData::from(bytes))
        }))
    }

    /// Inputs are two consecutive products from each row, already rounded.
    /// Accumulate the first column in both lanes, then the second column.
    pub(in crate::native_artifact::program) fn add(
        &self,
        b: &mut FunctionBuilder<'_>,
        mut sum: Value,
        products: [Value; 2],
    ) -> Value {
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let [first, second] = products.map(|v| b.ins().bitcast(types::I8X16, flags, v));
        for mask in self.0 {
            let bytes = b.ins().shuffle(first, second, mask);
            let terms = b.ins().bitcast(types::F64X2, flags, bytes);
            sum = f64_arithmetic(b, F64Add, sum, terms);
        }
        sum
    }
}
