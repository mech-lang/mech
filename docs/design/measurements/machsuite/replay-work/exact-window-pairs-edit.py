"""Use a partial packed group for a two-column I32 window remainder."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()
mutations = [
    ("""        at: Value,
        origins: &mut BTreeMap<u32, (Value, i64)>,
""", """        at: Value,
        two_columns: bool,
        origins: &mut BTreeMap<u32, (Value, i64)>,
"""),
    ("""            // The preceding scan initialized this private bank.
            return b
                .ins()
                .load(self.lane.vector(), MemFlags::new(), pointer, displacement);
""", """            // The preceding scan initialized this private bank. A
            // two-column group only reads its two initialized lanes.
            let flags = MemFlags::new();
            if two_columns {
                let bits = b.ins().load(types::F64, flags, pointer, displacement);
                let vector = b.ins().scalar_to_vector(types::F64X2, bits);
                let lanes = flags.with_endianness(cranelift_codegen::ir::Endianness::Little);
                return b.ins().bitcast(types::I32X4, lanes, vector);
            }
            return b.ins().load(self.lane.vector(), flags, pointer, displacement);
"""),
    ("""        let (pointer, displacement) = offset(b, base, bytes + 16);
        let hi = b.ins().load(types::I64X2, flags, pointer, displacement);
        b.ins().snarrow(lo, hi)
""", """        let hi = if two_columns {
            lo
        } else {
            let (pointer, displacement) = offset(b, base, bytes + 16);
            b.ins().load(types::I64X2, flags, pointer, displacement)
        };
        b.ins().snarrow(lo, hi)
"""),
    ("""        at: Value,
        previous: Option<(&RowBatch, &[[Value; N]])>,
""", """        at: Value,
        two_columns: bool,
        previous: Option<(&RowBatch, &[[Value; N]])>,
"""),
    ("""                    Some(self.narrow(b, input.get(), index, at, &mut origins))
""", """                    Some(self.narrow(b, input.get(), index, at, two_columns, &mut origins))
"""),
    ("""    fn store(&self, b: &mut FunctionBuilder<'_>, at: Value, value: Value) {
        let lo = b.ins().swiden_low(value);
        let hi = b.ins().swiden_high(value);
        let destination = address(b, self.output, at);
        b.ins().store(MemFlags::new(), lo, destination, 0);
        b.ins().store(MemFlags::new(), hi, destination, 16);
    }
""", """    fn store(&self, b: &mut FunctionBuilder<'_>, at: Value, value: Value, two_columns: bool) {
        let lo = b.ins().swiden_low(value);
        let hi = (!two_columns).then(|| b.ins().swiden_high(value));
        let destination = address(b, self.output, at);
        b.ins().store(MemFlags::new(), lo, destination, 0);
        if let Some(hi) = hi {
            b.ins().store(MemFlags::new(), hi, destination, 16);
        }
    }
"""),
    ("""        at: Value,
        batch: Option<&RowBatch>,
    ) {
        let mut values: Option<Vec<[Value; N]>> = None;
""", """        at: Value,
        batch: Option<&RowBatch>,
        two_columns: bool,
    ) {
        debug_assert!(!two_columns || self.lane == Lane::I32);
        let mut values: Option<Vec<[Value; N]>> = None;
"""),
    ("""            let next = self.evaluate::<N>(b, row_at, batch.zip(values.as_deref()));
""", """            let next = self.evaluate::<N>(b, row_at, two_columns, batch.zip(values.as_deref()));
"""),
    ("""                    self.store(b, cursor, value);
""", """                    self.store(b, cursor, value, two_columns);
"""),
    ("""            Lane::I16 => self.group::<2>(b, at, batch),
            Lane::I32 => self.group::<1>(b, at, batch),
        };
        debug_assert!(count >= lanes);
        chunks(b, start, count, lanes, group);
        if count % lanes != 0 {
""", """            Lane::I16 => self.group::<2>(b, at, batch, false),
            Lane::I32 => self.group::<1>(b, at, batch, false),
        };
        debug_assert!(count >= lanes);
        let tail = chunks(b, start, count, lanes, group);
        if count % lanes == 2
            && self.lane == Lane::I32
            && cfg!(all(target_arch = "aarch64", target_endian = "little"))
        {
            self.group::<1>(b, tail, batch, true);
        } else if count % lanes != 0 {
"""),
]
for before, after in mutations:
    assert source.count(before) == 1, before
    source = source.replace(before, after)
path.write_text(source)
