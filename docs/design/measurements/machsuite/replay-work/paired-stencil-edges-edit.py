from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()
before = """    fn edge(&self, b: &mut FunctionBuilder<'_>, start: Value, count: u64) {
        let tail = chunks(b, start, count, 2, |b, at| {
"""
after = """    fn edge(&self, b: &mut FunctionBuilder<'_>, start: Value, count: u64) {
        // A shifted edge copy reads a contiguous run of the immutable
        // wide input. Two vector pairs amortize address and loop control.
        let (start, count) = if cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && let Cell::Load(input, index @ Index::Offset(_)) = self.edge
            && count >= 8
        {
            let bulk = count / 8 * 8;
            let tail = chunks(b, start, bulk, 8, |b, at| {
                let (source, bytes) = self.load(b, input.get(), index, at);
                let source = if bytes == 0 {
                    source
                } else {
                    b.ins().iadd_imm(source, bytes)
                };
                let destination = address(b, self.output, at);
                let flags = MemFlags::new().with_readonly();
                for displacement in [0, 32] {
                    let (lo, hi) =
                        b.ins()
                            .load_f64x2_pair(types::F64X2, flags, source, displacement);
                    b.ins()
                        .store_f64x2_pair(MemFlags::new(), lo, hi, destination, displacement);
                }
            });
            (tail, count - bulk)
        } else {
            (start, count)
        };
        let tail = chunks(b, start, count, 2, |b, at| {
"""
assert source.count(before) == 1
path.write_text(source.replace(before, after))
