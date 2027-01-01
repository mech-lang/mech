from pathlib import Path
import hashlib,json,subprocess,sys,shutil
D=Path(__file__).resolve().parent;Q=D/'edges'/sys.argv[1];Q.mkdir(parents=True,exist_ok=True);S=D.parent;R=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech');driver=Path(sys.argv[2]);case=S/'gram-next/guard/all/cholesky/original';payload=json.loads((case/'inputs.json').read_text());payload['A']['shape']=[7,7];payload['A']['values']=[1 if i//7==i%7 else 0.0 for i in range(49)];payload['n']={'u64':7};(Q/'inputs.json').write_text(json.dumps(payload)+'\n');source=(R/'hosts/gpu/tests/fixtures/polybench/cholesky.mec').read_text().replace('40,40','7,7').replace('Cholesky','FactorWitness');(Q/'case.mec').write_text(source)
summary={};
def sha(s):return hashlib.sha256(s).hexdigest()
for name,mode in [('original','emit-compact'),('decoded','emit-compact-decoded')]:
 out=Q/name;out.mkdir(exist_ok=True);shutil.copyfile(D/'edge.rs',out/'edge.rs');shutil.copytree(case/'compact_runtime',out/'compact_runtime',dirs_exist_ok=True)
 with (out/'emit.log').open('w') as log:subprocess.run([driver,Q/'case.mec',Q/'inputs.json','0',mode+'='+str(out/'entry.o')],check=True,cwd=R,stdout=log,stderr=log)
 m=json.loads((out/'entry.metadata.json').read_text());subprocess.run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg=entry.o','edge.rs','-o','edge-worker'],cwd=out,check=True,capture_output=True);ports={bytes.fromhex(x['name'].split('mech-source-input-')[-1]).decode():x['input_offset'] for x in m['inputs']};x=subprocess.run([out/'edge-worker',str(m['input_words']),str(ports['A']),str(ports['n'])],check=True,capture_output=True,cwd=out);(out/'stdout').write_bytes(x.stdout);rec=x.stdout.decode().splitlines();summary[name]=dict(object=m['object_sha256'],complete_stdout=sha(x.stdout),relative_source='case.mec',rows=[line for line in rec if not line.startswith(('out','visible-'))],cold_private_first_updates=all(line.endswith('true') for line in rec if line.startswith('visible-')),direct_row_sites=[site for phase in m['numeric_phases'] for site in phase.get('contiguous_row_folds',[])])
 if name=='decoded':assert summary['original']==summary['decoded']
 print(name,summary[name]['rows']);
if sys.argv[1]=='after':
 b=json.loads((D/'edges/before/receipt.json').read_text());assert b['original']['complete_stdout']==summary['original']['complete_stdout'];assert summary['original']['direct_row_sites']
(Q/'receipt.json').write_text(json.dumps(summary,indent=2)+'\n')
