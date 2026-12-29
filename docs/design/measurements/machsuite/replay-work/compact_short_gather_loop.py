"""Make the accepted inputs stay in a compact row loop and move NaN replay out."""
from pathlib import Path

parent = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds")
kernel = parent / "kernel.rs"
text = kernel.read_text()
old = "        let last = b.ins().iadd_imm(output, ((count - 1) * 8) as i64);\n"
new = '''        let shorten = short_rows::eligible(width, count, prefetch);
        let end_row = if shorten { count } else { count - 1 };
        let last = b.ins().iadd_imm(output, (end_row * 8) as i64);
'''
assert text.count(old) == 1
text = text.replace(old, new)
old = '''        let sum = if let Some(term) = zero_product
            && short_rows::eligible(width, count, prefetch)
        {
'''
assert text.count(old) == 1
text = text.replace(old, "        let sum = if let Some(term) = zero_product && shorten {\n")
old = "        let more = b.ins().icmp(IntCC::NotEqual, out, last);\n"
assert text.count(old) == 1
text = text.replace(old, '''        // The shortened path tests the updated cursor. Its previous
        // address can die at the store instead of crossing the backedge.
        let cursor = if shorten { next } else { out };
        let more = b.ins().icmp(IntCC::NotEqual, cursor, last);
''')
kernel.write_text(text)

short = parent / "kernel/short_rows.rs"
text = short.read_text()
old = "use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::FloatCC, types};"
assert text.count(old) == 1
text = text.replace(old, old.replace("InstBuilder", "Block, InstBuilder"))
old = '''        b.switch_to_block(replay);
        let sum = self.fixed_row(b, [weights, keys], seed, width, rows, bound, Some(term));
        b.ins().jump(finish, &[sum.into()]);
'''
new = '''        b.switch_to_block(replay);
        let first_replay_block = b.func.dfg.num_blocks();
        let sum = self.fixed_row(b, [weights, keys], seed, width, rows, bound, Some(term));
        for index in first_replay_block..b.func.dfg.num_blocks() {
            b.set_cold_block(Block::from_u32(index as u32));
        }
        b.ins().jump(finish, &[sum.into()]);
'''
assert text.count(old) == 1
short.write_text(text.replace(old, new))
