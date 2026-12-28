"""Build original and decoded normal compact workers. Compare whole output, error origin, inputs, storage and retry on synthetic dynamic call packets. Untimed."""
import argparse
import hashlib
import json
import runpy
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess

root=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
w=Path(__file__).resolve().parent
parse=argparse.ArgumentParser(description=__doc__)
parse.add_argument('driver',type=Path);parse.add_argument('out',type=Path)
parse.add_argument('--previous',type=Path)
args=parse.parse_args()
driver=args.driver.resolve();out=args.out.resolve();out.mkdir()
prior=args.previous.resolve() if args.previous else None
env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','DYLD_','LD_'))}
def sha(file):return hashlib.sha256(file.read_bytes()).hexdigest()
def jwrite(p,v):p.write_text(json.dumps(v,indent=2)+'\n')
def u(x):return int.from_bytes(struct.pack('>d',x),'big')
def f(x):return struct.unpack('>d',x.to_bytes(8,'big'))[0]
def seq(R,C,special):
 if special:return [special[k%len(special)] for k in range(R*C)]
 return [u(((-1)**i)*(i%9+0.125)*((i+2)%7)) for i in range(R*C)]
symbols={'mvt':['A','y-1','y-2','x1','x2'],
         'swapped':['A','s','t','b','c']}
def build(name,ports,kind,R,C,flags=''):
 roles=symbols[name]
 vals=[];bias=len(roles)>3
 specials=None
 if flags=='round':specials=[u(1e16),u(-0.),u(1.),u(-1e16),1,u(-0.5)]
 if flags=='negative-zero':specials=[u(-0.)]
 if flags=='nan':specials=[0x7ff800000000cab1,u(-0.),u(math.inf),u(-math.inf),u(0.)]
 dims=[[R,C],[C,1],[R,1]]+([[R,1],[C,1]] if bias else [])
 if flags=='wide':dims[1][1]=2;dims[2][1]=2
 if flags=='bothbad':dims[1][0]+=1;dims[2][0]+=1
 if flags=='badfirst':dims[1][0]+=1
 if flags=='badsecond':dims[2][0]+=1
 if flags=='broadcast' and bias:dims[3]=[1,R]
 if flags=='broadcast' and not bias:dims[1][1]=3
 for i,(r,c) in enumerate(dims):
  vec=seq(r,c,specials)
  if i and flags=='nan':
   other=[0xfff8000000012345,0x7ff8000000034567,u(0.),u(-0.),u(2.)]
   vec=[other[(n+i)%len(other)] for n in range(r*c)]
  if i and flags=='negative-zero' and i < 3:vec=[u(1.)]*(r*c)
  if i and flags=='round':
   vec=[u((n%4+1)*(-1.)**i) for n in range(r*c)]
  vals.append((r,c,vec))
 banks=dict(zip(roles,vals))
 extra=[]; data={}
 for n,port in enumerate(ports):
  r,c,vec=banks[port]
  shared=(flags=='alias' and n>0 and next((i for i,prev in enumerate(ports[:n]) if len(banks[prev][2])==len(vec)),None))
  if shared is not False and shared is not None:
   vec=data[ports[shared]][2];actor=str(shared);extra.extend((str(r),str(c),actor))
  else:
   actor='owned' if flags=='owned' and port=='A' else 'new'
   extra.extend((str(r),str(c),actor));extra.extend(format(x,'x') for x in vec)
  data[port]=(r,c,vec)
 if kind.startswith('bad-packet-') or kind=='overflow-shape':return kind,extra,None,False
 def matrix_product(transposed):
  rows,cols,a=data[roles[0]]
  if transposed:a=[a[i*cols+j] for j in range(cols) for i in range(rows)]; rows,cols=cols,rows
  k, width,x=data[roles[2 if transposed else 1]]
  if k!=cols:raise ValueError()
  cells=[]
  for i in range(rows):
   for j in range(width):
    total=0.0
    for h in range(k):total=total+(f(a[i*k+h])*f(x[h*width+j]))
    cells.append(u(total))
  return rows,width,cells
 def add(left,right):
  R,C,x=left;rr,cc,y=right
  def axis(a,b):
   if a==b:return a
   if a==1:return b
   if b==1:return a
   raise ValueError()
  rows=axis(R,rr);cols=axis(C,cc)
  ans=[u(f(x[(0 if R==1 else i)*C+(0 if C==1 else j)])+f(y[(0 if rr==1 else i)*cc+(0 if cc==1 else j)])) for i in range(rows) for j in range(cols)]
  return rows,cols,ans
 try:
  forward=matrix_product(False);reverse=matrix_product(True)
  if bias:
   fb=data[roles[3]];rb=data[roles[4]]
   forward=add(fb,forward) if name=='mvt' else add(forward,fb)
   reverse=add(rb,reverse)
  expect=[reverse,forward] if name in ('swapped','bicg') else [forward,reverse]
 except ValueError:expect=None
 fast=flags not in ['wide','broadcast','owned','badfirst','badsecond','bothbad'] and R>0 and C>0
 return kind,extra,expect,fast

def parse_output(text):
 records={}
 for line in text.splitlines():
  tag,label,*parts=line.split();rec=records.setdefault(label,{'output':[]})
  if tag=='status':rec['status']=tuple(map(int,parts))
  elif tag=='out':rec['output'].append((int(parts[0]),int(parts[1]),list(int(x,16) for x in parts[2:])))
  elif tag=='storage':rec['storage']=list(map(int,parts))
  else:raise ValueError(tag)
 return records
cases=[('wide-rectangle',5,10,''),('odd-tiled',7,15,''),('one-row',1,13,''),('narrow-tails',4,3,''),('order-and-sign',7,12,'round'),('ordered-nan',5,13,'nan'),('borrowed-alias',5,5,'alias'),('all-shared',1,1,'alias'),('wider-factors',4,6,'wide'),('broadcast-or-wider',4,7,'broadcast'),('empty-rows',0,3,''),('empty-columns',6,0,''),('both-empty',0,0,''),('bad-first-factor',3,5,'badfirst'),('bad-second-factor',3,5,'badsecond'),('two-bad-factors',3,4,'bothbad'),('caller-owned',4,6,'owned'),('valid-retry',4,9,'')]
cases.extend((f'width-{width}',4,width,'round') for width in range(1,18))
cases.extend((f'negative-zero-{width}',4,width,'negative-zero') for width in (1,2,4,6,7,8,9,12,13,14,15))
cases.extend([
    ('six-row-groups-ordered',12,14,'round'), ('six-row-groups-nan',12,14,'nan'),
    ('six-row-groups-signed-zero',18,14,'negative-zero'),
    ('six-row-groups-one-short',11,14,'round'),
    ('six-row-groups-odd-columns',12,15,'round'),
    ('packed-panels',40,40,'round'), ('odd-panel-remainder',42,39,'round'),
    ('exact-six-column-tail',42,38,''),('minimum-full-panel',16,17,''), ('full-and-narrow',19,35,'round'),
    ('full-and-half-panel',24,31,'negative-zero'), ('column-route',15,39,'round'),
    ('panel-ordered-nan',40,33,'nan'), ('panel-aliases',40,40,'alias'),
    ('panel-source-retry',42,38,''),
])
cases.extend([
    ('forward-fused-ordered',40,40,'round'),
    ('forward-fused-nonfinite',40,40,'nan'),
    ('forward-fused-negative-zero',40,40,'negative-zero'),
    ('forward-fused-rectangle',20,30,'round'),
    ('forward-fused-reverse-rectangle',30,20,'round'),
    ('forward-fused-layout-fallback',60,20,'round'),
    ('forward-fused-aliased-inputs',20,20,'alias'),
    ('forward-fused-bounded-retry',20,20,''),
])
cases.extend([
    ('fits-inline-limit',56,58,'round'), ('past-inline-limit',56,59,'round'),
    ('fits-inline-odd',41,69,'nan'), ('past-inline-signed-zero',57,57,'negative-zero'),
])
runtime_link = runpy.run_path(str(root/'scripts/qualify-polybench-compact-call.py'))['compact_runtime_link']
totals={}
for name in symbols:
 dst=out/name;dst.mkdir()
 src=dst/(name+'.mec')
 if name=='swapped':src.write_text("a := A<[f64]>\nforward := a ** s<[f64]> + b<[f64]>\nreverse := c<[f64]> + a' ** t<[f64]>\n(reverse, forward)\n")
 else:shutil.copy(root/'hosts/gpu/tests/fixtures/polybench'/(name+'.mec'),src)
 for form in ['original','decoded']:
  dest=dst/form;dest.mkdir()
  roles=symbols[name];r,c=5,10;shapes=[(r,c),(c,1),(r,1),(r,1),(c,1)]
  example={n:{'shape':[x,y],'values':[1.]*(x*y)} for n,(x,y) in zip(roles,shapes)}
  jwrite(dest/'inputs.json',example)
  with (dest/'emit.log').open('wb') as log:
   subprocess.run([driver,src,dest/'inputs.json','0',('emit-compact' if form=='original' else 'emit-compact-decoded')+'='+str(dest/'entry.o')],cwd=root,env=env,stdout=log,stderr=log,check=True)
  meta=json.loads((dest/'entry.metadata.json').read_text())
  route=meta.get('shared_matrix_vector_products');assert bool(route),(form,name,route)
  assert meta['output_words']==12
  assert meta["borrowed_f64_inputs"]["symbol"]=="mech_compact_borrowed_f64_inputs_v1"
  ports=[bytes.fromhex(port['name'].rsplit('-',1)[1]).decode() for port in meta['inputs']]
  assert sorted(ports)==sorted(roles)
  offsets=[p['input_offset'] for p in meta['inputs']]
  (dest/'layout.rs').write_text(f"const INPUT_WORDS:usize={meta['input_words']};\nconst INPUTS:[usize;{len(offsets)}]={offsets};\n")
  shutil.copy(w/'inputs-host.rs',dest/'main.rs');shutil.copytree(root/'hosts/gpu/src/native_artifact/compact_runtime',dest/'compact_runtime')
  with (dest/'link.log').open('wb') as log:
   subprocess.run(runtime_link(['rustc','--edition=2024','-C','opt-level=2','-C','panic=abort','-C','link-arg=entry.o','main.rs','-o','worker'],dest/'entry.o'),cwd=dest,env=env,stdout=log,stderr=log,check=True)
  spec=cases.copy()
  spec[-1:-1]=[(f'bad-packet-{i}',3,5,'') for i in range(len(ports))]
  spec[-1:-1]=[('overflow-shape',3,5,'')]
  counts={}
  for label,caps in [('system',[]),('bounded-generous',['8192','16']),('two-records',['8192','2']),('byte-denied',['24','8']),('no-payload',['0','0'])]:
   tests=[build(name,ports,kind,x,y,flags) for kind,x,y,flags in spec if flags!='owned' or not caps]
   stdin=''.join(k+' '+' '.join(items)+'\n' for k,items,*_ in tests)
   (dest/(label+'.stdin')).write_text(stdin)
   result=subprocess.run([dest/'worker',*caps],input=stdin,text=True,capture_output=True,env=env)
   (dest/(label+'.stderr')).write_text(result.stderr);assert result.returncode==0,(name,form,label,result.stderr)
   (dest/(label+'.stdout')).write_text(result.stdout);got=parse_output(result.stdout);assert len(got)==len(tests)
   borrowed=subprocess.run([dest/'worker',*caps],input=stdin,text=True,capture_output=True,
                           env={**env,'BORROWED_F64_EDGE_CALL':'1'},check=True)
   (dest/(label+'.borrowed.stdout')).write_text(borrowed.stdout)
   (dest/(label+'.borrowed.stderr')).write_text(borrowed.stderr)
   assert result.stdout==borrowed.stdout,(name,form,label,[
       key for key in got if got[key]!=parse_output(borrowed.stdout)[key]])
   base=parse_output((prior/name/form/(label+'.stdout')).read_text()) if prior else None
   ok=0;declined=0
   for key,_,expected,eligible in tests:
    obs=got[key];status=obs['status'][0]
    if base:
     assert obs['status']==base[key]['status'] and obs['output']==base[key]['output'],(name,form,label,key)
     assert obs['storage']==base[key]['storage'],(name,form,label,key,'allocation sequence changed')
    if not status:
     assert expected is not None and len(obs['output'])==len(expected)==2
     for (m,n,actual),(r,c,want) in zip(obs['output'],expected):
      assert (m,n,len(actual))==(r,c,len(want)),(key,(m,n),(r,c))
      assert all(a==b or math.isnan(f(a)) and math.isnan(f(b)) for a,b in zip(actual,want)),(name,form,label,key,actual,want)
     if eligible and not caps and prior:assert obs['storage'][0]==2,(name,form,key,obs)
     ok+=1
    else:
     assert caps or expected is None,(name,form,label,key,status,obs['status'])
     assert not obs['output'];declined+=1
   counts[label]={'valid':ok,'declined':declined,'cases':len(tests),'worker_stdout':sha(dest/(label+'.stdout'))}
  totals[name+'-'+form]={'route':route,'object':sha(dest/'entry.o'),'worker':sha(dest/'worker'),'checks':counts}
  print(name,form,counts['system'],flush=True)
jwrite(out/'qualification.json',{'driver':sha(driver),'forms':totals})
