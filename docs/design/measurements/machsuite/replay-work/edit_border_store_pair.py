from pathlib import Path
import subprocess
src=Path("one-border-weights-kernel.rs").read_text()
dst=Path("border-store-pair-kernel.rs")
line='''    fn store_pair(&self, b: &mut FunctionBuilder<'_>, destination: Value, values: [Value; 2]) {
        let flags = MemFlags::new();'''
assert src.count(line)==1
src=src.replace(line,'''    fn store_pair(&self, b: &mut FunctionBuilder<'_>, destination: Value, values: [Value; 2]) {
        self.store_ending(b, destination, values, None);
    }

    fn store_ending(&self, b: &mut FunctionBuilder<'_>, destination: Value,
        values: [Value; 2], border: Option<Value>) {
        let flags = MemFlags::new();
        debug_assert!(border.is_none() || !self.interleave_stores);''')
line='''            let hi = b.ins().swiden_high(value);
            let lo = b.ins().bitcast(types::F64X2, bits, lo);'''
assert src.count(line)==1
src=src.replace(line,'''            let hi = match (pack, border) {
                (1, Some(words)) => words,
                _ => b.ins().swiden_high(value),
            };
            let lo = b.ins().bitcast(types::F64X2, bits, lo);''')
line='''        two_columns: bool,
    ) {
        debug_assert!(!two_columns || self.lane == Lane::I32);'''
assert src.count(line)==1
src=src.replace(line,'''        two_columns: bool,
        border: Option<Value>,
    ) {
        debug_assert!(border.is_none() || N == 2);
        debug_assert!(!two_columns || self.lane == Lane::I32);''')
src=src.replace('self.store_pair(b, destination, [outputs[0], outputs[1]]);','self.store_ending(b, destination, [outputs[0], outputs[1]], border);')
for arg in ('batch, false','batch, true','None, false'):
 for n in (1,2):
  line=f'self.group::<{n}>(b, at, {arg})'
  src=src.replace(line,line[:-1]+', None)')
src=src.replace('self.group::<1>(b, tail, batch, true);','self.group::<1>(b, tail, batch, true, None);')
line='''        let tail = chunks(b, base, bulk * width, batch.rows * width, |b, row| {'''
assert src.count(line)==1
src=src.replace(line,'''        let count = columns.valid.end - columns.valid.start;
        // The final vector may extend past the interior only if the same
        // tap on the following valid row is inside the checked span. That
        // spare row also preserves the existing packed-output lifetime.
        let border = if let Cell::Literal(word) = self.edge
            && self.lane == Lane::I16
            && !self.interleave_stores
            && can_store_border_pair(columns, bulk, height)
        {
            let word = b.ins().iconst(types::I64, word);
            Some(b.ins().splat(types::I64X2, word))
        } else {
            None
        };
'''+line)
line='''                let after = b.ins().iadd_imm(at, columns.valid.end as i64);
                self.edge(b, after, width - columns.valid.end);
            }
            let inside = b.ins().iadd_imm(row, columns.valid.start as i64);
            self.interior(
                b,
                inside,
                columns.valid.end - columns.valid.start,
                Some(batch),
            );'''
assert src.count(line)==1
src=src.replace(line,'''                if border.is_none() {
                    let after = b.ins().iadd_imm(at, columns.valid.end as i64);
                    self.edge(b, after, width - columns.valid.end);
                }
            }
            let inside = b.ins().iadd_imm(row, columns.valid.start as i64);
            if let Some(border) = border {
                self.interior(b, inside, count / 8 * 8, Some(batch));
                let last = b.ins().iadd_imm(row, (width - 8) as i64);
                self.group::<2>(b, last, Some(batch), false, Some(border));
            } else {
                self.interior(b, inside, count, Some(batch));
            }''')
marker='fn row_inside('
assert src.count(marker)==1
src=src.replace(marker,'''// Replace the last widened pair with literal border words. The six
// earlier lanes must cover the entire remainder without a gap. At least
// one full group precedes it, so incidental overlap writes identical bits.
fn can_store_border_pair(columns: &Extent, bulk: u64, height: u64) -> bool {
    let count = columns.valid.end - columns.valid.start;
    bulk < height && columns.size - columns.valid.end == 2
        && count >= 8 && (1..=6).contains(&(count % 8))
}

'''+marker)
src+='''
#[test]
fn border_pair_leaves_the_next_checked_row_and_covers_every_column() {
    for left in 0..5 {
        for n in 1..=64 {
            for right in 0..=4 {
                let width=left+n+right;
                let cols=Extent{stride:1,size:width,valid:left..left+n};
                assert!(!can_store_border_pair(&cols,6,6));
                let eligible=can_store_border_pair(&cols,6,7);
                assert_eq!(eligible,right==2 && n>=8 && n%8!=0 && n%8<=6);
                if eligible {
                    let first=width-8;
                    let before=left+n/8*8;
                    assert!(first>=left && first<=before);
                    assert_eq!(first+6,cols.valid.end);
                    assert!(first+7 < width+left);
                    let actual=(left..before).chain(first..first+6).collect::<std::collections::BTreeSet<_>>();
                    assert_eq!(actual,cols.valid.clone().collect());
                }
            }
        }
    }
}
'''
dst.write_text(src)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',str(dst)],check=True)
