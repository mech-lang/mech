"""Exercise provisional empty writes in every slot and reject a bad count after partial construction."""
from pathlib import Path
from recover_workers import read,write,digest
import sys
import verify_md_grid_recovery as base
a,b=sys.argv[1:]
begin=base.PROBE.index('    for population in [0,2,u64::MAX]')
end=base.PROBE.index('    for deny in 1..=attempts')
base.PROBE=base.PROBE[:begin]+r'''
    let n = stock.arrays[occupancy_port].len();
    for period in 2..=6 {
        for residue in 0..period {
            for inverse in [false, true] {
                let mut data = Bindings::new();
                for (i,v) in data.arrays[occupancy_port].iter_mut().enumerate() {
                    if (i%period==residue) != inverse { *v=0; }
                }
                assert_eq!(grid_call(&mut heap,&format!("sparse {period} {residue} {inverse}"),&data.input).0,0);
            }
        }
    }
    for pos in 0..n.min(32) {
        let mut data = Bindings::new();
        data.arrays[occupancy_port][pos]=0;
        assert_eq!(grid_call(&mut heap,&format!("hole {pos}"),&data.input).0,0);
    }
    for pos in [0,n/2,n-1] {
        let mut data = Bindings::new();
        data.arrays[occupancy_port][pos]=u64::MAX;
        assert_ne!(grid_call(&mut heap,&format!("invalid {pos}"),&data.input).0,0);
        assert_eq!(grid_call(&mut heap,"stock",&stock.input).0,0);
    }
'''+base.PROBE[end:]
out=Path(b+'-sparse-counts')
assert not out.exists()
base.verify(Path(a+'-qualified').resolve(),Path(b+'-qualified').resolve(),out.resolve())
summary={}
for case,n in read(out/'results.json').items():
 p=out/case
 before,after=[p/which/'probe.stdout' for which in ('before','after')]
 assert digest(before)==digest(after)
 rows=[r.split() for r in after.read_text().splitlines() if r.startswith('case ')]
 assert sum(r[1]=='sparse' for r in rows)==40
 assert len([r for r in rows if r[1]=='invalid' and int(r[3]) and int(r[4])])==3
 summary[case]=dict(cases=n,sha256=digest(before))
write(Path(b+'-proof/sparse-counts.json'),summary)
