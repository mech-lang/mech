from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()


def replace(before, after):
    global source
    assert source.count(before) == 1, before
    source = source.replace(before, after)


replace("""struct Bank<'a> {
    output: Value,
    lane: Lane,
""", """struct Bank<'a> {
    output: Value,
    lane: Lane,
    interleave_stores: bool,
""")
replace("""    fn group<const N: usize>(""", """    fn store_pair(
        &self,
        b: &mut FunctionBuilder<'_>,
        destination: Value,
        values: [Value; 2],
    ) {
        let flags = MemFlags::new();
        if self.interleave_stores {
            b.ins().store_widened_i32x4_pair(flags, values[0], values[1], destination, 0);
            return;
        }
        let bits = flags.with_endianness(cranelift_codegen::ir::Endianness::Little);
        for (pack, value) in values.into_iter().enumerate() {
            let lo = b.ins().swiden_low(value);
            let hi = b.ins().swiden_high(value);
            let lo = b.ins().bitcast(types::F64X2, bits, lo);
            let hi = b.ins().bitcast(types::F64X2, bits, hi);
            b.ins().store_f64x2_pair(flags, lo, hi, destination, (pack * 32) as i32);
        }
    }

    fn group<const N: usize>(""")
replace("""                b.ins().store_widened_i32x4_pair(
                    MemFlags::new(),
                    outputs[0],
                    outputs[1],
                    destination,
                    0,
                );""", """                self.store_pair(b, destination, [outputs[0], outputs[1]]);""")
replace("""pub(in crate::native_artifact::program::compact) fn define<M: Module>(""", """fn prefers_interleaved_stores(window: &Window) -> bool {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64", target_endian = "little"))
        || window.lane != Lane::I16
    {
        return false;
    }
    // This is a store scheduling choice. Count the admitted input and
    // output spans and any packed bank that uses separate storage.
    let scratch = match window.packing {
        Packing::None | Packing::Output { .. } => 0,
        Packing::Stack { bytes } => u64::from(bytes),
        Packing::Heap { bytes } => bytes,
    };
    let bytes = window.inputs.iter().fold(
        window.count.saturating_mul(8).saturating_add(scratch),
        |bytes, input| bytes.saturating_add(input.end.saturating_mul(8)),
    );
    bytes <= super::super::APPLE_L1_DATA_BYTES
}

pub(in crate::native_artifact::program::compact) fn define<M: Module>(""")
replace("""        lane: window.lane,
        pointers,""", """        lane: window.lane,
        interleave_stores: prefers_interleaved_stores(window),
        pointers,""")
replace("""        lane: Lane::I32,
        pointers: BTreeMap::new(),""", """        lane: Lane::I32,
        interleave_stores: false,
        pointers: BTreeMap::new(),""")
path.write_text(source)
