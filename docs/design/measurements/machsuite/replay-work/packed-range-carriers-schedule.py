from difflib import unified_diff
from pathlib import Path
import sys

source = Path(sys.argv[1])
old = source.read_text()
text = old
def replace(a,b):
    global text
    assert text.count(a)==1, a
    text=text.replace(a,b)

replace(
    "        let cells = cells_at(self, b, inputs, at, types::F64X2);",
    """        let bytes = b.ins().ishl_imm(at, 3);
        let cells = cells_at(self, b, inputs, &inputs.stable, bytes, types::F64X2);""",
)
replace(
    """    inputs: &Inputs,
    at: Value,
    ty: cranelift_codegen::ir::Type,
) -> Vec<Value> {
    let offset = b.ins().ishl_imm(at, 3);
    fold.reads
        .iter()
        .zip(&inputs.stable)""",
    """    inputs: &Inputs,
    fixed: &[Option<Value>],
    offset: Value,
    ty: cranelift_codegen::ir::Type,
) -> Vec<Value> {
    fold.reads
        .iter()
        .zip(fixed)""",
)
replace(
    """                let bits = fixed.expect("validated invariant");
                if ty == types::F64 {
                    b.ins().bitcast(ty, MemFlags::new(), bits)
                } else {
                    splat(b, bits)
                }""",
    """                let value = fixed.expect("validated invariant");
                if b.func.dfg.value_type(value) == ty {
                    value
                } else if ty == types::F64 {
                    b.ins().bitcast(ty, MemFlags::new(), value)
                } else {
                    splat(b, value)
                }""",
)
replace(
    """        // The caller proved that the nonempty range is initialized. Keep
        // a zero-based ordinal for either a pair or its first member alone.
        let start = b.ins().iadd_imm(span.start, -1);
        let stop = b.ins().iadd_imm(span.end, -1);
        let last = b.ins().iadd_imm(stop, -1);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, start, last);
        let initial = args(start, seeds);
        b.ins().brif(two, pair, &initial, single, &initial);""",
    """        // The span proof bounds initialized storage in bytes. Use the
        // same byte cursor for packed pairs and single members.
        let start = b.ins().iadd_imm(span.start, -1);
        let stop = b.ins().iadd_imm(span.end, -1);
        let start = b.ins().ishl_imm(start, 3);
        let stop = b.ins().ishl_imm(stop, 3);
        let last = b.ins().iadd_imm(stop, -8);
        let fixed = inputs
            .stable
            .iter()
            .map(|&value| value.map(|bits| splat(b, bits)))
            .collect::<Vec<_>>();
        let two = b.ins().icmp(IntCC::UnsignedLessThan, start, last);
        let initial = args(start, seeds);
        b.ins().brif(two, pair, &initial, single, &initial);""",
)
replace(
    "        let cells = cells_at(fold, b, inputs, pair_at, types::F64X2);",
    "        let cells = cells_at(fold, b, inputs, &fixed, pair_at, types::F64X2);",
)
replace(
    """        let after = b.ins().iadd_imm(pair_at, 2);
        b.ins().jump(advance, &args(after, &sums));

        b.switch_to_block(single);""",
    """        let after = b.ins().iadd_imm(pair_at, 16);
        b.ins().jump(advance, &args(after, &sums));

        // Place the continuing pair path directly before its backedge.
        b.switch_to_block(advance);
        let carried = b.block_params(advance)[1..].to_vec();
        let resume = args(next, &carried);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, next, last);
        b.ins().brif(two, pair, &resume, finish, &[]);
        b.seal_block(pair);
        b.switch_to_block(finish);
        b.seal_block(finish);
        let odd = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
        b.ins().brif(odd, single, &resume, done, &resume[1..]);
        b.seal_block(single);

        b.switch_to_block(single);""",
)
replace(
    "        let cells = cells_at(fold, b, inputs, single_at, types::F64);",
    "        let cells = cells_at(fold, b, inputs, &inputs.stable, single_at, types::F64);",
)
replace(
    "        let after = b.ins().iadd_imm(single_at, 1);",
    "        let after = b.ins().iadd_imm(single_at, 8);",
)
replace(
    """        b.switch_to_block(advance);
        b.seal_block(advance);
        let carried = b.block_params(advance)[1..].to_vec();
        let resume = args(next, &carried);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, next, last);
        b.ins().brif(two, pair, &resume, finish, &[]);
        b.seal_block(pair);
        b.switch_to_block(finish);
        b.seal_block(finish);
        let odd = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
        b.ins().brif(odd, single, &resume, done, &resume[1..]);
        b.seal_block(single);""",
    "        b.seal_block(advance);",
)

sys.stdout.writelines(unified_diff(old.splitlines(True), text.splitlines(True),
                                  "a/" + sys.argv[2], "b/" + sys.argv[2]))
