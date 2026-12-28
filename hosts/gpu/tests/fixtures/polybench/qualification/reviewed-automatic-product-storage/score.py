from pathlib import Path
import itertools,json,subprocess as sp,os
s=Path('/private/tmp/mech-polybench-optimization')
p=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
q=s/'automatic-v2'
t=s/'b-stream-timing'
study=t/'study-automatic-reviewed'
env=os.environ.copy()
env['PYTHONDONTWRITEBYTECODE']='1'
def run(*args):
 sp.run(['python3',*map(str,args)],cwd=p,env=env,check=True)
assert (q/'all-candidate/qualification.json').is_file()
for phase,case,lane in itertools.product(['screen','confirm'],['3mm','doitgen'],['whole','kernel']):
 run(p/'scripts/benchmark-polybench-automatic-storage.py','run','--repo',p,'--case',case,'--previous',q/(case+'-previous'),'--candidate',q/(case+'-candidate'),'--control',s/'automatic-call-control'/('scored-'+case),'--strict-kernel',s/'rebuilt-c'/case,'--out',q/('-'.join([case,lane,phase])),'--phase',phase,'--lane',lane)
for phase in ['screen','confirm']:
 run(t/'campaign.py',phase,'--out',study,'--repo',p)
