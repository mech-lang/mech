"""Current Cholesky diagnostic with identical Mech actors and fresh C samples."""
from types import SimpleNamespace
import runpy
from common import *

reference = SCRATCH / 'projection-normalization-suite/assembled/plan.json'
published = read(reference)
sources = {name: valid(published['sources'][name]) for name in ('statistics', 'validation', 'cases', 'runner')}
protocol = runpy.run_path(str(sources['statistics']))
measure = runpy.run_path(str(sources['runner']))['measure_stage']

for suffix in ('', '-recheck', '-confirm-three', '-confirm-four'):
    name = HERE.name + suffix
    folder = HERE / 'studies' / name
    folder.mkdir(parents=True, exist_ok=True)
    actors = {}
    stages = {}
    for lane in ('whole', 'entry'):
        stage = 'confirm-' + lane
        selected = published['actors'][lane]['cholesky']
        actors[lane] = {'cholesky': {'A': selected['B'], 'B': selected['B'], 'C': selected['C']}}
        stages[stage] = {'scope': ['cholesky'], 'population': published['stages']['optimization-' + lane]['population'],
                         'group': 'diagnostic', 'lane': lane, 'seed': protocol['seed'](name, stage),
                         'schedule': protocol['schedule'](name, stage, ['cholesky'])}
    plan = {'kind': 'identical-worker-check', 'published_plan': sha(reference), 'sources': published['sources'],
            'actors': actors, 'stages': stages}
    target = folder / 'plan.json'
    write(target, plan)
    for stage in stages:
        args = SimpleNamespace(action='run', out=folder, stage=stage, plan_sha256=sha(target), save_process_output=True)
        measure(args, plan, sources)
