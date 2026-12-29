from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/codegen/numeric_map_dots/paired_terms.rs")
source = path.read_text()
begin = source.index("/// Each row belongs to one of two input matrices.")
end = source.index("/// Each bank and both reached endpoints", begin)
scope = source[begin:end]

def replace(before, after):
    global scope
    assert scope.count(before) == 1, before
    scope = scope.replace(before, after)

replace(
    """/// Each row belongs to one of two input matrices. Their common k offset is
/// carried once, and a single packed load supplies all four ordered sums.""",
    """/// All five streams cover the same checked contiguous prefix with a
/// representable byte length. One packed load supplies the four ordered sums.""",
)
replace(
    """    let address = |b: &mut FunctionBuilder<'_>, moving, row: usize| match &addresses {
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
    let rows = super::super::ordered_rows::OrderedRows::new(b);
    let pairs = b.ins().ushr_imm(count, 1);
    let odd = b.ins().band_imm(count, 1);""",
    """    let rows = super::super::ordered_rows::OrderedRows::new(b);
    let pairs = b.ins().ushr_imm(count, 1);
    let odd = b.ins().band_imm(count, 1);
    let end_relative = cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && matches!(addresses, RowAddresses::Independent(_));
    let (addresses, moving, shared) = match addresses {
        RowAddresses::Independent(bases) if end_relative => {
            // Bias each base to the end of the full pairs. The signed offset
            // starts at the negative byte length and reaches zero after the
            // last pair, so it is also the loop's termination condition.
            let bytes = b.ins().ishl_imm(pairs, 4);
            let start = b.ins().ineg(bytes);
            let ends = bases.map(|base| b.ins().iadd(base, bytes));
            (RowAddresses::Independent(ends), start, b.ins().iadd(shared, bytes))
        }
        _ => (addresses, moving, shared),
    };
    let address = |b: &mut FunctionBuilder<'_>, moving, row: usize| match &addresses {
        RowAddresses::Pitched(pitch) => (moving, row as i32 * pitch),
        RowAddresses::Independent(bases) => (b.ins().iadd(bases[row], moving), 0),
    };
    let shared_address = |b: &mut FunctionBuilder<'_>, moving, cursor| {
        if end_relative { b.ins().iadd(shared, moving) } else { cursor }
    };""",
)
replace(
    """    b.ins().brif(
        pairs, body, &[moving, shared, pairs, zero, zero].map(Into::into),""",
    """    let nonempty = if end_relative { moving } else { pairs };
    b.ins().brif(
        nonempty, body, &[moving, shared, pairs, zero, zero].map(Into::into),""",
)
replace(
    """    let shared = if indexed_shared { shared } else { b.ins().iadd_imm(shared, 16) };
    let remaining = b.ins().iadd_imm(remaining, -1);
    b.ins().brif(
        remaining,""",
    """    let (shared, remaining, more) = if end_relative {
        (shared, remaining, moving)
    } else {
        let shared = b.ins().iadd_imm(shared, 16);
        let remaining = b.ins().iadd_imm(remaining, -1);
        (shared, remaining, remaining)
    };
    b.ins().brif(
        more,""",
)
path.write_text(source[:begin] + scope + source[end:])
