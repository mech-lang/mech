from pathlib import Path
from subprocess import run
s=Path('consecutive-origins-memo.rs').read_text()
i=s.index('            // The count predicts')
j=s.index('            b.switch_to_block(two);',i)
s=s[:i]+'''            // Clamp the last origin to both the active run and all physical
            // stream bounds. With three origins, [a,b] and [b,c] overlap.
            // The repeated lane uses the same immutable reads and seeds.
            // No fourth read, arithmetic on padding or fourth memo hit.
            let available = b.ins().isub(cache.bound, origin);
            let available = b.ins().umin(available, remaining);
            let fits = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, available, 2);
            let wide = b.create_block();
            let two = b.create_block();
            b.ins().brif(fits, wide, &[], two, &[]);
            b.switch_to_block(wide);
            b.seal_block(wide);
            let limit = b.ins().iconst(types::I64, 3);
            let distance = b.ins().umin(available, limit);
            let last = b.ins().iadd(origin, distance);
            self.group(b, fold, pair, origin, records, seeds, pointers, Some(last), finish);
'''+s[j:]
s=s.replace('records, seeds, pointers, 1, finish','records, seeds, pointers, None, finish')
s=s.replace('        pairs: usize,','        last: Option<Value>,')
s=s.replace('''        let mut stable = Vec::with_capacity(pairs * fold.reads.len());
        for p in 0..pairs {''','''        let pairs = 1 + usize::from(last.is_some());
        let mut stable = Vec::with_capacity(pairs * fold.reads.len());
        let second = last.map(|end| b.ins().iadd_imm(end, -1));
        for start in std::iter::once(origin).chain(second) {''')
s=s.replace('pointers[&read.source.get()], origin);','pointers[&read.source.get()], start);')
s=s.replace('ptr, (16 * p) as i32)','ptr, 0)')
s=s.replace('.remember(b, origin, seeds, &sums)','.remember(b, origin, last, seeds, &sums)')
s=s.replace('''        origin: Value,
        seeds: &[Value],''','''        origin: Value,
        last: Option<Value>,
        seeds: &[Value],''')
s=s.replace('debug_assert_eq!(seeds.len(), self.accumulators);','debug_assert_eq!(seeds.len(), self.accumulators);\n        debug_assert_eq!(last.is_some(), pairs == 2);')
s=s.replace('''                let third = b.ins().extractlane(other, 0);
                let fourth = b.ins().extractlane(other, 1);''','''                // Slots count back from the last actual origin. In an
                // overlapping group the second pair contains all pending
                // results. The duplicate in slot two is never addressed.
                let penultimate = b.ins().extractlane(other, 0);
                let final_lane = b.ins().extractlane(other, 1);''')
s=s.replace('stack_store(fourth,','stack_store(final_lane,').replace('                    third,','                    penultimate,')
s=s.replace('let last = b.ins().iadd_imm(origin, (2 * pairs - 1) as i64);','let last = last.unwrap_or_else(|| b.ins().iadd_imm(origin, 1));')
s=s.replace('for (wide, pairs) in [(false, 1), (true, 1), (true, 2)] {','for (wide, width) in [(false, 2usize), (true, 2), (true, 3), (true, 4)] {\n        let pairs = width.div_ceil(2);')
s=s.replace('let mut result = memo.remember(&mut b, origin, &seeds, &sums);','let last = (pairs == 2).then(|| b.ins().iadd_imm(origin, width as i64 - 1));\n        let mut result = memo.remember(&mut b, origin, last, &seeds, &sums);')
s=s.replace('for i in 0..pairs * 2 {','for i in 0..width {').replace('if i + 1 == pairs * 2','if i + 1 == width').replace('output[8 * pairs..]','output[4 * width..]')
s=s.replace('let input = [','let mut input = [').replace('        let mut output = [u64::MAX; 16];','''        if width == 3 {
            for j in 0..3 {
                input[6 + 2*j] = input[2*j + 1];
            }
        }
        let mut output = [u64::MAX; 16];''')
s=s.replace('assert_eq!(output[4 * i + j], input[6 * (i / 2) + j * 2 + i % 2]);','''let offset = if i < 2 { i } else { 6 + i - (width - 2) };
                assert_eq!(output[4 * i + j], input[offset + 2 * j]);''')
p=Path('overlapping-origins-memo.rs')
p.write_text(s)
run(['rustfmt','--edition','2024',p],check=True)
