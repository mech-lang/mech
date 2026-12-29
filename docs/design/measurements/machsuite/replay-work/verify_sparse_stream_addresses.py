"""Exercise actual linked objects with altered packets, immutable aliases and failed speculative loans, and signed or zero stream displacements."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import sys
from verify_range_replay import ROOT,run
from recover_workers import read,write

WORKER=r'''
static DENY_AT: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
static ALLOCATION: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn literal_tail_probe(){
    use std::sync::atomic::Ordering::SeqCst;
    use compact_runtime::mech_compact_allocate;
    let mut heap=Heap::new();
    let mut bindings=Bindings::new();
    let indirect=MATRICES.len()-1;
    let n=EXPECTED.len();
    let size=bindings.arrays[0].len();
    let table=MATRICES.len()==4;
    let mut tests=vec![(0usize,0usize)];
    for i in [0,1,size/2,size-2,size-1] {
        for kind in 1..=7 { tests.push((kind,i)); }
    }
    for i in 0..MATRICES.len(){tests.push((8,i));tests.push((9,i));}
    for k in 10..=15 {tests.push((k,0));}
    if table {
        for k in 16..=32 {tests.push((k,0));}
    }
    for (kind,index) in tests {
        bindings.restore();
        let mut deny=0usize;
        match kind {
            0=>{},
            1=>bindings.arrays[1][index]=u64::MAX,
            2=>bindings.arrays[1][index]=n as u64,
            3=>bindings.arrays[1][index]=n as u64-1,
            4=>bindings.arrays[0][index]=(-0.0f64).to_bits(),
            5=>bindings.arrays[0][index]=0x7ff8000000001435,
            6=>bindings.arrays[0][index]=f64::INFINITY.to_bits(),
            7=>bindings.arrays[0][index]=f64::MAX.to_bits(),
            8=>{
                let port=MATRICES[index].0;
                bindings.input[port+1]-=1;
                bindings.input[port+3]-=1;
            },
            9=>{
                let port=MATRICES[index].0;
                let len=bindings.arrays[index].len() as u64;
                let mut owned=[0;6];
                assert_eq!(unsafe{mech_compact_allocate(&mut heap,len,8,8,0,owned.as_mut_ptr())},0);
                unsafe{std::ptr::copy_nonoverlapping(bindings.arrays[index].as_ptr(),owned[0] as *mut u64,len as usize)};
                bindings.input[port..port+6].copy_from_slice(&[owned[0],len,len,len,1,owned[5]]);
            },
            10=>{bindings.arrays[1].fill(0);bindings.arrays[0].fill((-0.0f64).to_bits());},
            11=>{bindings.arrays[1].fill(0);bindings.arrays[indirect][0]=0x7ff8000000003017;},
            12=>{let port=MATRICES[indirect].0;bindings.input[port]=bindings.input[0];},
            13=>deny=1,
            14=>{for (i,v) in bindings.arrays[1].iter_mut().enumerate(){*v=((i*37+5)%n) as u64;}},
            15=>{for (i,v) in bindings.arrays[0].iter_mut().enumerate(){*v=[1.0e100f64,-1.0e100,1.0,-1.0][i%4].to_bits();}},
            16=>bindings.arrays[2].fill(0),
            17=>bindings.arrays[2].fill(u64::MAX),
            18=>bindings.arrays[2][n]=u64::MAX,
            19=>bindings.arrays[2][0]=u64::MAX,
            20=>bindings.arrays[2][n/2]=size as u64+1,
            21=>{bindings.arrays[2].fill(0);bindings.arrays[2][n]=size as u64;},
            22=>{bindings.arrays[2].fill(0);bindings.arrays[2][n]=1;bindings.arrays[1][0]=u64::MAX;},
            23=>{bindings.arrays[2].fill(0);bindings.arrays[2][0]=size as u64;bindings.arrays[1][0]=u64::MAX;},
            24=>{bindings.arrays[2][n]=u64::MAX;bindings.arrays[1][0]=u64::MAX;},
            25..=29=>{
                let ends: &[u64] = match kind {
                    28 => &[0, 12, 24, 25, 26],
                    29 => &[0, 12, 33, 42, 54],
                    _ => &[0, 4, 10, 15, 18],
                };
                let stops=&mut bindings.arrays[2];
                stops[..ends.len()].copy_from_slice(ends);
                stops[ends.len()..].fill(*ends.last().unwrap());
                for i in 0..*ends.last().unwrap() as usize {
                    bindings.arrays[0][i]=[1.0e100f64, -1.0e100, 1.0, -0.0, -1.0][i%5].to_bits();
                    bindings.arrays[1][i]=(i%5) as u64;
                }
                if kind==26 {
                    // The second row's prefix declines before the first
                    // row's later invalid key. Source replay decides which
                    // of the two different faults is externally visible.
                    bindings.arrays[1][3]=u64::MAX;
                    bindings.arrays[1][4]=n as u64;
                }
                if kind==27 {
                    bindings.arrays[0][2]=0x7ff8000000001295;
                    bindings.arrays[0][6]=0x7ff0000000005493;
                    bindings.arrays[indirect][2]=0x7ff8000000003561;
                    bindings.arrays[indirect][1]=0x7ff8000000007819;
                }
            },
            30|31=>{
                let [weights, keys, ..] = &mut bindings.arrays[..] else { unreachable!() };
                if (weights.as_ptr().addr() > keys.as_ptr().addr()) != (kind == 31) {
                    std::mem::swap(weights, keys);
                    for (a,b) in weights.iter_mut().zip(keys.iter_mut()) { std::mem::swap(a,b); }
                }
                assert_eq!(weights.as_ptr().addr() > keys.as_ptr().addr(), kind == 31);
                bindings.input[MATRICES[0].0] = weights.as_ptr() as u64;
                bindings.input[MATRICES[1].0] = keys.as_ptr() as u64;
            },
            32=>bindings.input[MATRICES[0].0]=bindings.input[MATRICES[1].0],
            _=>unreachable!(),
        }
        let original=bindings.arrays.clone();
        let card=|i:usize|bindings.input[MATRICES[i].0+1] as usize;
        let expected:Option<Vec<u64>>=(||{
            let mut expected=vec![];
            for row in 0..n {
                let (a,z)=if table {
                    if row+1>=card(2){return None;}
                    (bindings.arrays[2][row],bindings.arrays[2][row+1])
                } else {((row*(size/n)) as u64,((row+1)*(size/n)) as u64)};
                let mut sum=0.0;
                for at in a..z {
                    if at>=card(0).min(card(1)) as u64 {return None;}
                    let k=bindings.arrays[1][at as usize];
                    if k>=card(indirect) as u64{return None;}
                    let left=f64::from_bits(bindings.arrays[usize::from(kind==32)][at as usize]);
                    let right=f64::from_bits(bindings.arrays[if kind==12{0}else{indirect}][k as usize]);
                    sum+=left*right;
                }
                expected.push(sum.to_bits());
            }
            Some(expected)
        })();
        for retry in 0..=usize::from(deny!=0){
            DENY_AT.store(if retry==0 {deny} else {0},SeqCst);
            ALLOCATION.store(0,SeqCst);
            let mut output=[u64::MAX;OUTPUT_WORDS];
            let status=unsafe{active_entry((&mut heap as *mut Heap).cast(),bindings.input.as_ptr(),output.as_mut_ptr())};
            DENY_AT.store(0,SeqCst);
            let attempts=ALLOCATION.load(SeqCst);
            let trace=(kind,index,retry,status.status,status.origin);
            let mut visible=vec![];
            if status.status==0 {
                let expect=expected.as_ref().expect("invalid data must decline");
                assert_eq!(output[1],n as u64);
                assert_eq!((output[3],output[4]),(n as u64,1));
                let got=unsafe{slice::from_raw_parts(output[0] as *const u64,n)};
                for (&word,&want) in got.iter().zip(expect){
                    assert!(word==want || (f64::from_bits(word).is_nan() && f64::from_bits(want).is_nan()),"{trace:?} {word} {want}");
                }
                visible.extend_from_slice(got);
            }else{
                assert_eq!(output,[u64::MAX;OUTPUT_WORDS]);
                assert!(expected.is_none() || (deny!=0 && retry==0 && attempts>=deny),"{trace:?}");
            }
            assert_eq!(bindings.arrays,original);
            println!("{kind} {index} {retry} {} {} {attempts} {visible:?}",status.status,status.origin);
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes,0);
        }
    }
}
'''

def audit(job):
    name,size,form=job
    where=out/name
    info=read(new/name/size/form/'entry.metadata.json')['ordered_gather_folds']
    assert len(info)==1 and info[0]['unrolled']==(name=='ellpack')
    before=run(prev,size,form,'before',where,name,WORKER)
    after=run(new,size,form,'after',where,name,WORKER)
    assert len(before)==len(after)>45
    assert before == after, (job, next(((a,b) for a,b in zip(before,after) if a!=b), None))
    counts=dict(cases=len(after),ok=0,failed=0,declined_allocation=0)
    for a,b in zip(before,after):
        left=a.split(' ',6)
        right=b.split(' ',6)
        assert left[:5]==right[:5] and left[-1]==right[-1],(job,left[:6],right[:6])
        if left[:3]==['13','0','0']:
            # Optional speculative allocation may be declined, then checked source succeeds.
            assert int(right[5])>=1 and int(left[5])>=1
            counts['declined_allocation']+=1
            continue
        counts['ok' if left[3]=='0' else 'failed']+=1
    print(job,counts,flush=True)
    return '/'.join(job),counts

if __name__=='__main__':
    prev,new,out=[ROOT/x for x in sys.argv[1:]]
    with ThreadPoolExecutor(max_workers=3) as pool:
        report=dict(pool.map(audit,[(name,size,form) for name in ('ellpack','spmv') for size in ('small','stock','large') for form in ('original','decoded')]))
    print(sum(x['cases'] for x in report.values()),'linked comparisons',flush=True)
    write(out/'results.json',report)
