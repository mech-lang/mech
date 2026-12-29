from pathlib import Path
from collections import Counter
from recover_workers import read,write,digest
import sys
s=sys.argv[1]
folder=Path(s+'-unused')
cases=read(folder/'results.json')
summary={}
for case,num in cases.items():
 path=folder/case
 a,b=[path/k/'probe.stdout' for k in ('before','after')]
 assert digest(a)==digest(b) and num==95
 tests=[z.split() for z in a.read_text().splitlines() if z.startswith('case ')]
 assert len(tests)==num
 shape=Counter()
 for i,row in enumerate(tests):
  if row[1]!='reached':continue
  who='empty' if row[2]=='None' else 'first' if row[2]=='Some(0)' else 'last'
  status,origin=map(int,row[5:7])
  shape[who,'ok' if status==0 else 'blocked']+=1
  assert tests[i+1][1:4]==['stock','0','0']
  if status:assert origin>0
 assert shape['empty','ok']==12 and shape['first','blocked']>0 and shape['last','blocked']>0
 summary[case]=dict(outcome_sha256=digest(a),counts={k+'/'+v:t for (k,v),t in shape.items()})
 print(case,summary[case]['counts'])
write(Path(s+'-proof/unused-results.json'),summary)
