from pathlib import Path
p=Path('four-complete-ranges-src.rs').read_text()
a=p.index('fn emit_complete_ranges<const LANES:')
b=p.index('// The outer edge discards',a)
s=p[a:b]
s=s.replace('''    let zero = b.ins().iconst(types::I64, 0);
    let cell_bytes = b.ins().iconst(types::I64, 8);
    b.func.preserve_value_placement(cell_bytes);
''','')
s=s.replace('''        let take_high = b.ins().icmp(comparison, right, left);
        let high_choice = b.ins().iconcat(right, cell_bytes);
        let low_choice = b.ins().iconcat(left, zero);''','''        // The right cell is readable even for the final choice. Prepare
        // its address independently of the loads. Select the next exclusive
        // high cursor under the very same comparison as the value, so the
        // next pair of loads need not wait for a subtraction after selection.
        let previous = b.ins().iadd_imm(high, -8);
        let take_high = b.ins().icmp(comparison, right, left);
        let high_choice = b.ins().iconcat(right, previous);
        let low_choice = b.ins().iconcat(left, high);''')
s=s.replace('let (selected, retreat) =','let (selected, next_high) =').replace('b.ins().isub(high, retreat)','next_high')
assert 'cell_bytes' not in s and s.count('next_high')==2
Path('ready-high-cursors-src.rs').write_text(p[:a]+s+p[b:])
