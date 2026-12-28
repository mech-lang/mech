"""Compare the two pivot representations whose ordinary link addresses match."""
from common import *
from types import SimpleNamespace
import runpy

out=HERE/'matched-representations'
out.mkdir()
lib=runpy.run_path(str(TOOLS/'benchmark-polybench-studies.py'))
sources=lib['source_paths'](REPO,STATISTICS)
options=SimpleNamespace(a=SCRATCH/'carried-pivot-column/qualified/arm/arm.json',
                        b=HERE/'qualified/arm/arm.json',c=C_INDEX)
plan=lib['plan_core'](options,sources,['gramschmidt'],('first','second'),
                     'same-address-pivot-representations','pivot-representation-diagnostic',{})
symbols={'_mech_compact_allocate','_mech_compact_numeric_5','_mech_compact_closed_v2'}
placements={}
for lane in ('whole','entry'):
    found={}
    for role in 'AB':
        path=plan['actors'][lane]['gramschmidt'][role]['argv'][0]
        nm=subprocess.check_output(['nm','-nm',path],text=True)
        found[role]={line.split()[-1]:line.split()[0] for line in nm.splitlines()
                     if line.split() and line.split()[-1] in symbols}
    assert set(found['A'])==symbols and found['A']==found['B'], (lane,found)
    placements[lane]=found
plan['placements']=placements
write(out/'plan.json',plan)
runner=runpy.run_path(str(sources['runner']))
for stage in plan['stages']:
    runner['measure_stage'](SimpleNamespace(out=out,stage=stage,action='run',
        plan_sha256=sha(out/'plan.json'),save_process_output=True),plan,sources)
