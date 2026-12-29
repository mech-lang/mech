"""Check descriptor rejection and exact recovery both with and without active positions."""
import sys
from pathlib import Path
import verify_md_grid_recovery as base
from recover_workers import read
a,b=sys.argv[1:]
begin=base.PROBE.index('    for population in [0,2,u64::MAX]')
end=base.PROBE.index('    for deny in 1..=attempts')
base.PROBE=base.PROBE[:begin]+r'''
    for position in [None, Some(0), Some(stock.arrays[occupancy_port].len()-1)] {
        let mut data = Bindings::new();
        data.arrays[occupancy_port].fill(0);
        if let Some(i) = position { data.arrays[occupancy_port][i]=1; }
        for (port, &(slot, rows, _, _)) in MATRICES.iter().enumerate() {
            if port == occupancy_port { continue; }
            for n in [0, 1, rows/2, rows-1] {
                let mut packet=data.input;
                packet[slot+1]=n as u64;
                packet[slot+3]=n as u64;
                let _=grid_call(&mut heap,&format!("reached {position:?} {port} {n}"),&packet);
                assert_eq!(grid_call(&mut heap,"stock",&stock.input).0,0);
            }
        }
    }
'''+base.PROBE[end:]
out=Path(b+'-unused')
assert not out.exists()
base.verify(Path(a+'-qualified').resolve(),Path(b+'-qualified').resolve(),out.resolve())
checks=read(out/'results.json')
assert len(checks)==6 and set(checks.values())=={95},checks
