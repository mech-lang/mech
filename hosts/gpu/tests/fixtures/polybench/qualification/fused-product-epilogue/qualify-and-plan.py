from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import json,shutil,subprocess as sp,os,sys
root=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
base=Path('/private/tmp/mech-polybench-optimization')
exp=base/'automatic-product-epilogues'
out=Path(__file__).resolve().parent
frozen=out/'frozen-source'
campaign=base/'b-stream-timing/campaign.py'
study=base/'b-stream-timing/study-product-epilogue'
control=base/'automatic-matrix-storage/gemm-control/qualified'
prior=base/'automatic-matrix-storage/edge-review/qualified-driver'
cand=exp/'qualified-driver'
env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','LD_','DYLD_'))}
env['PYTHONDONTWRITEBYTECODE']='1'
def run(label,*args):
    with (out/(label+'.log')).open('x') as f:
        sp.run([sys.executable,*map(str,args)],cwd=root,env=env,stdout=f,stderr=sp.STDOUT,check=True)
def qualify(config):
    arm,kind,driver=config
    if kind=='all':
        run('all-'+arm,frozen/'scripts/qualify-polybench-compact-call.py','--driver',driver,'--out',out/('all-'+arm))
    elif kind=='gemm':
        run('gemm-'+arm,frozen/'scripts/qualify-polybench-automatic-storage.py','--repo',frozen,'--case','gemm','--driver',driver,'--out',out/('gemm-'+arm),
            *(['--direct-output'] if arm=='candidate' else []))
    else:
        run('work-'+arm,base/'phase-diagnostics/run-work.py',frozen,driver,out/('work-'+arm),'gemm')
if __name__=='__main__':
    shutil.copyfile(exp/'intent-primary.json',out/'intent.json')
    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(qualify,[(arm,c,driver) for c in ('gemm','all','work') for arm,driver in [('previous',prior),('candidate',cand)]]))
    for phase in ('screen','confirm'):
        for lane in ('whole','kernel'):
            name=f'gemm-{lane}-{phase}'
            run(name+'-plan',root/'scripts/benchmark-polybench-automatic-storage.py','plan','--case','gemm','--repo',root,'--previous',out/'gemm-previous','--candidate',out/'gemm-candidate','--control',control,'--strict-kernel',base/'rebuilt-c/gemm','--phase',phase,'--lane',lane,'--out',out/name)
    if (study/'binding.json').is_file():
        preliminary=json.loads((study/'binding.json').read_text())
        assert preliminary['calls_timed']==0 and not any((study/n).exists() for n in ('screen','confirm','milestone','freeze.json','holdout'))
        assert all(any(str(out.parent/'all-') in item['path'] for item in arm['qualification']) for arm in preliminary['arms'].values())
        (study/'binding.json').rename(out.parent/'initial-binding.json')
    run('bind',campaign,'bind','--repo',root,'--out',study,'--a-driver',prior,'--b-driver',cand,
        '--a-qualification',out/'all-previous','--b-qualification',out/'all-candidate','--strict-c',base/'rebuilt-c',
        '--evidence',out/'gemm-previous/qualification.json','--evidence',out/'gemm-candidate/qualification.json',
        '--evidence',out/'work-previous/report.json','--evidence',out/'work-candidate/report.json')
    for name in ('intent.json','binding.json'):
        shutil.copyfile(study/name,out/('prepared-'+name))
