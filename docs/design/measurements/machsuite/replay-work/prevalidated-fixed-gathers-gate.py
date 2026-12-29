from pathlib import Path
from argparse import ArgumentParser
from recover_workers import read

parser = ArgumentParser()
parser.add_argument('parent')
parser.add_argument('trial')
parser.add_argument('accepted_sha')
parser.add_argument('candidate_sha')
a = parser.parse_args()
p, s = a.parent, a.trial
assert Path(s+'-compiler/commit').read_text().strip() == a.candidate_sha
assert Path(p+'-compiler/commit').read_text().strip() == a.accepted_sha
ref, trial, preflight = [read(Path(name)) for name in [
    p+'-qualified/qualification.json', s+'-qualified/qualification.json', s+'-probe-objects/results.json',
]]
assert set(ref)==set(trial)==set(preflight) and len(ref)==30
for case, result in trial.items():
    data=preflight[case]
    assert result['original']['object_sha256']==result['decoded']['object_sha256']==data['sha256']
    assert (ref[case]['original']['object_sha256']!=data['sha256'])==data['changed']
    for kind in ('original','decoded'):
        for lane in ('entry','whole'):
            assert result[kind]['qualified'][lane]['output_sha256']==ref[case][kind]['qualified'][lane]['output_sha256']
proof=read(Path(s+'-proof/results.json'))
assert set(proof)=={'ellpack/small','ellpack/stock','ellpack/large'}=={k for k,r in preflight.items() if r['changed']}
assert all(r['after']['object_sha256']==preflight[k]['sha256'] for k,r in proof.items())
assert all(r['after']['scan']['terms']==16 and r['after']['row_bounds_branches']==0 for r in proof.values())
direct=read(Path(s+'-direct/results.json'))
assert len(direct)==70 and sum(x['cases'] for x in direct.values())==186648
assert '654 linked comparisons' in Path(s+'-replay.log').read_text()
assert '1356 linked comparisons' in Path(s+'-prefix-replay.log').read_text()
assert '628 passed; 0 failed;' in Path(s+'-tests.log').read_text()
print('All pre-timing hash, output, recovered failure, instruction and test checks pass.')
