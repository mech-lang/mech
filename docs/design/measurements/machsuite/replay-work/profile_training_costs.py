"""Match the previous measured link and the current compiler object for ordered training profiles."""
from pathlib import Path
from profile_backprop_regression import link,profile
from recover_workers import read,write,digest
out=Path("training-cost-profile")
actor=read(Path('implied-bounds-matched/plan.json'))['actors']['entry']['backprop/stock']['B']
assert digest(Path("private-increment-qualified/backprop/stock/original/entry.o"))==actor['object_sha256']
asm=link(actor,out/'stock')
result={}
for period in [173,277]:
    info=profile(actor,out/'stock',asm,800,period)
    print(period,info['symbols'].most_common(4),flush=True)
    result[str(period)]=info
write(out/'results.json',result)
