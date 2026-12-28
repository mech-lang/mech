from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import json, subprocess, sys, os
base=Path('/private/tmp/mech-polybench-optimization')
repo=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
out=Path(__file__).resolve().parent
control=base/'gram-complete-control/control'
a=base/'reflected-phase/verified-count-driver'
b=base/'transactional-projection/reviewed/qualified-driver'
campaign=base/'b-stream-timing/campaign.py'
strict=base/'rebuilt-c'
def run(name,argv):
    with (out/(name+'.log')).open('x') as log:
        subprocess.run([sys.executable,*map(str,argv)],cwd=repo,stdout=log,stderr=subprocess.STDOUT,check=True,
            env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','LD_','DYLD_'))})
def arm(task):
    label,driver,kind=task
    if kind=='all': argv=[repo/'scripts/qualify-polybench-compact-call.py','--driver',driver,'--out',out/f'all-{label}']
    else: argv=[repo/'scripts/qualify-polybench-automatic-storage.py','--repo',repo,'--driver',driver,'--case','gramschmidt',
               '--changed-control',control,'--out',out/f'whole-{label}']
    run(f'{kind}-{label}',argv)
with ThreadPoolExecutor(max_workers=3) as pool:
    list(pool.map(arm,[(arm_name,driver,kind) for kind in ['whole','all'] for arm_name,driver in [('previous',a),('candidate',b)]]))
for stage in ('screen','confirm'):
    argv=[repo/'scripts/benchmark-polybench-automatic-storage.py','plan','--repo',repo,'--case','gramschmidt','--previous',out/'whole-previous',
        '--candidate',out/'whole-candidate','--control',control,'--strict-kernel',strict/'gramschmidt','--lane','whole','--phase',stage,'--out',out/f'whole-{stage}']
    run(f'plan-whole-{stage}',argv)
argv=[campaign,'bind','--repo',repo,'--out',out/'prepared','--a-driver',a,'--b-driver',b,'--a-qualification',out/'all-previous',
      '--b-qualification',out/'all-candidate','--strict-c',strict]
for lane,receipt in [('work','report'),('bank','evidence'),('whole','qualification')]:
    for arm_name in ('previous','candidate'):
        argv.extend(['--evidence',out/f'{lane}-{arm_name}'/(receipt+'.json')])
run('bind-prepared',argv)
