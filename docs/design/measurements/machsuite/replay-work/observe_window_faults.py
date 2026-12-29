"""Attribute hardware faults in standalone relinked entries. Never used for a score."""
from pathlib import Path
import sys,subprocess,re,shutil,json
from random import Random
from collections import Counter
from statistics import median
from check_sparse_placement import worker
from verify_window_masks import checked_leaf
from recover_workers import digest,read,write,outputs,expected
s,b=sys.argv[1:]
out=Path(s+'-fault-diagnostic')
out.mkdir()
facts=read(Path(s+'-proof/emitted.json'))
instrument=r"""
unsafe extern "C" {
    static mach_task_self_: u32;
    fn task_info(task: u32, flavor: i32, result: *mut i32, count:*mut u32)->i32;
}
fn fault_counts()->[i32;8] {
    let mut info = [0i32;8];
    let mut count=8;
    assert_eq!(unsafe { task_info(mach_task_self_, 2, info.as_mut_ptr(), &mut count) },0);
    assert_eq!(count,8);
    info
}
"""
actors={}
for case,fact in facts.items():
 for role,stem in zip('AB',(b,s)):
  src=Path(stem+'-qualified',case,'original')
  tmp=out/case/role
  tmp.mkdir(parents=True)
  for p in ['entry.o','packets.rs','entry-link.json']:shutil.copy2(src/p,tmp/p)
  shutil.copytree(src/'compact_runtime',tmp/'compact_runtime')
  code=(src/'entry.rs').read_text()
  assert code.count('let start = timed.then(Instant::now);')==1
  code=code.replace('let start = timed.then(Instant::now);','let start_counts = fault_counts(); let start = timed.then(Instant::now);')
  marker='    println!("call {label}'
  assert code.count(marker)==1
  code=code.replace(marker,'''    let end_counts = fault_counts();
    eprintln!("events {label} {} {} {} {} {} {}",output[0], end_counts[0]-start_counts[0], end_counts[1]-start_counts[1], end_counts[2]-start_counts[2],end_counts[6]-start_counts[6],end_counts[7]-start_counts[7]);
'''+marker)
  (tmp/'entry.rs').write_text(code+'\n'+instrument)
  actor=worker(tmp,role,'entry',0x2e00,out/case/'relink',expected(case),fact['objects'][role])
  checked_leaf(Path(actor['path'])/actor['binary'],fact,role)
  actors[case+'/'+role]=actor
 assert actors[case+'/A']['entry_address']==actors[case+'/B']['entry_address']
rng=Random(511044)
orders={case:rng.sample(['AB','BA']*24,k=48)for case in facts}
schedule=[(i,k,orders[k][i]) for i in range(48) for k in rng.sample(list(facts),len(facts))]
write(out/'plan.json',dict(actors=actors,schedule=schedule))
rows=[]
with (out/'observations.jsonl').open('x') as log:
 for block,case,order in schedule:
  for role in order:
   a=actors[case+'/'+role]
   p=subprocess.run(['./'+a['binary'],'sample'],cwd=a['path'],check=True,text=True,capture_output=True)
   x,t=outputs(p.stdout.splitlines(),expected(case),timed=True)
   assert x==a['output_sha256']
   d={k:list(map(int,z.split())) for k,z in re.findall('^events (warm|actual) (.*)$',p.stderr,re.M)}
   assert all(len(d[k])==6 for k in ['warm','actual'])
   r=dict(block=block,case=case,role=role,events=d,ns=t,output=x)
   rows.append(r);print(json.dumps(r),file=log,flush=True)
summary={}
for k in actors:
 g=[r for r in rows if r['case']+'/'+r['role']==k]
 assert len(g)==48
 e=[r['events']['actual'] for r in g]
 summary[k]=dict(reuse=sum(r['events']['warm'][0]==r['events']['actual'][0] for r in g),faults=dict(Counter(x[1]for x in e)),medians=[median(v)for v in zip(*(x[1:]for x in e))],addresses_mod_16k=dict(Counter(x[0]%16384 for x in e)))
 print(k,summary[k])
for case in facts:
 a,b=[median(r['ns']for r in rows if r['case']==case and r['role']==role) for role in 'AB']
 print(case,round(100*(a/b-1),2),'%')
write(out/'results.json',dict(results=summary,observation_sha256=digest(out/'observations.jsonl'),plan_sha256=digest(out/'plan.json')))
