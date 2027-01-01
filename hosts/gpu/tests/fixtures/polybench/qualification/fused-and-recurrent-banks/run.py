from pathlib import Path
import hashlib,json,subprocess as sp,sys
q=Path('/private/tmp/mech-polybench-optimization/bank-milestone');s=q.parent
t=s/'b-stream-timing';d=t/'study-fused-reflected-projection';p=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
g=s/'transactional-projection/reviewed'
commit='b6bddc5a8a0361e6ddf77608434c6650dccd491c'
decision='Assemble the source-derived sole-use epilogue and exclusive reflected/projection bank updates. Durbin and Gram–Schmidt have independent complete-call and prepared-entry speedups. GEMM has a useful direct output route and a physical reduction; its fresh complete-call speedup is inconclusive. Retain those compiler choices based on optimization-only results and use the holdout only after freeze.'
components=[t/'study-product-epilogue',t/'study-reflected-verified-ordinary',g/'measurement/prepared']
evidence=[g/'measurement/qualification-summary.json',g/'measurement/whole-confirm/result.json',s/'reflected-phase/review/qualification.json',s/'reflected-phase/verified-campaign/evidence/summary.json',s/'automatic-product-epilogues/measurement/uniform/publication/summary.json',q/'build.json']
def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def run(stage,*args):sp.run(['python3',str(t/'campaign.py'),stage,'--out',str(d),'--repo',str(p),*map(str,args)],check=True,cwd=p)
stage=sys.argv[1]
if stage=='milestone':
 files=sp.check_output(['git','diff-tree','--no-commit-id','--name-only','-r',commit],cwd=p,text=True).splitlines()
 receipt={'source_commit':commit,'compiler_sha256':sha(g/'qualified-driver'),'build':(g/'build-qualified.log').read_text(),'committed_source_hashes':{f:hashlib.sha256(sp.check_output(['git','show',commit+':'+f],cwd=p)).hexdigest() for f in files}}
 (q/'build.json').write_text(json.dumps(receipt,indent=2)+'\n')
 run('milestone','--decision',decision,*[v for f in components for v in ['--component-study',f]],*[v for f in evidence for v in ['--evidence',f]])
elif stage=='freeze':
 run('freeze','--decision',decision,'--candidate-commit',commit,'--candidate-build-receipt',q/'build.json',*[v for f in evidence for v in ['--evidence',f]])
 (q/'frozen-sha256.txt').write_text(sha(d/'freeze.json')+'\n')
elif stage=='holdout':
 run('holdout','--freeze-sha256',(q/'frozen-sha256.txt').read_text().strip())
