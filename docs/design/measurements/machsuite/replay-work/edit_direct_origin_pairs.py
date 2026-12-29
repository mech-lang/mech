from pathlib import Path
from subprocess import run
s=Path('overlapping-origins-memo.rs').read_text()
i=s.index('pub(super) struct Memo')
s=s[:i]+'''#[derive(Clone, Copy)]
enum Group {
    Pair,
    DisjointPairs,
    EndingAt(Value),
}

'''+s[i:]
i=s.index('            // Clamp the last origin')
j=s.index('            let wide =',i)
s=s[:i]+'''            // A single trailing origin on a reused schedule can trigger
            // packing of the entire neighborhood. Only pay for a duplicate
            // lane to avoid that copy. On direct streams use disjoint
            // pairs, fixed load offsets and no duplicate arithmetic.
            let overlap = cache.packed.is_some();
            let available = b.ins().isub(cache.bound, origin);
            let available = b.ins().umin(available, remaining);
            let fits = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, available, if overlap { 2 } else { 3 });
'''+s[j:]
i=s.index('            let limit = b.ins().iconst(types::I64, 3);')
j=s.index('            self.group(',i)
s=s[:i]+'''            let group = if overlap {
                // Clamp the last origin to both the active run and every
                // stream bound. [a,b] and [b,c] use the same immutable
                // reads and seeds for b and never read a fourth origin.
                let limit = b.ins().iconst(types::I64, 3);
                let distance = b.ins().umin(available, limit);
                Group::EndingAt(b.ins().iadd(origin, distance))
            } else {
                Group::DisjointPairs
            };
'''+s[j:]
s=s.replace('                Some(last),','                group,').replace('pointers, None, finish,','pointers, Group::Pair, finish,')
s=s.replace('        last: Option<Value>,','        group: Group,')
s=s.replace('''        let pairs = 1 + usize::from(last.is_some());
        let mut stable = Vec::with_capacity(pairs * fold.reads.len());
        let second = last.map(|end| b.ins().iadd_imm(end, -1));
        for start in std::iter::once(origin).chain(second) {''','''        let second = match group {
            Group::Pair => None,
            Group::DisjointPairs => Some((origin, 16)),
            Group::EndingAt(end) => Some((b.ins().iadd_imm(end, -1), 0)),
        };
        let pairs = 1 + usize::from(second.is_some());
        let mut stable = Vec::with_capacity(pairs * fold.reads.len());
        for (start, offset) in std::iter::once((origin, 0)).chain(second) {''')
s=s.replace('flags, ptr, 0)','flags, ptr, offset)').replace('.remember(b, origin, last, seeds, &sums)','.remember(b, origin, group, seeds, &sums)')
s=s.replace('debug_assert_eq!(last.is_some(), pairs == 2);','debug_assert_eq!(matches!(group, Group::Pair), pairs == 1);')
s=s.replace('let last = last.unwrap_or_else(|| b.ins().iadd_imm(origin, 1));','''let last = match group {
                Group::Pair => b.ins().iadd_imm(origin, 1),
                Group::DisjointPairs => b.ins().iadd_imm(origin, 3),
                Group::EndingAt(end) => end,
            };''')
s=s.replace('for (wide, width) in [(false, 2usize), (true, 2), (true, 3), (true, 4)] {','for (wide, width, overlap) in [(false, 2usize, false), (true, 2, false), (true, 3, true), (true, 4, true), (true, 4, false)] {')
s=s.replace('''        let last = (pairs == 2).then(|| b.ins().iadd_imm(origin, width as i64 - 1));
        let mut result = memo.remember(&mut b, origin, last, &seeds, &sums);''','''        let group = if overlap {
            Group::EndingAt(b.ins().iadd_imm(origin, width as i64 - 1))
        } else if pairs == 2 {
            Group::DisjointPairs
        } else {
            Group::Pair
        };
        let mut result = memo.remember(&mut b, origin, group, &seeds, &sums);''')
p=Path('direct-origin-pairs-memo.rs')
p.write_text(s)
run(['rustfmt','--edition','2024',p],check=True)
