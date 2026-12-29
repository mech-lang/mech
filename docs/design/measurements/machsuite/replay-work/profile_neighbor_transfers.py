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
 a,b,h=min([p for p in loops(pc) if p[2]['fdiv.2d'] and p[2]['fcmeq.2d']],key=lambda x:x[1]-x[0])
 assert sum(h.values())==34
 result[size]={}
 for period in [173,277]:
  cs=Counter()
  for n,i in re.findall(r'(?m)^1 (\d+) (\d+) ',(d/size/f'samples-{period}.txt').read_text()):cs[int(i)]+=int(n)
  total=hits[f'mech-{period}']['symbols']['entry']
  assert sum(cs.values())==total
  ix=range(a,b+4,4); transfer=sum(cs[k] for k in ix if pc[k][0]=='mov.d')
  assert transfer==hits[f'mech-{period}']['hot'][0]['count']
  result[size][str(period)]=dict(loop=sum(cs[k] for k in ix)/total,transfer=transfer/total,root=total)
  print(size,period,round(result[size][str(period)]['loop']*100,1),round(transfer/total*100,1))
write(d/'guard-shares.json',result)
