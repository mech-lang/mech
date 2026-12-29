"""Match admission of the counted grid table and cursor streams to their containing loop."""
from pathlib import Path
import re
from collections import Counter
from recover_workers import read,write,digest
from attribute_window import decode,loops
def inspect(code,case):
 p=Path('cases',case,'typed-inputs.json')
 data=read(p)
 counts=data['counts']['values']
 n=len(data['xs']['values'])
 assert n==len(data['ys']['values'])==len(data['zs']['values'])
 width=n//len(counts)
 assert width*len(counts)==n and all(0<=items<=width for items in counts)
 big=n-width
 def compares(p,k):
  op,args=code[p]
  return op=='cmp' and args.split(', ')[1].split()[0] in ('#'+hex(k),'#'+str(k))
 h=[(l,h) for l,h,c in loops(code) if compares(l,n) and c['fdiv.2d']>=3]
 assert len(h)==2 and len(set(l for l,z in h))==1,h
 outer,back=max(h)
 limits=[k for k,(op,args) in code.items() if op=='mov' and '#0xfffffffffffffff ' in args]
 [admit]=[k for k in code if compares(k,big) and k<back]
 begin=[k for k in limits if k<admit][-4:][0]
 inside=outer<=begin<admit<=back
 if inside:
  assert all(not op.startswith(('b.','cb','tb','bl')) and op!='b' for p,(op,args) in code.items() if begin<=p<=admit)
  assert sum(1 for p in limits if outer<p<admit)==4
 return dict(start=begin,end=admit,origin_loop=[outer,back],active_origins=sum(counts),limit_sites=limits,
             proof_visits=sum(counts) if inside else 1,proof_in_origin_loop=inside,fixture=digest(p))
if __name__=='__main__':
 s='decisive-origin-pairs'
 root=Path(s+'-md-grid-profile')
 profile=read(root/'results.json')
 facts={}
 for size in ('small','stock','large'):
  k='md-grid/'+size
  assert digest(root/size/'entry.o')==digest(Path(s+'-qualified',k,'original/entry.o'))
  code=decode(Path(s+'-proof/md-grid-'+size+'-B.asm').read_text())
  row=inspect(code,k)
  assert row['proof_in_origin_loop']
  assert not set(range(row['start'],row['end']+4,4)).intersection(read(root/'timed-word-audit.json')[size]['mech'].get('different_offsets',[]))
  row['width_instructions']=(row['end']-row['start'])//4+1
  row['samples']={}
  for period in (173,277):
   hits=Counter()
   for count,pc in re.findall(r'(?m)^1 (\d+) (\d+) ',(root/size/f'samples-{period}.txt').read_text()):
    hits[int(pc)]+=int(count)
   total=profile[size]['samples']['mech-'+str(period)]['symbols']['entry']
   assert total==sum(hits.values())
   row['samples'][period]=sum(hits[p] for p in range(row['start'],row['end']+4,4))/total
  facts[k]=row
  print(k,row['width_instructions'],row['active_origins'],[round(v*100,2)for v in row['samples'].values()])
 write(root/'admission.json',facts)
