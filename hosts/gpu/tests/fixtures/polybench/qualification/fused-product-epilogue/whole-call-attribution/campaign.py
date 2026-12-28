from pathlib import Path
import sys,hashlib,random,json,subprocess,itertools,os,struct,ast
D=Path(__file__).resolve().parent
M=D.parent/'automatic-product-epilogues/measurement/uniform'
C=D.parent/'automatic-matrix-storage/gemm-control/qualified'
phase=sys.argv[1]
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def save(p,v):
 with p.open('x') as f:f.write(json.dumps(v,indent=2,allow_nan=False)+'\n')
rows={'old':(M/'gemm-previous/original/score','whole'),'new':(M/'gemm-candidate/original/score','whole'),'old-split':(D/'previous-split/worker','whole'),'new-split':(D/'candidate-split/worker','whole'),'direct':(M/'gemm-candidate/original/score-raw','raw'),'c':(C/'strict-complete','whole')}
h={}
for k in rows:
 if k=='c': h[k]=json.loads((C/'qualification.json').read_text())['calls']['actual']['liveout_sha256']
 else:h[k]=json.loads((M/('gemm-previous' if k.startswith('old') else 'gemm-candidate')/'qualification.json').read_text())['forms']['original']['actors']['raw' if k=='direct' else 'whole']['actual']['liveout_sha256']
def shuffled(seq,rng):
 s=list(seq);rng.shuffle(s);return s
def schedule(roles,epochs,rng):
 result=[]
 for _ in range(epochs):
    order=shuffled(roles,rng)
    for offset in shuffled(range(len(order)),rng):result.append(order[offset:]+order[:offset])
 return result
seed=int.from_bytes(hashlib.sha256(b'gemm-split-complete-partition/v1/uniform').digest()[:8],'big');rng=random.Random(seed)
cold=schedule(list(rows),4,rng)
# All permutations of the four warm new modes; each sees every order once in the same allocation.
hot_order=shuffled(itertools.permutations(['system','bounded','direct','c']),rng)
hot_actor=schedule(['old','new'],12,rng)
pin={'previous':digest(M/'gemm-previous/original/entry.o'),'candidate':digest(M/'gemm-candidate/original/entry.o'),'cold':{k:digest(v[0]) for k,v in rows.items()},'batch':{k:digest(D/(k+'-batch/worker')) for k in ('previous','candidate')},'oracle':h,'bridge':digest(D/'bridge.o'),'scripts':{n:digest(D/n) for n in ('prepare.py','campaign.py','batch.rs','bridge.c')}}
plan={'case':'gemm optimization only','diagnostic_only':True,'freeze':pin,'seed':seed,'cold_roles':cold,'warm_new_order':hot_order,'warm_arms':hot_actor,'cache_bytes':32770*1024,'warm_batch_n':128,'calibration':{'adjacent_clock_pairs':4096,'times':['before','after']},'cold_estimands':'median stage / control C median and stage share of split whole; unchanged actors measure split-timer perturbation. Quantized medians are upper-scale only; no timing overhead subtraction.','warm_estimands':'Per-call medians over 128 warm calls, one clock pair per batch. One untimed full batch per actor/order; no cache flush. Bounded, direct and C use same 128 destinations in each candidate process, each begins with C input. C consumes C in place; Mech uses original input. System actors allocate/release outputs per call, sampled live-out checks common; direct and bounded have 64000 cells verified outside each batch. Workspace path includes construction, release and cleanup.','uncertainty':'10000 joint block bootstrap draws within six-block strata; separate cold and warm summaries. No holdout.'}
if phase=='plan':
 save(D/'plan.json',plan);sys.exit()
assert json.loads((D/'plan.json').read_text())==json.loads(json.dumps(plan))
env={k:v for k,v in os.environ.items() if not k.startswith(('MECH_','LD_','DYLD_'))}
def child(exe,*args):
 p=subprocess.run([exe,*args],env=env,capture_output=True,timeout=75)
 if p.returncode:raise RuntimeError([str(exe),args,p.stderr.decode()[-1500:]])
 return p.stdout
with (D/'observations.jsonl').open('x') as stream:
 def emit(row): stream.write(json.dumps(row,separators=(',',':'))+'\n');stream.flush()
 def cal():
    s=child(D/'candidate-batch/worker','batch','clock')
    return {l.split(' ',2)[1]:ast.literal_eval(l.split(' ',2)[2]) for l in s.decode().splitlines()}
 emit({'calibration':'before','histograms':cal()})
 for block,roles in enumerate(cold):
    for role in roles:
        stdout=child(*rows[role]);data=stdout.decode().splitlines()
        # Both warm and actual must match the frozen arm's entire validated output.
        hashes=dict()
        for line in data:
            if line.startswith('call '):
                _,label,status,origin=line.split();assert (status,origin)==('0','0');hashes[label]=hashlib.sha256()
            if line.startswith('word '):hashes[label].update(bytes.fromhex(line[5:]))
        assert set(hashes)=={'warm','actual'} and all(v.hexdigest()==h[role] for v in hashes.values())
        assert len([line for line in data if line.startswith('word ')])==1000
        val,=[int(round(float(line.split()[1])*1e9)) for line in data if line.startswith('sample ')]
        stage=[list(map(int,line.split()[1:])) for line in data if line.startswith('stages ')]
        assert (len(stage)==1)==role.endswith('split') and val>0
        if stage:assert sum(stage[0])==val
        emit({'block':block,'actor':role,'ns':val,'stages':stage,'outputs':h[role],'stdout':hashlib.sha256(stdout).hexdigest()})
 for block,arms in enumerate(hot_actor):
    for arm in arms:
        modes=hot_order[block] if arm=='new' else ['system'];worker=D/(('candidate' if arm=='new' else 'previous')+'-batch/worker')
        stdout=child(worker,'batch',','.join(modes));lines=[l.split() for l in stdout.decode().splitlines() if l.startswith('batch ')]
        assert [s[1] for s in lines]==list(modes) and all(int(s[2])==128 and int(s[3])>0 for s in lines)
        emit({'warm_block':block,'arm':arm,'modes':{s[1]:int(s[3]) for s in lines},'count':128,'stdout':hashlib.sha256(stdout).hexdigest()})
 emit({'calibration':'after','histograms':cal()})
