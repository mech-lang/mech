from pathlib import Path
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble
from recover_workers import read,write
from collections import Counter
import re,sys
d=Path(sys.argv[1]+'-md-grid-profile')
result={}
for size in ('small','stock','large'):
 pc=decode(disassemble(d/size/'entry.o')); hits=read(d/'results.json')[size]['samples']
 spans=loops(pc)
 result[size]={}
 for period in [173,277]:
  cs=Counter()
  for n,i in re.findall(r'(?m)^1 (\d+) (\d+) ',(d/size/f'samples-{period}.txt').read_text()):cs[int(i)]+=int(n)
  total=hits[f'mech-{period}']['symbols']['entry']
  assert sum(cs.values())==total
  measured={}
  for width in [1,2]:
   a,b,h=min([p for p in spans if p[2]['fdiv.2d']==width and p[2]['fcmeq.2d']==width and p[2]['fadd.2d']==5*width],key=lambda x:x[1]-x[0])
   assert h['fmul.2d']==11*width and h['fsub.2d']==4*width
   ix=range(a,b+4,4)
   measured['group_'+str(width*2)]=dict(loop=sum(cs[k] for k in ix)/total,transfer=sum(cs[k] for k in ix if pc[k][0]=='mov.d')/total,stack=sum(cs[k] for k in ix if '[sp' in pc[k][1])/total)
  result[size][str(period)]=dict(census=measured,root=total,hot=[(hex(k),pc[k],c) for k,c in cs.most_common(9)])
  print(size,period,[[round(100*v,1) for v in obj.values()] for obj in measured.values()],result[size][str(period)]['hot'][:1])
write(d/'paired-shares.json',result)
