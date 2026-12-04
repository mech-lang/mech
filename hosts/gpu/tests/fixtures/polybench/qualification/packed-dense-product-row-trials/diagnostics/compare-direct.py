"""Measure the prepared-destination numerical path with ordinary strict C."""
import runpy
from types import SimpleNamespace
from common import *
dest=HERE/'direct-diagnostic'
dest.mkdir()
lib=runpy.run_path(str(TOOLS/'benchmark-polybench-studies.py'))
sources=lib['source_paths'](REPO,STATISTICS)
arg=SimpleNamespace(a=BASE, b=HERE/'qualified/arm/arm.json', c=C_INDEX)
plan=lib['plan_core'](arg,sources,['3mm'],('first','second'),
                     'packed-left-fringe-direct-check','direct-diagnostic',{})
plan['stages']={k:v for k,v in plan['stages'].items() if k.endswith('-direct')}
write(dest/'plan.json',plan)
runner=runpy.run_path(str(sources['runner']))
for stage in plan['stages']:
    runner['measure_stage'](SimpleNamespace(out=dest,stage=stage,action='run',
        plan_sha256=sha(dest/'plan.json'),save_process_output=True),plan,sources)
