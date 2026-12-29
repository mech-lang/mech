from pathlib import Path
s=Path('observe_window_faults.py').read_text().replace("-fault-diagnostic","-fault-segments-result")
s=s.replace('fn fault_counts()->', '''unsafe extern "C" {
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
fn fault_counts()->''')
s=s.replace("  code=(src/'entry.rs').read_text()", """  rt=tmp/'compact_runtime/mod.rs'
  t=rt.read_text()
  assert t.count('        let data = if let Some(header) = small {')==1
  t=t.replace('        let data = if let Some(header) = small {','''        let counts = if stride==8 && bytes>=100000 {Some(crate::fault_counts()[0])}else{None};
        let data = if let Some(header) = small {''')
  u='        if stride == 4 && capacity == CACHE_WORDS && zeroed {'
  assert t.count(u)==1
  t=t.replace(u,'''        if let Some(before) = counts { crate::record_result(data,bytes,before); }
'''+u)
  rt.write_text(t)
  code=(src/'entry.rs').read_text()""")
i=s.index('    eprintln!("events');j=s.index("'''+marker)",i)
s=s[:i]+'''    let [before,during,after,missing,addr,bytes]=RESULT_COUNTS.each_ref().map(|v|v.load(Relaxed));
    assert_eq!(addr as u64,output[0]);
    assert!(bytes as usize>=100000);
    eprintln!("events {label} {} {} {} {} {} {}",output[0],end_counts[0]-start_counts[0],before-start_counts[0] as i64,during-before,after-during,end_counts[0] as i64-after);
    eprintln!("missing {label} {missing}");
'''+s[j:]
s=s.replace('r=dict(block=block,case=case,role=role,events=d,','r=dict(block=block,case=case,role=role,events=d,missing=int(re.search("missing actual ([0-9]+)",p.stderr)[1]),')
s=s.replace('summary[k]=dict(reuse=',"summary[k]=dict(missing=dict(Counter(r['missing'] for r in g)),reuse=")
Path('observe_window_fault_segments.py').write_text(s)
