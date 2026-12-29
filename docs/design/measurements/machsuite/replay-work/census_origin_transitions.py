"""Count only outgoing transitions from a known ordinary four-lane body to another admitted range."""
from collections import Counter
from itertools import product
from pathlib import Path
import re,sys
from recover_workers import digest,read,write
from attribute_window import decode,loops

def fixture(case):
 f=Path("cases",case,"typed-inputs.json")
 ref=read(Path('consecutive-origins-overlap-census.json'))[case]
 assert digest(f)==ref["fixture"]
 d=read(f)
 xs=d["xs"]["values"];counts=d["counts"]["values"]
 n=round(len(counts)**(1/3));r=len(xs)//len(counts)
 assert n**3==len(counts) and r*len(counts)==len(xs) and max(counts)<=r
 grid={key:range(i*r,i*r+count) for i,(key,count) in enumerate(zip(product(range(n),repeat=3),counts,strict=True))}
 c=Counter()
 for xyz,g in grid.items():
  near=[grid[h] for h in product(*(range(max(0,v-1),min(n,v+2)) for v in xyz)) if grid[h]]
  assert len(near)>1
  for i in range(0,len(g),4):
   if len(g)-i<3: continue
   last=min(i+3,len(g)-1)
   lanes=[g[i],g[i+1],g[last-1],g[last]]
   c['groups']+=1
   for j,block in enumerate(near):
    c['ranges']+=1
    for m in block:
     if not any(xs[t]==xs[m] for t in lanes):
      c['unmixed']+=1
      if m==block[-1] and j!=len(near)-1:c['common_continuations']+=1
 assert c['unmixed']==ref['after']['unmixed_4']
 assert c['groups']==ref['after']['groups_4']+ref['after']['groups_3']
 return c

def path(pc):
 a,b,h=min([p for p in loops(pc) if p[2]['fdiv.2d']==2 and p[2]['fcmeq.2d']==2 and p[2]['fadd.2d']==10],key=lambda x:x[1]-x[0])
 assert pc[b][0] in ('b.lo','b.ne','b.cc')
 pos=b+4;steps=[]
 while pos!=a:
  op,args=pc[pos]
  assert len(steps)<60 and pos not in steps,(hex(pos),op,args,steps)
  steps.append(pos)
  if op in ('b','b.ne','b.lo','b.cc','cbnz'):
   pos=int(re.search(r'\+0x([0-9a-f]+)>',args)[1],16)
  else:
   assert not op.startswith(('b.', 'cb','tb')) or op in ('b.eq','cbz','b.hs'),(op,args)
   pos+=4
 assert sum(pc[p][0] in ['b.eq','b.ne','b.lo','b.hs','cbnz','cbz'] for p in steps)==1
 hist=Counter(pc[p][0] for p in steps)
 stack=[(op,args) for p in steps for op,args in [pc[p]] if '[sp' in args and args.startswith('q')]
 assert all(op in ('ldr','str') for op,args in stack),stack
 reads=sum(op=='ldr' for op,args in stack);writes=len(stack)-reads
 return {'steps':steps,'instructions':len(steps),'ops':hist,'stack_reads':reads,'stack_writes':writes,'vector_stack_bytes':16*len(stack)}

if __name__=='__main__':
 base=sys.argv[1]
 out={}
 for size in ['small','stock','large']:
  case='md-grid/'+size; counts=fixture(case); out[case]={'events':counts}
  for role in 'AB':
   pc=decode(Path(base+'-proof','md-grid-'+size+'-'+role+'.asm').read_text());trace=path(pc)
   trace['total_stack_traffic']=trace['vector_stack_bytes']*counts['common_continuations']
   out[case][role]=trace
   print(size,role,counts['common_continuations'],trace['instructions'],trace['stack_reads'],trace['stack_writes'],trace['total_stack_traffic'])
 write(Path(base+'-proof/transition-census.json'),out)
