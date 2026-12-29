from pathlib import Path
import sys
from recover_workers import digest,read,write
items=read(Path('invariant-edges-proof/emitted.json'))
out={}
for stem,role,field in [('consecutive-origins','A','baseline'),('invariant-edges','B','candidate')]:
 f=Path(stem+'-window-profile')
 for k,v in read(f/'results.json').items():
  assert v['meta']['sha']==items[k]['objects'][role]
  row=items[k]
  zones={'scan':row[field],'row':row['arithmetic'][role]}
  for hz in (173,277):
   data=v['results']['mech-'+str(hz)]
   samples=data['leaf_samples']
   total=sum(data['symbols'].values())
   def hit(r):return sum(v for off,v in samples.items() if r['first']<=int(off)<=r['last'])
   counts={key:round(100*hit(z)/total,1) for key,z in zones.items()}
   counts['outside_leaf']=round(100*(1-sum(samples.values())/total),1)
   counts['hottest']=sorted(samples.items(),key=lambda i:-i[1])[:5]
   counts['total']=total
   out[k+'/'+role+'/'+str(hz)]=counts
   print(k,role,hz,counts['scan'],counts['row'],counts['outside_leaf'],counts['hottest'][0])
write(Path('invariant-edges-profile-zones.json'),out)
