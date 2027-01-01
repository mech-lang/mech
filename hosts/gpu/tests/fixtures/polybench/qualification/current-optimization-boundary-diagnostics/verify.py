"""Check raw observations, identical Cholesky labels, and MVT phase ratios."""
import hashlib
import json
import math
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parent


def read(path):
    return json.loads(path.read_text())


for path, expected in read(root/'files.json').items():
    assert hashlib.sha256((root/path).read_bytes()).hexdigest() == expected

repeats = sorted((root/'cholesky').glob('repeat-*'))
report = read(root/'cholesky/pooled.json')
assert len(repeats)==4
for lane in ('whole','entry'):
    figures = {role:[] for role in 'AB'}
    for repeat in repeats:
        plan = read(repeat/'plan.json')
        stage = 'confirm-'+lane
        actors = plan['actors'][lane]['cholesky']
        assert actors['A']==actors['B']
        rows = iter((repeat/stage/'observations.jsonl').read_text().splitlines())
        values = {role:[] for role in 'ABC'}
        for scheduled in plan['stages'][stage]['schedule']:
            for role in scheduled['order']:
                row=json.loads(next(rows))
                assert (row['case'],row['actor'],row['block'])==('cholesky',role,scheduled['block'])
                assert row['binary_sha256']==actors[role]['sha256']
                assert row['seconds']>0
                values[role].append(row['seconds'])
        assert next(rows,None) is None and all(len(v)==24 for v in values.values())
        med = {role:median(samples) for role,samples in values.items()}
        for role in 'AB':
            figures[role].append(med[role]/med['C'])
    for role,key in (('A','previous_ratio'),('B','new_ratio')):
        point=math.prod(figures[role])**(1/len(repeats))
        assert math.isclose(point,report[lane]['cases']['cholesky'][key],rel_tol=1e-15)
print('Verified Cholesky observations and equal Mech actor fingerprints.')

mvt=root/'mvt'
if mvt.is_dir():
    schedule=read(mvt/'schedule.json')
    actors=read(mvt/'actors.json')
    rows=[json.loads(line) for line in (mvt/'observations.jsonl').read_text().splitlines()]
    phases=read(mvt/'attribution.json')
    assert len(schedule)==len(rows)==72
    assert [row['order'] for row in rows]==schedule
    for block,row in enumerate(rows):
        assert row['block']==block and set(row['measurements'])==set(actors)
    samples=[row['measurements'] for row in rows]
    c=median(row['C']['complete'] for row in samples)
    for role in ('A','U','M'):
        assert phases[role]['over_C_complete']==median(row[role]['complete'] for row in samples)/c
    for phase in ('binding','heap_setup','retirement','teardown'):
        assert phases[phase]['over_C_complete']==median(row['M'][phase] for row in samples)/c
    print('Verified MVT relink and phase ratios.')
