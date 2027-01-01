"""Finite MINI equivalence and source maps for the two prospective Gram consumers."""
import hashlib,json,os,re,subprocess,sys
from pathlib import Path
import argparse

p=argparse.ArgumentParser();p.add_argument('arm', choices=('before','after'));p.add_argument('driver',type=Path);p.add_argument('--reuse',type=Path);a=p.parse_args()
root=Path(__file__).resolve().parent;repo=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech');out=root/'qualifications'/a.arm;out.mkdir(parents=True,exist_ok=True);cohort=('covariance','correlation');q=a.reuse or out/'cases';driver=a.driver.resolve();
def read(p):return json.loads(p.read_text())
def digest(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
if not a.reuse:
 with (out/'qualify.log').open('w') as log:subprocess.run([sys.executable,str(repo/'scripts/qualify-polybench-compact-call.py'),'--driver',str(driver),'--case','covariance','--case','correlation','--out',q],cwd=repo,stdout=log,stderr=log,check=True)
report={'driver':digest(driver),'benchmark_observations':0,'forms':{}};summary=read(q/'qualification.json');assert summary['compiler_sha256']==digest(driver)
for case in cohort:
 report['forms'][case]={};source=repo/f'hosts/gpu/tests/fixtures/polybench/{case}.mec';forms=summary['cases'][case];base=read(root.parent/'gram-next/guard/all/qualification.json')['cases'][case]['original']['calls']['actual'];
 for form in ['original','decoded']:
  checked=forms[form];actor=q/case/form;meta=read(actor/'entry.metadata.json');entry=actor/'entry.o';worker=actor/'worker';assert checked['object_sha256']==digest(entry)==meta['object_sha256'];assert digest(worker)==checked['worker_sha256'];assert checked['calls']['actual']['cells']==784
  for k in ['status','origin','shapes','cells','liveout_sha256','max_absolute_error']:
   assert checked['calls']['warm'][k]==checked['calls']['actual'][k]==base[k], (k,checked['calls'],base)
  selected=[v for v in meta['transpose_product_views'] if v['selected']];assert len(selected)==1 and bool(selected[0].get('symmetric_product'))==(a.arm=='after');site=selected[0]['consumer'];record=dict(object=digest(entry),worker=digest(worker),metadata=digest(actor/'entry.metadata.json'),selected_product=selected[0],status=checked['calls']['actual'],qualification_input_sha256=digest(actor/'inputs.json'),file=str(worker));report['forms'][case][form]=record
  if form=='decoded':assert checked['object_sha256']==forms['original']['object_sha256'];continue
  path=out/case;path.mkdir(exist_ok=True);env={k:v for k,v in os.environ.items() if not k.startswith('MECH_')};env['MECH_COMPACT_ROUTE_DUMP']=str(path);env['MECH_COMPACT_ROUTE_SOURCELOCS']='1'
  with (path/'emit.log').open('w') as log:subprocess.run([driver,source,actor/'inputs.json','0','emit-compact='+str(path/'entry.o')],cwd=repo,env=env,stdout=log,stderr=log,check=True)
  assert digest(path/'entry.o')==digest(entry);ranges=read(path/'machine-source-ranges.json');mapped={pc:r['site'] for r in ranges for pc in range(r['start'],r['end'],4)}
  text=subprocess.check_output(['xcrun','llvm-objdump','-d',str(worker)],text=True).split('<_mech_compact_closed_v2>:',1)[1].split('\n\n',1)[0];ins=re.findall(r'(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(\S+)([^\n]*)',text);base_addr=int(ins[0][0],16);inst=[dict(offset=int(addr,16)-base_addr,op=op,bits=bits,operand=operand.strip(),site=mapped.get(int(addr,16)-base_addr)) for addr,bits,op,operand in ins];assert len(inst)*4==meta['code_bytes'];(path/'worker-disassembly.json').write_text(json.dumps(inst,separators=(',',':'))+'\n');multiply={str(i['offset']):1 if i['op']=='fmul' else 2 for i in inst if i['op'] in ['fmul','fmul.2d'] and i['site']==site};potential=[(i['offset'],i['site']) for i in inst if i['op'] in ['fmul','fmul.2d'] and i['site'] in (4294967295,None)];assert not potential,potential;assert multiply and not any(i['op'].startswith(('fmadd','fmla','fmsub','fmls')) for i in inst if i['site']==site);record.update(worker_kernel_addr=base_addr,product_fmul_lanes=multiply,annotated_object=digest(path/'entry.o'),source_map_sha256=digest(path/'machine-source-ranges.json'))
(out/'receipt.json').write_text(json.dumps(report,indent=2)+'\n');print({case:{k:v['object'] for k,v in forms.items()} for case,forms in report['forms'].items()})
