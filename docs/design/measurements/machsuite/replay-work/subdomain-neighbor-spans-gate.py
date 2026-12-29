"""Confirm scope, compiled object identity, and completed checks before the primary run."""
from pathlib import Path
import sys

from recover_workers import read

parent, trial, parent_sha, trial_sha = sys.argv[1:5]
s, p = trial, parent
assert Path(s+'-compiler/commit').read_text().strip() == trial_sha
assert Path(p+'-compiler/commit').read_text().strip() == parent_sha
ref, trial, preflight = [read(Path(name)) for name in [
    p+'-qualified/qualification.json', s+'-qualified/qualification.json', s+'-probe-objects/results.json',
]]
assert set(ref) == set(trial) == set(preflight) and len(ref) == 30
for case, result in trial.items():
    data = preflight[case]
    assert result['original']['object_sha256'] == result['decoded']['object_sha256'] == data['sha256']
    assert (ref[case]['original']['object_sha256'] != data['sha256']) == data['changed']
    for kind in ('original', 'decoded'):
        for lane in ('entry', 'whole'):
            assert result[kind]['qualified'][lane]['output_sha256'] == ref[case][kind]['qualified'][lane]['output_sha256']
proof = read(Path(s+'-proof/results.json'))
assert set(proof) == {f'md-grid/{size}' for size in ('stock','large')} == {k for k,r in preflight.items() if r['changed']}
assert all(row['before']['capacity']==row['after']['capacity']==27 for row in proof.values())
assert all(row['before']['packed_span_bytes'] is None and row['after']['packed_span_bytes']==6496 for row in proof.values())
assert all(row['after']['object_sha256'] == preflight[case]['sha256'] for case,row in proof.items())
unrestricted = read(Path('packed-neighbor-spans-probe-objects/results.json'))
assert not preflight['md-grid/small']['changed'] and unrestricted['md-grid/small']['changed']
assert all(preflight[k]['sha256']==unrestricted[k]['sha256'] for k in proof)

direct = read(Path(s+'-direct/results.json'))
assert len(direct) == 6 and sum(row['after']['cases'] for row in direct.values()) == 192000
assert all(row['before']['checked'] == row['after']['checked'] for row in direct.values())
recovery = read(Path(s+'-replay/results.json'))
assert len(recovery) == 6 and sum(recovery.values()) == 222
assert '628 passed; 0 failed;' in Path(s+'-tests.log').read_text()
print('Verified two changed objects and exact small MD Grid restoration, thirty exact qualifications, 192,000 direct cases,',
      sum(recovery.values()), 'replays and 628 focused tests.')
