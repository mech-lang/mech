"""Verify archived competitor and direct timing observations, workers and intervals."""
import hashlib
import json
import math
from pathlib import Path
import runpy
import tarfile

root=Path(__file__).resolve().parent


def read(path):
    return json.loads(path.read_bytes())


def sha(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream,'sha256').hexdigest()


plan=read(root/'plan.json')
freeze=read(root/'freeze.json')
assert sha(root/'plan.json')==freeze['plan']['sha256']
assert sha(root/'competitor.py')==freeze['runner']['sha256']
for name in ('statistics','validation','runner'):
    ref=plan['sources'][name]
    assert sha(root/'source'/Path(ref['path']).name)==ref['sha256']
assert sha(root/'baseline-qualification.json')==plan['baseline_qualification']['sha256']
validator=runpy.run_path(str(root/'source/qualify-polybench-compact-call.py'))['validation']
runner=runpy.run_path(str(root/'source/benchmark-polybench-boundaries.py'))
statistics=runpy.run_path(str(root/'source/campaign.py'))
want=read(root/'source/expected.json')
with tarfile.open(root/'actors.tar.xz') as actors:
    for lane in ('whole','entry','direct'):
        for role,record in plan['actors'][lane]['2mm'].items():
            assert hashlib.sha256(actors.extractfile(record['sha256']).read()).hexdigest()==record['sha256']
for label,stage in plan['stages'].items():
    path=root/label
    actors=plan['actors'][stage['lane']]
    verified=runner['summarize'](path,stage,statistics,actors)
    verified['plan_sha256']=freeze['plan']['sha256']
    assert verified==read(path/'result.json'),label
    log=(path/'observations.jsonl').read_text().splitlines()
    with tarfile.open(path/'processes.tar.xz') as transcript:
        assert len(transcript.getmembers())==len(log)*2
        for line in log:
            row=json.loads(line)
            actor=actors[row['case']][row['actor']]
            prefix=f"{row['block']:02}-{row['case']}-{row['actor']}"
            assert transcript.extractfile(prefix+'.stderr').read()==b''
            raw=transcript.extractfile(prefix+'.stdout').read()
            assert hashlib.sha256(raw).hexdigest()==row['stdout_sha256']
            if row['actor']=='C' and stage['lane']!='whole':
                parsed=json.loads(raw.splitlines()[-1])
                assert len(parsed['values'])==len(want)
                assert all(math.isclose(a,b,abs_tol=1e-9,rel_tol=1e-10) for a,b in zip(parsed['values'],want))
                value,=parsed['samples_seconds']
            else:
                calls=validator(raw.decode(),len(want),True)
                value=calls['actual']['seconds']
                assert all(all(record[k]==v for k,v in actor['expected'].items()) for record in calls.values())
            assert math.isfinite(value) and value>0 and value==row['seconds']
print('Verified exact archived crossover executables, process transcripts and stage statistics.')
