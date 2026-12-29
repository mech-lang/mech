from pathlib import Path
import sys
from recover_workers import read

stem,parent=sys.argv[1:3]
files=[Path(x+'-qualified/qualification.json') for x in (parent,stem)]
before,after=[read(path) for path in files]
probe=read(Path(stem+'-probe-objects/results.json'))
proof=read(Path(stem+'-proof/results.json'))
assert set(before)==set(after)==set(probe) and len(after)==30
assert {key for key,v in probe.items() if v['changed']}==set(proof)=={'ellpack/small','ellpack/stock'}
for key,forms in after.items():
    assert forms['original']['object_sha256']==forms['decoded']['object_sha256']==probe[key]['sha256']
    assert (before[key]['original']['object_sha256']!=probe[key]['sha256'])==probe[key]['changed']
    for form,value in forms.items():
        for boundary in ('entry','whole'):
            assert value['qualified'][boundary]['output_sha256']==before[key][form]['qualified'][boundary]['output_sha256']
direct=read(Path(stem+'-typed-direct/results.json'))
assert len(direct)==70 and sum(d['cases'] for d in direct.values())==152712
assert '1356 linked comparisons' in Path(stem+'-prefix-replay.log').read_text()
assert '1734 linked comparisons' in Path(stem+'-core-replay.log').read_text()
assert '628 passed; 0 failed;' in Path(stem+'-tests-summary.log').read_text()
for size,count in [('small',41),('stock',26)]:
    result=proof['ellpack/'+size]
    assert result['after']['skipped_pairs']==count
    assert result['after']['sha']==probe['ellpack/'+size]['sha256']
print('Verified exact original and decoded outputs, emitter scope, focused tests and sparse row recovery.')
