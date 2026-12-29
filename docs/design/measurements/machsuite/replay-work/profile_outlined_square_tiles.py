"""Sample the exact stock warm code at two preselected periods."""
from pathlib import Path
import subprocess
import sys

from check_sparse_placement import entry_address
from profile_backprop_regression import link, profile
from profile_radix_hot_paths import instructions
from recover_workers import CLANG, read, write

trial=sys.argv[1]
key='backprop/stock'
root=Path(trial+'-profile')
plan=read(Path(trial+'-matched/plan.json'))['actors']['entry'][key]
proof=read(Path(trial+'-proof/results.json'))[key]
asm={}
for role, side in [('A','before'),('B','after')]:
    folder=root/role
    asm[role]=link(plan[role],folder)
    if proof[side]['symbol'].startswith('_.Lfn'):
        symbol=proof[side]['symbol'][1:]
        nm=subprocess.check_output([Path(CLANG).with_name('llvm-nm'),'-n',folder/'mech-entry'],text=True)
        [pc]=[int(line.split()[0],16) for line in nm.splitlines() if line.endswith(' _'+symbol)]
        shift=pc-entry_address(folder/'mech-entry')
        assert shift>=0 and not shift in asm[role][0],shift
        leaf=instructions(folder,'mech-entry',symbol)
        (folder/'mech-entry.asm').replace(folder/'outlined.asm')
        asm[role][0].update({offset+shift: ops for offset,ops in leaf.items()})
result={}
for role,period in [('A',173),('B',173),('B',277),('A',277)]:
    group=profile(plan[role],root/role,asm[role],600,period)
    result[role+'/'+str(period)]=group
    print(role,period,sum(group['symbols'].values()),group['stack_samples'],flush=True)
write(root/'results.json',result)
