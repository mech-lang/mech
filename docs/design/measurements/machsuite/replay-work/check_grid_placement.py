"""Verify timed alignment worker identity and compare internal addresses."""
from pathlib import Path
from profile_radix_hot_paths import OBJDUMP
from recover_workers import read,digest
import subprocess
plan=read(Path('affine-grid-matched/plan.json'))
nm=Path(OBJDUMP).with_name("llvm-nm")
for lane,key in plan['matched_entry_placements']:
    addresses=[]
    for role in 'AB':
        actor=plan['actors'][lane][key][role]
        binary=Path(actor['path'])/actor['binary']
        assert digest(binary)==actor['binary_sha256']
        lines=subprocess.check_output([nm,'--defined-only',binary],text=True).splitlines()
        symbols={row.split()[-1]:int(row.split()[0],16) for row in lines if len(row.split())==3}
        entry,leaf=[symbols[s] for s in ['_mech_compact_closed_v2','_.Lfn6']]
        assert actor['entry_address']==entry
        addresses.append([hex(entry),hex(leaf)])
    print(lane,key,*addresses,flush=True)
