import gzip,hashlib,json
from pathlib import Path
p=Path(__file__).resolve().parent

def raw(file):
 b=file.read_bytes();return gzip.decompress(b) if file.suffix=='.gz' else b

def read(file):return json.loads(raw(file))

def sha(file):return hashlib.sha256(raw(file)).hexdigest()
prev=None
for arm,(scalar,pair,size,stack) in [('before',(10660,0,2716,1456)),('after',(400,5130,1088,112))]:
 a=p/arm;forms=read(a/'receipt.json')['forms']['cholesky'];r=forms['original'];d=forms['decoded'];assert sha(a/'entry.o.gz')==r['object']==d['object'];assert r['call']==d['call'];assert(r['code_bytes'],r['stack_bytes'])==(size,stack);t=read(a/'terms.json')['cholesky'];hits={n:sum(s['hits_across_two_calls'] for s in t['sites'] if s['lanes']==n)//t['warm_actual_calls'] for n in [1,2]};assert (hits[1],hits[2])==(scalar,pair) and hits[1]+hits[2]*2==t['fmul_terms_per_call']==10660;assert t['unchanged_object']==r['object'] and t['unmodified_worker']==r['worker'] and t['full_call_stdout_equal'] and t['entry_bytes_unchanged_outside_four_byte_probes'];e=read(a/'edges.json');assert e['original']==e['decoded'] and len(e['original']['rows'])==19 and e['original']['cold_private_first_updates'];assert sha(a/'edge.o.gz')==e['original']['object'];assert sha(a/'edges.stdout.gz')==e['original']['complete_stdout'];actual=(r['call'],sha(a/'call.stdout.gz'),sha(a/'edges.stdout.gz'));assert prev is None or prev==actual;prev=actual
reports=read(p/'profile/result.json');
for u,report in reports.items():
 rows=[row.split(' ',4) for row in raw(p/f'profile/hits-{u}.txt.gz').decode().splitlines()];samples=sum(int(n) for stage,n,pc,lr,name in rows if stage=='1');internal=sum(int(n) for stage,n,pc,lr,name in rows if stage=='1' and int(pc)>=0);loop=sum(int(n) for stage,n,pc,lr,name in rows if stage=='1' and 1992<=int(pc)<2000);assert (samples,internal)==(report['total_samples'],report['helper_samples']);print(f'{u} us: {100*internal/samples:.2f}% in helper, {100*loop/samples:.2f}% in off-diagonal dot-loop header.')
print('Verified 10,660 product terms per call, both forms and all 19 edge cases per form and compiler.')
