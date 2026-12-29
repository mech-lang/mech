from pathlib import Path
import subprocess
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel/reuse.rs')
s=p.read_text()
q=Path('paired-window-rows-reuse.rs')
assert s==Path('carried-window-rows-reuse.rs').read_text()
i=s.index('        vectors.extend(strip.read_row')
j=s.index('        let more = b.ins()',i)
one=s[i:j].split('        let next = b.ins().iadd_imm(at, width);')[0].replace('b, at, 1','b, row, 1').replace('iadd_imm(at, first','iadd_imm(row, first')
s=s[:i]+'''        // Two rows replace both carried values on the backedge. An odd
        // height keeps the one-row loop, so priming and the last tap stay
        // inside the proved span. Every store stays in its original order.
        let step = rows_per_trip(height, strip.groups, self.expression.cells.len());
        for n in 0..step {
            let row = b.ins().iadd_imm(at, n * width);
'''+ one +'''            drop(vectors.drain(..strip.groups));
        }
        let next = b.ins().iadd_imm(at, width * step);
'''+s[j:]
s=s.replace('&args(next, &vectors[strip.groups..])','&args(next, &vectors)')
i=s.index('#[test]\nfn complete_row')
s=s[:i]+'''// Use the existing straight-line expression budget for the whole trip.
fn rows_per_trip(height:u64, groups:usize, cells:usize) -> i64 {
    if height.is_multiple_of(2) && groups.saturating_mul(cells) <= 64 { 2 } else { 1 }
}

#[test]
fn complete_row_pairs_end_at_the_last_proved_tap() {
    for height in 3..=39u64 {
        for (groups, cells) in [(1,27),(2,32),(3,21),(5,13),(4,17)] {
            let step=rows_per_trip(height, groups, cells) as u64;
            assert_eq!(step==2, height%2==0 && groups*cells*2<=128);
            let mut held=[0,1];
            let mut seen=Vec::new();
            for at in (1..=height).step_by(step as usize) {
                for i in at..at+step {
                    assert_eq!(held,[i-1,i]);
                    seen.push(i);
                    held=[held[1],i+1];
                }
            }
            assert_eq!(seen,(1..=height).collect::<Vec<_>>());
            assert_eq!(held,[height,height+1]);
        }
    }
}

'''+s[i:]
q.write_text(s)
subprocess.run(['rustfmt','--edition','2024',q],check=True)
