from pathlib import Path
from attribute_window import decode,loops
from recover_workers import read,write,digest
from collections import Counter
from itertools import product
import re
root=Path("decisive-origin-pairs-md-grid-profile")
out={}
for size in ('small','stock','large'):
 k='md-grid/'+size
 obj=root/size/'entry.o'
 assert digest(obj)==digest(Path('decisive-origin-pairs-qualified',k,'original/entry.o'))
 fact=read(Path('decisive-origin-pairs-proof/emitted.json'))[k]
 assert digest(obj)==fact['objects']['B']
 code=decode(Path('decisive-origin-pairs-proof/md-grid-'+size+'-B.asm').read_text())
 spans=[(a,b) for a,b,c in loops(code) if c['msub'] and c['madd'] and b-a<300]
 assert len(spans)==3 and len(set(a for a,b in spans))==1
 lo,hi=max(spans)
 assert not set(range(lo,hi+4,4)).intersection(read(root/'timed-word-audit.json')[size]['mech'].get('different_offsets',[]))
 entry=read(root/'results.json')[size]['samples']
 samples={}
 for hz in (173,277):
  counts=Counter()
  for count,pc in re.findall(r'(?m)^1 (\d+) (\d+) ',(root/size/f'samples-{hz}.txt').read_text()):
   counts[int(pc)]+=int(count)
  total=entry['mech-'+str(hz)]['symbols']['entry']
  assert total==sum(counts.values())
  samples[hz]=dict(total=total,records=sum(counts[p] for p in range(lo,hi+4,4)))
 fixture=Path('cases',k,'typed-inputs.json')
 assert digest(fixture)==fact['schedule']['fixture']
 data=read(fixture)
 counts=data['counts']['values']
 n=round(len(counts)**(1/3))
 assert n**3==len(counts)
 grid=dict(zip(product(range(n),repeat=3),counts,strict=True))
 assert min(counts)>0
 reads=Counter()
 for k0,items in grid.items():
  reads.update(product(*(range(max(0,v-1),min(n,v+2)) for v in k0)))
 out[size]=dict(samples=samples,record_loop=[lo,hi],sha=digest(obj),schedule_count_accesses=sum(reads.values()),distinct_counts=len(reads),nonempty_counts=sum(v>0 for v in counts))
 print(size,sum(reads.values()),len(reads),[round(100*r['records']/r['total'],1) for r in samples.values()])
write(root/'clipped-record-costs.json',out)
