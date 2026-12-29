"""Attribute samples to instructions uniquely reachable through a guarded fallback."""
import re,sys
from collections import Counter
from pathlib import Path
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble
from recover_workers import read,write
from census_origin_transitions import path
def target(args):
 q = re.search(r'\+0x([0-9a-f]+)>',args)
 return int(q[1],16) if q else None
def reach(code,start,blocked):
 seen=set(); work=[start]
 while work:
  p=work.pop()
  if p in seen or p in blocked or p not in code:continue
  seen.add(p)
  op,operands=code[p]
  if op in ('b','cbnz','cbz','tbnz','tbz') or op.startswith('b.'):
   dst=target(operands)
   if dst is not None:work.append(dst)
  if not (op.startswith('ret') or op in ('b','br','brk')):work.append(p+4)
 return seen
s=sys.argv[1]
d=Path(s+'-md-grid-profile')
out={}
for size in ('small','stock','large'):
 pc=decode(disassemble(d/size/'entry.o'))
 region={};branches=[]
 for w in [1,2]:
  a,b,h=min([p for p in loops(pc) if p[2]['fdiv.2d']==w and p[2]['fcmeq.2d']==w and p[2]['fadd.2d']==5*w],key=lambda x:x[1]-x[0])
  region['uniform'+str(2*w)]=set(range(a,b+4,4))
  [(q,dst)]=[(p,target(pc[p][1])) for p in range(a,b,4) if pc[p][0] in ('cbz','cbnz','tbz','tbnz')]
  assert pc[q][0]=='cbnz'
  branches.append((q,dst))
  normal=reach(pc,q+4,{a})
  mixed=reach(pc,dst,{a})
  cold=mixed-normal
  assert len([i for i in cold if pc[i][0]=='fdiv'])==2*w
  region['mixed'+str(2*w)]=cold
 region['continued4']=set(path(pc)['steps'])
 assert sum(map(len,region.values()))==len(set.union(*region.values()))
 assert not set.union(*region.values()).intersection(read(d/'timed-word-audit.json')[size]['mech'].get('different_offsets',[]))
 by_hz={}
 for hz in [173,277]:
  samples=Counter()
  for n,i in re.findall(r'(?m)^1 (\d+) (\d+) ',(d/size/f'samples-{hz}.txt').read_text()):samples[int(i)]+=int(n)
  total=read(d/'results.json')[size]['samples']['mech-'+str(hz)]['symbols']['entry']
  assert total==sum(samples.values())
  shares={key:sum(samples[p] for p in group)/total for key,group in region.items()}
  unclassified={k:v for k,v in samples.items() if k not in set.union(*region.values())}
  by_hz[hz]=dict(total=total,shares=shares,other_hot=[(hex(p),pc[p],v)for p,v in Counter(unclassified).most_common(12)])
  print(size,hz,{k:round(100*v,1)for k,v in shares.items()},by_hz[hz]['other_hot'][:1])
 out[size]=dict(census=by_hz,sites={k:sorted(v) for k,v in region.items()})
write(d/'active-costs.json',out)
