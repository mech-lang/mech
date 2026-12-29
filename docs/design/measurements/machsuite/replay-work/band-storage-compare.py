from pathlib import Path
from recover_workers import digest,read
prev=read(Path('packed-offsets-qualified/qualification.json'))
trial=read(Path('band-storage-probe-objects/results.json'))
accepted=read(Path('output-packing-qualified/qualification.json'))
assert list(sorted(prev))==list(sorted(trial))==list(sorted(accepted)) and len(trial)==30
changed={k for k,v in trial.items() if v['changed']}
assert changed=={'stencil3d/large','stencil3d/stock'}
kept=[]
for k,v in trial.items():
    expected=prev if k in changed else accepted
    assert expected[k]['original']['object_sha256']==expected[k]['decoded']['object_sha256']==v['sha256']
    if v['sha256']!=prev[k]['original']['object_sha256']:kept.append(k)
assert sorted(kept)==['stencil2d/stock','stencil3d/small']
print('Restored byte-exact:',sorted(changed),'Preserved earlier change:',sorted(kept),'Other 26 unchanged')
