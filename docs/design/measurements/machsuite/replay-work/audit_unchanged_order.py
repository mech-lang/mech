from pathlib import Path
import json, sys
from statistics import median
from recover_workers import digest,read,write
s=sys.argv[1];p=Path(s+'-matched');plan=read(p/'plan.json');out={}
for lane in ('whole','entry'):
 k='spmv/stock';acts=plan['actors'][lane][k]
 assert acts['A']['binary_sha256']==acts['B']['binary_sha256']
 for v in acts.values():assert digest(Path(v['path'])/v['binary'])==v['binary_sha256']
 obs=[v for v in map(json.loads,open(p/'observations.jsonl')) if v['case']==k and v['lane']==lane]
 def ratios(obs):
  a,b,c=[median(z['time_ns'][r] for z in obs) for r in 'ABC']
  return dict(n=len(obs),previous=a/c,candidate=b/c,speedup=a/b)
 groups={o:ratios([x for x in obs if ''.join(x['order'])==o]) for o in sorted(set(''.join(x['order']) for x in obs))}
 assert len(groups)==6 and all(r['n']==8 for r in groups.values())
 orders=[ratios([x for x in obs if (list(x['order']).index('A')<list(x['order']).index('B'))==f]) for f in [True,False]]
 out[lane]=dict(digest=acts['A']['binary_sha256'],all=ratios(obs),orders=groups,previous_first=orders[0],candidate_first=orders[1],quarters=[ratios(obs[i:i+12]) for i in range(0,48,12)],wins=sum(r['time_ns']['A']>r['time_ns']['B'] for r in obs))
 print(lane,out[lane]['all'],out[lane]['wins'],[round(x['speedup'],3) for x in groups.values()])
write(Path(s+'-order.json'),out)
