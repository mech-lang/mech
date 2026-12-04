"""Compare alternate function order with published workers under the regular clock."""
import runpy
from types import SimpleNamespace
from common import *

dest=HERE/'order-diagnostic'
dest.mkdir()
lib=runpy.run_path(str(TOOLS/'benchmark-polybench-studies.py'))
sources=lib['source_paths'](REPO,STATISTICS)
arg=SimpleNamespace(a=BASE, b=HERE/'exports-first-qualified/arm/arm.json', c=C_INDEX)
plan=lib['plan_core'](arg,sources,['3mm'],('first','second'),
                     'packed-fringe-exports-first','ordinary-link-diagnostic',{})
write(dest/'plan.json',plan)
runner=runpy.run_path(str(sources['runner']))
for stage in plan['stages']:
    runner['measure_stage'](SimpleNamespace(out=dest,stage=stage,action='run',
        plan_sha256=sha(dest/'plan.json'),save_process_output=True),plan,sources)
