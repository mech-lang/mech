from pathlib import Path
from recover_workers import read,write
stem='carried-window-rows'
proof=read(Path('paired-window-rows-proof/emitted.json'))
out={}
for case,v in read(Path(stem+'-window-profile/results.json')).items():
 row=proof[case]
 assert v['meta']['sha']==row['objects']['A']
 zones={'scan':row['baseline'],'row':row['arithmetic']['A']}
 for hz in (173,277):
  data=v['results']['mech-'+str(hz)]
  samples=data['leaf_samples']
  total=sum(data['symbols'].values())
  def hit(r):return sum(v for off,v in samples.items() if r['first']<=int(off)<=r['last'])
  counts={key:round(100*hit(z)/total,1) for key,z in zones.items()}
  counts['outside_leaf']=round(100*(1-sum(samples.values())/total),1)
  counts['hottest']=sorted(samples.items(),key=lambda i:-i[1])[:6]
  counts['total']=total
  out[case+'/'+str(hz)]=counts
  print(case,hz,counts['scan'],counts['row'],counts['outside_leaf'],total,[hex(int(k)) for k,val in counts['hottest']])
write(Path(stem+'-window-profile/zones.json'),out)
