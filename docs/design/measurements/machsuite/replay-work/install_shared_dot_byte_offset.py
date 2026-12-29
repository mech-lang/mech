from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program/codegen")
path = root / "numeric_map_dots/paired_terms.rs"
source = path.read_text()
start = source.index("/// Four validated adjacent rows")
end = source.index("/// Each bank and both reached endpoints", start)
scope = source[start:end]

def replace(before, after):
    global scope
    assert scope.count(before) == 1, before
    scope = scope.replace(before, after)

replace(
    """    four_rows(b, moving, shared, count, shared_is_left, |_, moving, row| {
        (moving, row as i32 * pitch)
    })
""",
    """    four_rows(b, moving, shared, count, shared_is_left, RowAddresses::Pitched(pitch))
""",
)
replace(
    """    four_rows(b, zero, shared, count, false, |b, offset, row| {
        (b.ins().iadd(rows[row], offset), 0)
    })
}

fn four_rows(""",
    """    four_rows(b, zero, shared, count, false, RowAddresses::Independent(rows))
}

enum RowAddresses {
    Pitched(i32),
    Independent([Value; 4]),
}

fn four_rows(""",
)
replace(
    """    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> [Value; 4] {
    let rows = super::super::ordered_rows::OrderedRows::new(b);""",
    """    addresses: RowAddresses,
) -> [Value; 4] {
    let address = |b: &mut FunctionBuilder<'_>, moving, row: usize| match &addresses {
        RowAddresses::Pitched(pitch) => (moving, row as i32 * pitch),
        RowAddresses::Independent(bases) => (b.ins().iadd(bases[row], moving), 0),
    };
    let indexed_shared = cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && matches!(addresses, RowAddresses::Independent(_));
    // The independent streams all start at byte zero within their admitted
    // spans. The same offset locates the next cell in each stream.
    let shared_address = |b: &mut FunctionBuilder<'_>, moving, cursor| {
        if indexed_shared { b.ins().iadd(shared, moving) } else { cursor }
    };
    let rows = super::super::ordered_rows::OrderedRows::new(b);""",
)
replace(
    """    let common = load_pair(b, shared, Direction::Forward);""",
    """    let right = shared_address(b, moving, shared);
    let common = load_pair(b, right, Direction::Forward);""",
)
replace(
    """    let shared = b.ins().iadd_imm(shared, 16);""",
    """    let shared = if indexed_shared { shared } else { b.ins().iadd_imm(shared, 16) };""",
)
replace(
    """    let common = b.ins().load(types::F64, MemFlags::new(), shared, 0);""",
    """    let right = shared_address(b, moving, shared);
    let common = b.ins().load(types::F64, MemFlags::new(), right, 0);""",
)
path.write_text(source[:start] + scope + source[end:])

path = root / "numeric_product_rows.rs"
source = path.read_text()
old = """                        assert_eq!(
                            f.layout.block_insts(block)
                                .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Load)
                                .count(),
                            5,
                        );"""
new = """                        let loads = f.layout.block_insts(block)
                            .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Load)
                            .collect::<Vec<_>>();
                        assert_eq!(loads.len(), 5);
                        if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                            let offset = |load| {
                                let address = f.dfg.inst_args(load)[0];
                                let add = f.dfg.value_def(address).unwrap_inst();
                                assert_eq!(f.dfg.insts[add].opcode(), Opcode::Iadd);
                                f.dfg.inst_args(add)[1]
                            };
                            assert!(loads.iter().all(|&v| offset(v) == offset(load)));
                        }"""
assert source.count(old) == 1, "expected one four-row load census"
path.write_text(source.replace(old, new))
