from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
source = path.read_text()
begin = source.index("    fn adjacent(")
end = source.index("    fn ordered(", begin)
part = source[begin:end]
old = """        single: Block,
    ) -> [Value; 2] {"""
new = """        single: Block,
        weight_displacement: Value,
    ) -> [Value; 2] {"""
assert part.count(old) == 1
part = part.replace(old, new)
old = """        let keys = [first, middle].map(|start| {
            let ptr = address(b, self.keys, start);
            load_pair(b, ptr, 0)
        });
        // Both linear spans are already admitted. Transpose the weight
        // pairs before the key check so a gather can feed its product
        // and ordered addition without a shuffle between them.
        let weights = [first, middle].map(|start| {
            let ptr = address(b, self.weights, start);
            b.ins().load(types::F64X2, flags, ptr, 0)
        });"""
new = """        let bases = [first, middle].map(|start| address(b, self.keys, start));
        let keys = bases.map(|base| load_pair(b, base, 0));
        // The same checked indices address both immutable streams.
        // Keep the displacement between their bases outside the row loop.
        let weights = bases.map(|base| {
            let ptr = b.ins().iadd(base, weight_displacement);
            b.ins().load(types::F64X2, flags, ptr, 0)
        });
        // Transpose the weights before checking keys. The ordered
        // accumulators can then consume each product directly."""
assert part.count(old) == 1
part = part.replace(old,new)
source = source[:begin] + part + source[end:]
old = """            let row = b.create_block();
            let store = b.create_block();"""
new = """            let adjacent = offsets
                .filter(|_| {
                    cfg!(all(target_arch = "aarch64", target_endian = "little"))
                        && self.count >= 2
                        && self.terms >= 4
                })
                .map(|table| {
                    let displacement = b.ins().isub(streams.weights, streams.keys);
                    b.func.preserve_value_placement(displacement);
                    (table, displacement)
                });
            let row = b.create_block();
            let store = b.create_block();"""
assert source.count(old) == 1
source = source.replace(old,new)
old = """            if cfg!(all(target_arch = "aarch64", target_endian = "little"))
                && let Some(table) = offsets
                && self.count >= 2
                && self.terms >= 4
            {"""
new = """            if let Some((table, weight_displacement)) = adjacent {"""
assert source.count(old) == 1
source = source.replace(old,new)
old = """                let [a, c] = streams.adjacent(b, [first, middle, end], seed, self.terms, single);"""
new = """                let [a, c] = streams.adjacent(
                    b,
                    [first, middle, end],
                    seed,
                    self.terms,
                    single,
                    weight_displacement,
                );"""
assert source.count(old) == 1
path.write_text(source.replace(old,new))
