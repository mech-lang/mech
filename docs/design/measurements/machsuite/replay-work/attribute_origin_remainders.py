"""Attribute single-origin rows in the measured compiler. Preserve the distinction between a sampled PC and total runtime."""
import re,sys
from collections import Counter
from pathlib import Path
from attribute_window import decode,loops
from audit_shared_right_lane_products import disassemble
from recover_workers import read,write
s=sys.argv[1]
d=Path(s+'-md-grid-profile')
out={}
for size in ('small','stock','large'):
 code=decode(disassemble(d/size/'entry.o'))
 regions=loops(code)
 a,b,h=min((r for r in regions if r[2]['fdiv.2d']==1 and r[2]['fdiv']==1 and r[2]['uzp1.2d']),key=lambda r:r[1]-r[0])
 other=[(lo,hi) for lo,hi,h in regions if h['fdiv.2d'] and hi-lo<300 and not h['uzp1.2d']]
 assert len(other)==2
 selected=set(range(a,b+4,4))
 assert not selected.intersection(read(d/'timed-word-audit.json')[size]['mech'].get('different_offsets',[]))
 shares={}
 for hz in [173,277]:
  samples=Counter()
  for n,i in re.findall(r'(?m)^1 (\d+) (\d+) ',(d/size/f'samples-{hz}.txt').read_text()):samples[int(i)]+=int(n)
  total=read(d/'results.json')[size]['samples'][f'mech-{hz}']['symbols']['entry']
  assert total==sum(samples.values())
  shares[hz]=dict(single=sum(samples[pc] for pc in selected)/total,groups=sum(sum(samples[i] for i in range(lo,hi+4,4)) for lo,hi in other)/total)
 out[size]=dict(single=[a,b],groups=other,shares=shares)
 print(size,[(round(v['single']*100,1),round(v['groups']*100,1)) for v in shares.values()])
write(d/'remainder-shares.json',out)
