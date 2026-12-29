from difflib import unified_diff
from pathlib import Path
import sys

before = (Path(sys.argv[1]) / sys.argv[2]).read_text()
after = before

def replace(a, b):
    global after
    assert after.count(a) == 1, a
    after = after.replace(a, b)

replace(
    """        let next = b.append_block_param(advance, types::I64);
        for &seed in seeds {
            let ty = b.func.dfg.value_type(seed);
            for block in [pair, single, advance, done] {""",
    """        let next = b.append_block_param(advance, types::I64);
        let tail = b.append_block_param(finish, types::I64);
        for &seed in seeds {
            let ty = b.func.dfg.value_type(seed);
            for block in [pair, single, advance, finish, done] {""",
)
replace(
    """            .map(|&value| value.map(|bits| splat(b, bits)))""",
    """            .map(|&value| {
                value.map(|bits| {
                    let broadcast = splat(b, bits);
                    b.func.preserve_value_placement(broadcast);
                    broadcast
                })
            })""",
)
start = after.index("        let after = b.ins().iadd_imm(pair_at, 16);")
last = after.index("        b.switch_to_block(single);", start)
after = after[:start] + """        // The pair path has its own backedge, with no branch to a
        // shared latch on a continuing iteration.
        let after = b.ins().iadd_imm(pair_at, 16);
        let resume = args(after, &sums);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, after, last);
        b.ins().brif(two, pair, &resume, finish, &resume);

        b.switch_to_block(finish);
        let rest = b.block_params(finish)[1..].to_vec();
        let resume = args(tail, &rest);
        let odd = b.ins().icmp(IntCC::UnsignedLessThan, tail, stop);
        b.ins().brif(odd, single, &resume, done, &resume[1..]);
        b.seal_block(single);

""" + after[last:]
replace(
    """        b.seal_block(advance);
        b.switch_to_block(done);""",
    """        b.switch_to_block(advance);
        b.seal_block(advance);
        let carried = b.block_params(advance)[1..].to_vec();
        let resume = args(next, &carried);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, next, last);
        b.ins().brif(two, pair, &resume, finish, &resume);
        b.seal_block(pair);
        b.seal_block(finish);
        b.switch_to_block(done);""",
)
sys.stdout.writelines(unified_diff(before.splitlines(True), after.splitlines(True),
                                  "a/" + sys.argv[2], "b/" + sys.argv[2]))
