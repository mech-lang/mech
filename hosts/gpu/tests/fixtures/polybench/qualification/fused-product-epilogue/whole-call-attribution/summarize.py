from pathlib import Path
import statistics as st,random,json,sys,hashlib,math,re,subprocess,collections
d=Path(__file__).resolve().parent
rows=[json.loads(s) for s in (d/'observations.jsonl').read_text().splitlines()]
p=json.loads((d/'plan.json').read_text());rng=random.Random(p['seed']+9)
s=collections.defaultdict(lambda:[None]*24);clocks=[]
for r in rows:
 if 'block'in r:
    i=r['block'];k=r['actor'];s[k][i]=r['ns']
    if r['stages']:
        for stage,n in zip(('setup','entry','release'),r['stages'][0]):
            s[k+'/'+stage][i]=n
            s[k+'/'+stage+'_share'][i]=n/r['ns']
 if 'warm_block'in r:
    for k,v in r['modes'].items():s['batch/'+r['arm']+'/'+k][r['warm_block']]=v/r['count']
 if 'calibration'in r:
    for k,hist in r['histograms'].items():
        values=[int(ns) for ns,n in hist.items() for _ in range(n)]
        clocks.append({'when':r['calibration'],'clock':k,'median_ns':st.median(values),'fraction_zero':values.count(0)/len(values),'minimum_positive_ns':min(v for v in values if v>0)})
assert all(all(v is not None for v in a) for a in s.values())
def calc(idx):
 m={k:st.median(v[i] for i in idx) for k,v in s.items()}
 out={}
 for key in ['old','new','direct','old-split','new-split']:
    out[key+'/c']=m[key]/m['c']
 for arm in ('old','new'):
    for stage in ('setup','entry','release'):
        key=arm+'-split/'+stage
        out[key+'/c']=m[key]/m['c']
        out[key+'/share']=m[key+'_share']
    out[arm+'/instrumentation_factor']=m[arm+'-split']/m[arm]
 for key in ('','-split','-split/entry'):
    out['previous/new'+key]=m['old'+key]/m['new'+key]
 out['new-split/entry_vs_direct']=m['new-split/entry']/m['direct']
 out['new-split/entry_minus_direct_over_C']=(m['new-split/entry']-m['direct'])/m['c']
 out['batch/old_system_vs_new_system']=m['batch/old/system']/m['batch/new/system']
 for mode in ('system','bounded','direct'):
    out['batch/new_'+mode+'_vs_c']=m['batch/new/'+mode]/m['batch/new/c']
 out['batch/old_system_vs_c']=m['batch/old/system']/m['batch/new/c']
 for a,b in [('bounded','direct'),('system','direct'),('system','bounded')]:
    out['batch/new_'+a+'_vs_'+b]=m['batch/new/'+a]/m['batch/new/'+b]
 return out
base=calc(range(24));dist=collections.defaultdict(list)
for _ in range(10000):
 idx=[start+rng.randrange(6) for start in range(0,24,6) for _ in range(6)]
 for k,v in calc(idx).items():dist[k].append(v)
result={'metrics':{k:{'median':v,'CI95':[sorted(dist[k])[250],sorted(dist[k])[9749]]} for k,v in base.items()},'clocks':clocks,'physical_receipts':{'previous':{},'candidate':{}},'sha256_observations':hashlib.sha256((d/'observations.jsonl').read_bytes()).hexdigest(),'sha256_plan':hashlib.sha256((d/'plan.json').read_bytes()).hexdigest()}
M=d.parent/'automatic-product-epilogues/measurement/uniform'
for arm in ('previous','candidate'):
 q=json.loads((M/('gemm-'+arm)/'qualification.json').read_text())['forms']['original']['probe']['whole']['actual']
 result['physical_receipts'][arm]={k:q[k] for k in ('logical','system_allocations','system_bytes')}
def kernel(binary):
 a=subprocess.check_output(['otool','-tvV',binary],text=True)
 m=re.search(r'^_kernel_gemm:\n(.+?)(?=^\S+:\n)',a,re.M|re.S);lines=m[1].splitlines()
 addr=int(lines[0].split()[0],16);n=int(lines[-1].split()[0],16)-addr+4
 layout=subprocess.check_output(['otool','-l',binary],text=True);z=re.search(r'sectname __text\s+segname __TEXT\s+addr (\S+)\s+size (\S+)\s+offset (\d+)',layout)
 off=int(z[3])+addr-int(z[1],0)
 return {'n':n,'sha256':hashlib.sha256(Path(binary).read_bytes()[off:off+n]).hexdigest()}
result['warm_c_kernel']=kernel(d/'candidate-batch/worker');result['cold_c_kernel']=kernel(d.parent/'automatic-matrix-storage/gemm-control/qualified/strict-complete')
assert result['warm_c_kernel']==result['cold_c_kernel']
(d/'result.json').write_text(json.dumps(result,indent=2)+'\n')
for k,o in result['metrics'].items(): print(k,*(round(x,3) for x in (o['median'],*o['CI95'])))
print(result['physical_receipts'],result['clocks'])
