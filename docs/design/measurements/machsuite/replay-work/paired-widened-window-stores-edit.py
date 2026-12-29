"""Reuse each output address and emit the paired stores for widened window results."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
data = path.read_text()
before = """    fn store(&self, b: &mut FunctionBuilder<'_>, at: Value, value: Value) {
        let lo = b.ins().swiden_low(value);
        let hi = b.ins().swiden_high(value);
        let destination = address(b, self.output, at);
        b.ins().store(MemFlags::new(), lo, destination, 0);
        b.ins().store(MemFlags::new(), hi, destination, 16);
    }"""
after = """    fn store(
        b: &mut FunctionBuilder<'_>,
        destination: Value,
        displacement: i32,
        value: Value,
    ) {
        let lo = b.ins().swiden_low(value);
        let hi = b.ins().swiden_high(value);
        let flags = MemFlags::new();
        if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            let bits = flags.with_endianness(cranelift_codegen::ir::Endianness::Little);
            let lo = b.ins().bitcast(types::F64X2, bits, lo);
            let hi = b.ins().bitcast(types::F64X2, bits, hi);
            b.ins().store_f64x2_pair(flags, lo, hi, destination, displacement);
        } else {
            b.ins().store(flags, lo, destination, displacement);
            b.ins().store(flags, hi, destination, displacement + 16);
        }
    }"""
assert data.count(before) == 1
data = data.replace(before, after)
before = """            for (i, value) in next[self.expression.result].into_iter().enumerate() {
                let cursor = if i == 0 {
                    row_at
                } else {
                    b.ins().iadd_imm(row_at, 4 * i as i64)
                };
                self.store(b, cursor, value);
            }"""
after = """            let destination = address(b, self.output, row_at);
            for (pack, value) in next[self.expression.result].into_iter().enumerate() {
                Self::store(b, destination, (pack * 32) as i32, value);
            }"""
assert data.count(before) == 1
path.write_text(data.replace(before, after))
