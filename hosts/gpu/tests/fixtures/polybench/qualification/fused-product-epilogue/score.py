from pathlib import Path
import itertools,subprocess as sp,os
s=Path('/private/tmp/mech-polybench-optimization')
q=s/'automatic-product-epilogues/measurement/uniform'
p=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
t=s/'b-stream-timing'
env=os.environ.copy();env['PYTHONDONTWRITEBYTECODE']='1'
def run(*args):sp.run(['python3',*map(str,args)],check=True,env=env,cwd=p)
for phase,lane in itertools.product(['screen','confirm'],['whole','kernel']):
 run(p/'scripts/benchmark-polybench-automatic-storage.py','run','--repo',p,'--case','gemm','--previous',q/'gemm-previous','--candidate',q/'gemm-candidate','--control',s/'automatic-matrix-storage/gemm-control/qualified','--strict-kernel',s/'rebuilt-c/gemm','--out',q/('gemm-'+lane+'-'+phase),'--phase',phase,'--lane',lane)
for stage in ['screen','confirm']:
 run(t/'campaign.py',stage,'--out',t/'study-product-epilogue','--repo',p)
