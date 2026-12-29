"""Emit the existing four-row recurrence without repeated even-extent dispatch."""
from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program")

def edit(path, pairs):
    path = root / path
    source = path.read_text()
    for old, new in pairs:
        assert source.count(old) == 1, (path, old)
        source = source.replace(old, new)
    path.write_text(source)

edit("codegen/numeric_map_dots/paired_terms.rs", [
    ("four_rows(b, moving, shared, count, shared_is_left, |_, moving, row| {",
     "four_rows(b, moving, shared, count, shared_is_left, false, |_, moving, row| {"),
    ("let sums = emit_four_contiguous_packs(b, rows, shared, count);",
     "let sums = emit_four_contiguous_packs(b, rows, shared, count, false);"),
    ("""    rows: [Value; 4],
    shared: Value,
    count: Value,
) -> [Value; 2] {
    let zero = b.ins().iconst(types::I64, 0);
    four_rows(b, zero, shared, count, false, |b, offset, row| {""",
     """    rows: [Value; 4],
    shared: Value,
    count: Value,
    nonempty_even: bool,
) -> [Value; 2] {
    let zero = b.ins().iconst(types::I64, 0);
    four_rows(b, zero, shared, count, false, nonempty_even, |b, offset, row| {"""),
    ("""    shared_is_left: bool,
    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> [Value; 2]""",
     """    shared_is_left: bool,
    nonempty_even: bool,
    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> [Value; 2]"""),
    ("""    let rows = super::super::ordered_rows::OrderedRows::new(b);
    let pairs = b.ins().ushr_imm(count, 1);
    let odd = b.ins().band_imm(count, 1);
    let body = b.create_block();
    let tail = b.create_block();
    let scalar = b.create_block();
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(body, types::I64);
    }
    for _ in 0..2 {
        b.append_block_param(tail, types::I64);
    }
    for _ in 0..2 {
        b.append_block_param(body, types::F64X2);
        b.append_block_param(tail, types::F64X2);
        b.append_block_param(done, types::F64X2);
    }
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(types::F64X2, zero);
    b.ins().brif(
        pairs, body, &[moving, shared, pairs, zero, zero].map(Into::into),
        tail, &[moving, shared, zero, zero].map(Into::into),
    );""",
     """    let rows = super::super::ordered_rows::OrderedRows::new(b);
    let pairs = b.ins().ushr_imm(count, 1);
    let odd = (!nonempty_even).then(|| b.ins().band_imm(count, 1));
    let body = b.create_block();
    let remainder = odd.map(|odd| (b.create_block(), b.create_block(), odd));
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(body, types::I64);
    }
    if let Some((tail, _, _)) = remainder {
        for _ in 0..2 {
            b.append_block_param(tail, types::I64);
        }
    }
    for _ in 0..2 {
        b.append_block_param(body, types::F64X2);
        if let Some((tail, _, _)) = remainder {
            b.append_block_param(tail, types::F64X2);
        }
        b.append_block_param(done, types::F64X2);
    }
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(types::F64X2, zero);
    let start = [moving, shared, pairs, zero, zero].map(Into::into);
    if let Some((tail, _, _)) = remainder {
        b.ins().brif(pairs, body, &start, tail, &[moving, shared, zero, zero].map(Into::into));
    } else {
        b.ins().jump(body, &start);
    }"""),
    ("""    let remaining = b.ins().iadd_imm(remaining, -1);
    b.ins().brif(
        remaining,
        body,
        &[moving, shared, remaining, sum01, sum23].map(Into::into),
        tail,
        &[moving, shared, sum01, sum23].map(Into::into),
    );
    b.switch_to_block(tail);""",
     """    let remaining = b.ins().iadd_imm(remaining, -1);
    let next = [moving, shared, remaining, sum01, sum23].map(Into::into);
    let Some((tail, scalar, odd)) = remainder else {
        b.ins().brif(remaining, body, &next, done, &[sum01, sum23].map(Into::into));
        b.switch_to_block(done);
        return <[Value; 2]>::try_from(b.block_params(done)).unwrap();
    };
    b.ins().brif(remaining, body, &next, tail, &[moving, shared, sum01, sum23].map(Into::into));
    b.switch_to_block(tail);"""),
])

edit("codegen/numeric_product_rows.rs", [
    ("""    [rows, inner]: [Value; 2],
    done: Block,
) {
    let band = b.create_block();""",
     """    [rows, inner]: [Value; 2],
    nonempty_even: bool,
    done: Block,
) {
    let band = b.create_block();"""),
    ("""        b, [left, row1, row2, row3], right, inner,
    );""",
     """        b, [left, row1, row2, row3], right, inner, nonempty_even,
    );"""),
])

edit("compact/column_product.rs", [
    ("use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, types};",
     "use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, condcodes::IntCC, types};"),
    ("""    emit_complete_column_bands(&mut b, [left, right, output], [rows, inner], done);""",
     """    // One dispatch covers all bands. Both loops use the same ordered dot.
    let full_pairs = b.create_block();
    let remainder = b.create_block();
    let odd = b.ins().band_imm(inner, 1);
    let even = b.ins().icmp_imm(IntCC::Equal, odd, 0);
    let nonempty = b.ins().icmp_imm(IntCC::NotEqual, inner, 0);
    let admitted = b.ins().band(even, nonempty);
    b.ins().brif(admitted, full_pairs, &[], remainder, &[]);
    b.switch_to_block(full_pairs);
    emit_complete_column_bands(&mut b, [left, right, output], [rows, inner], true, done);
    b.switch_to_block(remainder);
    emit_complete_column_bands(&mut b, [left, right, output], [rows, inner], false, done);"""),
])
