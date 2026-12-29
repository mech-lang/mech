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
out=Path(s+'-fault-segments-result')
out.mkdir()
facts=read(Path(s+'-proof/emitted.json'))
instrument=r"""
unsafe extern "C" {
    static mach_task_self_: u32;
    fn task_info(task: u32, flavor: i32, result: *mut i32, count:*mut u32)->i32;
}
unsafe extern "C" {
    fn mincore(p:*const u8, bytes:usize, flags:*mut u8)->i32;
}
use std::sync::atomic::{AtomicI64,Ordering::Relaxed};
static RESULT_COUNTS:[AtomicI64;6]=[const {AtomicI64::new(-1)};6];
#[inline(never)]
fn record_result(data:*mut u8,bytes:usize, before:i32) {
    if (bytes as i64)<RESULT_COUNTS[5].load(Relaxed){return;}
    let during = fault_counts()[0];
    let start=data as usize & !16383;
    let len=bytes+(data as usize-start);
    let mut pages=[0u8;64];
    assert!(len<=64*16384);
    let rc=unsafe { mincore(start as *const u8,len,pages.as_mut_ptr()) };
    assert_eq!(rc,0);
    let mut missing=0;
    for i in 0..len.div_ceil(16384) {
        if pages[i]&1==0 {missing|=1i64<<i}
    }
    let after = fault_counts()[0];
    let stats=[before as i64,during as i64,after as i64,missing,data as i64,bytes as i64];
    for (field,n) in RESULT_COUNTS.iter().zip(stats){field.store(n,Relaxed);}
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
  rt=tmp/'compact_runtime/mod.rs'
  t=rt.read_text()
  assert t.count('        let data = if let Some(header) = small {')==1
  t=t.replace('        let data = if let Some(header) = small {','''        let counts = if stride==8 && bytes>=100000 {Some(crate::fault_counts()[0])}else{None};
        let data = if let Some(header) = small {''')
  u='        if stride == 4 && capacity == CACHE_WORDS && zeroed {'
  assert t.count(u)==1
  t=t.replace(u,'''        if let Some(before) = counts { crate::record_result(data,bytes,before); }
'''+u)
  rt.write_text(t)
  code=(src/'entry.rs').read_text()
  assert code.count('let start = timed.then(Instant::now);')==1
  code=code.replace('let start = timed.then(Instant::now);','let start_counts = fault_counts(); let start = timed.then(Instant::now);')
  marker='    println!("call {label}'
  assert code.count(marker)==1
  code=code.replace(marker,'''    let end_counts = fault_counts();
    let [before,during,after,missing,addr,bytes]=RESULT_COUNTS.each_ref().map(|v|v.load(Relaxed));
    assert_eq!(addr as u64,output[0]);
    assert!(bytes as usize>=100000);
    eprintln!("events {label} {} {} {} {} {} {}",output[0],end_counts[0]-start_counts[0],before-start_counts[0] as i64,during-before,after-during,end_counts[0] as i64-after);
    eprintln!("missing {label} {missing}");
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
   r=dict(block=block,case=case,role=role,events=d,missing=int(re.search("missing actual ([0-9]+)",p.stderr)[1]),ns=t,output=x)
   rows.append(r);print(json.dumps(r),file=log,flush=True)
summary={}
for k in actors:
 g=[r for r in rows if r['case']+'/'+r['role']==k]
 assert len(g)==48
 e=[r['events']['actual'] for r in g]
 summary[k]=dict(missing=dict(Counter(r['missing'] for r in g)),reuse=sum(r['events']['warm'][0]==r['events']['actual'][0] for r in g),faults=dict(Counter(x[1]for x in e)),medians=[median(v)for v in zip(*(x[1:]for x in e))],addresses_mod_16k=dict(Counter(x[0]%16384 for x in e)))
 print(k,summary[k])
for case in facts:
 a,b=[median(r['ns']for r in rows if r['case']==case and r['role']==role) for role in 'AB']
 print(case,round(100*(a/b-1),2),'%')
write(out/'results.json',dict(results=summary,observation_sha256=digest(out/'observations.jsonl'),plan_sha256=digest(out/'plan.json')))
