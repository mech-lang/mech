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
assert set(proof)=={'backprop/small','backprop/stock','backprop/large'}=={k for k,r in preflight.items() if r['changed']}
assert all(r['after']['object_sha256']==preflight[k]['sha256'] for k,r in proof.items())
assert all(row['after']['stack_operands_per_group']==0 and row['before']['stack_operands_per_group']==0 for row in proof.values())
direct=read(Path(s+'-direct/map-results.json'))
assert len(direct)==16 and sum(v['comparisons'] for v in direct.values())==6768 and sum(v['changed'] for v in direct.values())==10
recovery=read(Path(s+'-replay/results.json'))
publication=read(Path(s+'-publication/results.json'))
assert len(recovery)==6 and sum(len(v) for v in recovery.values())==114
assert len(publication)==6 and sum(len(v['automatic_after']) for v in publication.values())==114
assert '628 passed; 0 failed;' in Path(s+'-tests.log').read_text()
print('All pre-timing hash, output, recovered failure, instruction and test checks pass.')
