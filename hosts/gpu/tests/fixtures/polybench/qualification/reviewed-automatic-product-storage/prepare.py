from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import sys,subprocess as sp,json,os
s=Path('/private/tmp/mech-polybench-optimization')
p=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
q=s/'automatic-v2'
bs=s/'b-stream-timing'
c=bs/'campaign.py'
a=s/'outer-ordered-phase/b1-driver'
b=s/'automatic-matrix-storage/edge-review/qualified-driver'
env=os.environ.copy()
env['PYTHONDONTWRITEBYTECODE']='1'
def run(script,*args):
 sp.run(['python3',str(script),*map(str,args)],check=True,cwd=p,env=env)
intent=json.loads((s/'automatic-qualification/intent.json').read_text())
intent['study']='automatic-product-storage-reviewed'
intent['physical_work_hypothesis']+=' The reviewed compiler also protects unused inputs and restores source-order allocation-denial origins. Both ordinary timing hosts share identical source and build flags.'
(q/'intent.json').write_text(json.dumps(intent,indent=2)+'\n')
run(c,'declare','--out',bs/'study-automatic-reviewed','--repo',p,'--intent',q/'intent.json')
def arm(task):
 case,name,driver=task
 folder=q/(case+'-'+name)
 with (q/(folder.name+'.log')).open('w') as o:
  if case=='all':
   cmd=[p/'scripts/qualify-polybench-compact-call.py','--driver',driver,'--out',folder]
  else:
   cmd=[p/'scripts/qualify-polybench-automatic-storage.py','--repo',p,'--case',case,'--driver',driver,'--out',folder]
   if name=='candidate': cmd+=['--direct-output']
  sp.run(['python3',*map(str,cmd)],cwd=p,env=env,stdout=o,stderr=sp.STDOUT,check=True)
with ThreadPoolExecutor(max_workers=3) as e:
 list(e.map(arm,[(n,k,d) for n in ['3mm','doitgen','all'] for k,d in [('previous',a),('candidate',b)]]))
for phase in ['screen','confirm']:
 for case in ['3mm','doitgen']:
  for lane in ['whole','kernel']:
   run(p/'scripts/benchmark-polybench-automatic-storage.py','plan','--repo',p,'--case',case,'--previous',q/(case+'-previous'),'--candidate',q/(case+'-candidate'),'--control',s/'automatic-call-control'/('scored-'+case),'--strict-kernel',s/'rebuilt-c'/case,'--out',q/('-'.join([case,lane,phase])),'--phase',phase,'--lane',lane)
