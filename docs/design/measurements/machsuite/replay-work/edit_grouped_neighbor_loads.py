from pathlib import Path
p=Path('neighbor-guard-groups-src.rs').read_text()
p=p.replace('Address, Inputs, Kernel, Word,','Address, Inputs, Kernel, OrderedRows, Word,')
p=p.replace('        let mut cells = [Vec::new(), Vec::new()];','''        let rows = OrderedRows::new(b);
        let mut cells = [Vec::new(), Vec::new()];''')
a=p.index('                for (i, fields) in cells.iter_mut()')
b=p.index('            }\n        }\n        let [first',a)
p=p[:a]+'''                // Both origins read the same neighbor in each term.
                let [a, c] = rows.columns(b, [neighbors; 2]);
                cells[0].push(a);
                cells[1].push(c);
'''+p[b:]
a=p.index('        let admitted = both_members_update('); b=p.index('        b.switch_to_block(update);',a)
p=p[:a]+'''        branch_on_members(b, self.guard.take_if_true, [first, second], update, single, &resume);

'''+p[b:]
a=p.index('fn both_members_update('); b=p.index('#[cfg(all(test',a)
p=p[:a]+'''fn branch_on_members(
    b: &mut FunctionBuilder<'_>,
    take_if_true: bool,
    [first, second]: [Value; 2],
    update: Block,
    single: Block,
    resume: &[BlockArg],
) {
    if take_if_true {
        let both = b.ins().band(first, second);
        let all = b.ins().vall_true(both);
        b.ins().brif(all, update, &[], single, resume);
    } else {
        let either = b.ins().bor(first, second);
        let any = b.ins().vany_true(either);
        b.ins().brif(any, single, resume, update, &[]);
    }
}

'''+p[b:]
a=p.index('        let decide = both_members_update');b=p.index('        b.seal_all_blocks();',a)
p=p[:a]+'''        let update = b.create_block();
        let single = b.create_block();
        branch_on_members(&mut b, take_if_true, [first, second], update, single, &[]);
        for (block, result) in [(update, 1), (single, 0)] {
            b.switch_to_block(block);
            let value = b.ins().iconst(types::I64, result);
            b.ins().return_(&[value]);
        }
'''+p[b:]
assert p.count('OrderedRows')==2
Path('grouped-neighbor-loads-src.rs').write_text(p)
