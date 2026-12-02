from collections import Counter
from pathlib import Path
import gzip,hashlib,json
root=Path(__file__).resolve().parent

def read(p):return json.loads(p.read_bytes())
for arm,terms in [('before',25088),('after',12992)]:
 proof=read(root/arm/'terms.json');results=read(root/arm/'receipt.json')['forms']
 for case in ['correlation','covariance']:
  rec=proof[case];assert rec['full_call_stdout_equal'] and rec['entry_bytes_unchanged_outside_four_byte_probes'];assert rec['warm_actual_calls']==2
  assert sum(s['lanes']*s['hits_across_two_calls'] for s in rec['sites'])==2*terms==rec['fmul_terms_total']
  forms=results[case];assert forms['original']['object']==forms['decoded']['object']==hashlib.sha256(gzip.decompress((root/arm/case/'entry.o.gz').read_bytes())).hexdigest()==rec['unchanged_object'];base=read(root/'before'/'receipt.json')['forms'][case]['original']['status'];assert base==forms['original']['status']==forms['decoded']['status']
profile=read(root/'profile'/'result.json');extra=read(root/'profile'/'correlation-product-header.json');extra_offset=10496
for case,result in profile.items():
 spans=json.loads(gzip.decompress((root/'before'/case/'machine-source-ranges.json.gz').read_bytes()));tagged={i for r in spans if r['site']==result['product_site'] for i in range(r['start'],r['end'],4)}
 for us in [127,223]:
  sample=Counter()
  for row in gzip.decompress((root/'profile'/case/f'hits-{us}.txt.gz').read_bytes()).decode().splitlines():
   stage,n,pc,_,_=row.split(' ',4)
   if int(stage)==1:sample[int(pc)]+=int(n)
  count=sum(sample[k] for k in tagged);expected=result['periods'][str(us)];assert count==expected['product'] and sum(sample.values())==expected['sample_count']
  if case=='correlation':
   assert extra_offset not in tagged;count+=sample[extra_offset];assert count==next(r['total_lower_bound'] for r in extra['periods'] if int(r['period'])==us)
  print(case,us,round(100*count/sum(sample.values()),3))
print('Verified both arms and both source forms, four instruction-count reports, and four warm profile histograms.')
