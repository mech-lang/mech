from pathlib import Path
import itertools
import subprocess as sp
import os
s=Path('/private/tmp/mech-polybench-optimization')
p=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
q=s/'automatic-qualification'
a=s/'automatic-call-control'
os.environ['PYTHONDONTWRITEBYTECODE']='1'
def run(*args):
 sp.run(list(map(str,args)),check=True,cwd=p)
for case in ['3mm','doitgen']:
 run('python3',p/'scripts/prepare-polybench-complete-control.py','--repo',p,'--suite','/Users/cim310/mech-lang/benchmarks/experiments/polybench/pr1000-20261125/vendor/polybench-c-4.2.1-beta','--raw-build','/Users/cim310/mech-lang/benchmarks/experiments/polybench/pr1000-20261125/build/v4.2.1-mini','--case',case,'--strict-kernel',s/'rebuilt-c'/case,'--out',a/('scored-'+case))
for action in ['plan','run']:
 for phase,case,lane in itertools.product(['screen','confirm'],['3mm','doitgen'],['whole','kernel']):
  run('python3',p/'scripts/benchmark-polybench-automatic-storage.py',action,'--repo',p,'--case',case,'--previous',q/(case+'-previous'),'--candidate',q/(case+'-candidate'),'--control',a/('scored-'+case),'--strict-kernel',s/'rebuilt-c'/case,'--out',q/('-'.join([case,lane,phase])),'--phase',phase,'--lane',lane)
for stage in ['screen','confirm']:
 run('python3',s/'b-stream-timing/campaign.py',stage,'--out',s/'b-stream-timing/study-automatic','--repo',p)
