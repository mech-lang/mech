"""Exercise closed pairs of reflected and inward runs against the previous native compiler and a cell-wise oracle."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil
from recover_workers import REPOSITORY, read, run, write
from verify_range_replay import INJECT
from verify_source_cursors import HARNESS

SOURCE = """#Adjacent(xs<[i64]:1,48>, ys<[i64]:1,48>, step<u64>, start<u64>, mode<u64>) => <([i64]:1,48, [i64]:1,48, u64)>
  | :Init
  | :Outer(a<[i64]:1,48>, b<[i64]:1,48>, w<u64>, f<u64>)
  | :Reflect(a<[i64]:1,48>, b<[i64]:1,48>, w<u64>, f<u64>, k<u64>)
  | :Pick(a<[i64]:1,48>, b<[i64]:1,48>, w<u64>, f<u64>, k<u64>, l<u64>, h<u64>)
  | :Stop(a<[i64]:1,48>, b<[i64]:1,48>, next<u64>).
#Adjacent(xs, ys, step, start, mode) -> :Init
  :Init
    | mode == 0u64 -> :Outer([xs[i] | i <- 1u64..=48u64], [ys[j] | j <- 1u64..=48u64], step, start)
    | * -> :Outer(xs, ys, step, start)
  :Outer(a, b, w, f)
    | w >= 8u64 -> :Stop(a, b, f)
    | f > 48u64 -> :Stop(a, b, f)
    | * -> :Reflect(a, b, w, f, f)
  :Reflect(a, b, w, f, k)
    | k < f + w * 2u64 -> {
        mid := f + w
        last := f + w * 2u64 - 1u64
        from := (k < mid? | true => k | false => last - (k - mid))
        ~tmp := b
        tmp[k] = a[from]
      } -> :Reflect(a, tmp, w, f, k + 1u64)
    | * -> :Pick(a, b, w, f, f, f, f + w * 2u64 - 1u64)
  :Pick(a, b, w, f, k, l, h)
    | k < f + w * 2u64 -> {
        right := b[h] <= b[l]
        cell := (right? | true => b[h] | false => b[l])
        low := (right? | true => l | false => l + 1u64)
        high := (right? | true => h - 1u64 | false => h)
        ~tmp := a
        tmp[k] = cell
      } -> :Pick(tmp, b, w, f, k + 1u64, low, high)
    | * -> :Outer(a, b, w, k)
  :Stop(a, b, next) => (a, b, next).
#Adjacent(xs<[i64]:1,48>, ys<[i64]:1,48>, step<u64>, start<u64>, mode<u64>)
"""
WORKER = HARNESS[:HARNESS.index('fn check(')] + r"""fn check(step: u64, start: u64, in_len:u64, out_len:u64, input:u64, ownership: u64, mode:u64, deny:usize) {
    let sequence=[0i64,-17,7,i64::MIN,1,1,5,i64::MAX,7,7,-2,0].map(|v|v as u64);
    let mut items:[u64;48]=std::array::from_fn(|i|sequence[(i*7+i/12)%12]);
    match input { 1=>items.fill(1),2=>items.reverse(),_=>() }
    let seed=[41;48];
    let mut heap=Heap::new();
    let (xs,ys,initial)=match ownership {
      0=>(borrowed(&items,in_len),borrowed(&seed,out_len),seed),
      1=>(owned(&mut heap,&items,in_len),owned(&mut heap,&seed,out_len),seed),
      2=>(borrowed(&items,in_len),borrowed(&items,out_len),items),
      3=>{
          let mut x=owned(&mut heap,&items,in_len);
          let mut y=x; y[1]=out_len; y[4]=out_len;
          (x,y,items)
      }
      _=>unreachable!()
    };
    let mut packet=[0;INPUT_WORDS];
    packet[XS..XS+6].copy_from_slice(&xs);
    packet[YS..YS+6].copy_from_slice(&ys);
    packet[START]=start;
    packet[STEP]=step;
    packet[MODE]=mode;
    ALLOCATION.store(0,SeqCst);
    DENY_AT.store(deny,SeqCst);
    let mut output=[u64::MAX;13];
    let status=unsafe{ SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(),output.as_mut_ptr()) };
    let attempts=ALLOCATION.load(SeqCst);
    DENY_AT.store(0,SeqCst);
    let expected=(|| {
       if mode==0 && (in_len!=48 || out_len!=48){return None;}
       let mut a=items;
       let mut b=initial;
       let mut f=start;
       while step<8 && f<=48 {
           let end=f+step*2;
           if f==0 || end-1 >in_len || end-1>out_len { return None; }
           let p=(f-1)as usize;
           let q=(end-1) as usize;
           b[p..q].copy_from_slice(&a[p..q]);
           b[p+step as usize..q].reverse();
           let mut low=p;
           let mut high=q-1;
           for x in &mut a[p..q] {
               let left=b[low];
               let right=b[high];
               if CHOOSE_HIGH { *x=right; high=high.saturating_sub(1); }
               else { *x=left; low+=1; }
           }
           f=end;
       }
       Some((a,b,f))
    })();
    let mut values=vec![];
    if status.status==0 {
        let (a,b,f)=expected.unwrap();
        for (slot,len,wanted) in [(0,in_len,a),(6,out_len,b)]{
          assert_eq!(output[slot+1],len);
          assert!(output[slot+2]>=len);
          assert_eq!(output[slot+3]*output[slot+4],len);
          let actual=unsafe{std::slice::from_raw_parts(output[slot] as *const u64,len as usize)};
          assert_eq!(actual,&wanted[..len as usize]);
          values.extend_from_slice(actual);
        }
        assert_eq!(output[12],f);
        values.push(f);
    }else{
        assert!(expected.is_none() || deny!=0 && attempts>=deny);
        assert_eq!(output,[u64::MAX;13]);
    }
    println!("{step} {start} {in_len} {out_len} {input} {ownership} {mode} {deny} {} {} {attempts} {} {} {} {} {values:?}",
        status.status,status.origin,heap.counters.payload_requests,heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes,heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
}

fn main(){
    for [step,start,n,m] in [
       [1,1,48,48],[2,1,48,48],[3,1,48,48],[6,1,48,48],[3,7,48,48],[3,13,48,48],
       [4,1,48,48],[4,9,48,48],[4,17,48,48],[5,1,48,48],[7,1,48,48],[8,1,48,48],
       [1,0,48,48],[1,2,48,48],[0,49,48,48],[u64::MAX,1,48,48],[3,u64::MAX,48,48],
       [4,1,31,48],[4,1,48,31],[6,1,47,48],[3,2,48,48],[5,9,48,48],
    ]{
        for ownership in 0..=3 {for mode in 0..=1{for data in 0..=2{for deny in 0..=3{
           check(step,start,n,m,data,ownership,mode,deny);
        }}}}
    }
}
"""

def probe(driver,form,variant,folder,expect):
    folder.mkdir(parents=True)
    comparison,oracle,unsigned={
       'signed': ('b[h] <= b[l]', '(right as i64) <= (left as i64)',False),
       'unsigned': ('b[h] > b[l]', 'right > left',True),
       'strict': ('b[h] < b[l]', '(right as i64) < (left as i64)',False),
       'reversed': ('b[l] < b[h]', 'left < right',True),
       'inclusive': ('b[l] <= b[h]', '(left as i64) <= (right as i64)',False),
    }[variant]
    element='u64' if unsigned else 'i64'
    source=SOURCE.replace('i64',element).replace('b[h] <= b[l]',comparison)
    (folder/'main.mec').write_text(source)
    q=dict(xs=dict(shape=[1,48],element=element, values=[1]*48),ys=dict(shape=[1,48],element=element,values=[2]*48),step={'u64':2},start={'u64':1}, mode={'u64':0})
    write(folder/'inputs.json',q)
    command = 'emit-compact' if form=='original' else 'emit-compact-decoded'
    r=json.loads(run([driver,'main.mec','inputs.json','0',command+'=entry.o'],folder,'compile'))
    assert r['status']=='ok',r
    meta=read(folder/'entry.metadata.json')
    assert meta['output_words']==13
    assert len(meta.get('adjacent_span_cycles',[])) == int(expect), (form,variant,expect)
    code=WORKER.replace('SYMBOL',meta['symbol']).replace('INPUT_WORDS',str(meta['input_words'])).replace('CHOOSE_HIGH',oracle)
    for port in meta['inputs']:
        label=bytes.fromhex(port['name'].removeprefix('mech-source-input-')).decode()
        code=code.replace(label.upper(),str(port['input_offset']))
    (folder/'probe.rs').write_text(code)
    shutil.copytree(REPOSITORY/'hosts/gpu/src/native_artifact/compact_runtime',folder/'compact_runtime')
    runtime=folder/'compact_runtime/mod.rs'
    text=runtime.read_text()
    at=text.index('        if stride == 0 || alignment == 0',text.index('fn allocate_numeric_scratch<'))
    runtime.write_text(text[:at]+INJECT+text[at:])
    run(['rustc','--edition=2024','-O','-C','link-arg=entry.o','probe.rs','-o','probe'],folder,'link')
    outcomes=run(['./probe'],folder,'execute').splitlines()
    write(folder/'outcomes.json',outcomes)
    return outcomes

def verify(baseline,candidate,out):
    def compare(task):
        variant,form=task
        name=f'{variant}/{form}'
        before=probe(baseline,form,variant,out/name/'before',True)
        after=probe(candidate,form,variant,out/name/'after',True)
        assert len(after)==2112 and before==after, (name, next(((a,b) for a,b in zip(before,after) if a!=b),None))
        print(name, len(after),'matching outcomes',flush=True)
        return name,len(after)
    tasks=[(variant,form) for variant in ['signed','unsigned','strict','reversed','inclusive'] for form in ('original','decoded')]
    with ThreadPoolExecutor(max_workers=3) as workers:
        write(out/'results.json',dict(workers.map(compare,tasks)))

if __name__=='__main__':
    cli=ArgumentParser(description=__doc__)
    for name in ('baseline','candidate','out'):
        cli.add_argument(name,type=Path)
    args=cli.parse_args()
    verify(args.baseline.resolve(),args.candidate.resolve(),args.out.resolve())
