from pathlib import Path
import difflib

root=Path('./mech')
path='hosts/gpu/src/native_artifact/program/compact/scalar_division.rs'
before=(root/path).read_text()
after=before
edits=[
('''// in place. Two paired loads feed four independent SIMD divisions. Keep
// the divisor in a vector register across groups and leave incomplete
// groups to the usual flat loop. No reciprocal or reassociation is used.''',
'''// in place. Complete wide groups share address generation and a single
// backedge. Keep only four independent divisions live at a time, then
// consume narrower groups and the usual flat tail with the same divisor.'''),
('''    bits: Value,
    output: Value,
    count: Value,
) -> (Value, Value, Value) {''',
'''    divisor: Value,
    output: Value,
    count: Value,
    group_cells: i64,
) -> (Value, Value, Value) {'''),
('''    let cells = b.ins().band_imm(count, -8);''',
'''    let cells = b.ins().band_imm(count, -group_cells);'''),
('''    let scalar = b.ins().bitcast(types::F64, flags, bits);
    let divisor = b.ins().splat(types::F64X2, scalar);
    b.func.preserve_value_placement(divisor);
''',''),
('''    let groups = [0, 32].map(|offset| {
        let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, src, offset);
        let values = [a, c].map(|v| f64_arithmetic(b, NativeScalarOp::F64Div, v, divisor));
        (offset, values)
    });
    for (offset, [a, c]) in groups {
        b.ins().store_f64x2_pair(flags, a, c, dst, offset);
    }
    let next = b.ins().iadd_imm(at, 64);''',
'''    for tile in (0..group_cells * 8).step_by(64) {
        let groups = [tile as i32, tile as i32 + 32].map(|offset| {
            let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, src, offset);
            let values = [a, c].map(|v| f64_arithmetic(b, NativeScalarOp::F64Div, v, divisor));
            (offset, values)
        });
        for (offset, [a, c]) in groups {
            b.ins().store_f64x2_pair(flags, a, c, dst, offset);
        }
    }
    let next = b.ins().iadd_imm(at, group_cells * 8);'''),
('''    let remainder = b.ins().band_imm(count, 7);''',
'''    let remainder = b.ins().band_imm(count, group_cells - 1);'''),
('''        divide_prefix(&mut b, data, bits, output, count)''',
'''        let scalar = b.ins().bitcast(types::F64, MemFlags::new(), bits);
        let divisor = b.ins().splat(types::F64X2, scalar);
        b.func.preserve_value_placement(divisor);
        let (data, output, count) = divide_prefix(&mut b, data, divisor, output, count, 64);
        divide_prefix(&mut b, data, divisor, output, count, 8)'''),
('''    for count in 0..=35 {''','''    for count in 0..=143 {'''),
]
for a,b in edits:
    assert after.count(a)==1,a
    after=after.replace(a,b)
patch=difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),'a/'+path,'b/'+path)
Path('wide-scalar-division-unformatted.patch').write_text(''.join(patch))
