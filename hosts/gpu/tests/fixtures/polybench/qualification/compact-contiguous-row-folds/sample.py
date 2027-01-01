from pathlib import Path
import json,collections,subprocess
root=Path(__file__).resolve().parent/'baseline-profile';bind=json.loads((root/'binding.json').read_text());asm=json.loads((root/'phase-instructions.json').read_text());results={}
for us in bind['periods']:
 with (root/f'hits-{us}.txt').open('x') as fd:subprocess.run([root/'profile-worker',str(bind['calls_per_period']),str(bind['size']),str(us),str(bind['delta'] % 2**32)],stdout=fd,check=True)
 total=0;inside=collections.Counter();outside=collections.Counter()
 for l in (root/f'hits-{us}.txt').read_text().splitlines():
  st,n,pc,lr,name=l.split(' ',4);st,n,pc=map(int,(st,n,pc));
  if st!=1:continue
  total+=n
  if pc>=0:inside[pc]+=n
  else:outside[name]+=n
 results[us]=dict(total_samples=total,helper_samples=sum(inside.values()),percent_phase=100*sum(inside.values())/total,hot=[[p,n,asm[p//4][2:]] for p,n in inside.most_common(50)],outside=outside.most_common(15))
(root/'result.json').write_text(json.dumps(results,indent=2)+'\n');print({k:(v['percent_phase'],v['hot'][:3]) for k,v in results.items()})
