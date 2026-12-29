"""Check the compiled placement function itself against all stores in generated row schedules."""
from pathlib import Path
from recover_workers import run,write,REPOSITORY
import sys
s=sys.argv[1]
proof=(REPOSITORY/'hosts/gpu/src/native_artifact/program/compact/integer_windows/proof.rs').read_text()
placement=proof[proof.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(super) enum Packing'):proof.index('\nimpl Window {',proof.index('fn output_offset('))]
placement=proof[proof.index('#[derive(Clone, Copy, Debug, Eq, PartialEq)]\\npub(super) enum Lane'.replace('\\n','\n')):proof.index('    fn select(cells:')]+'}\n'+placement
placement=placement.replace('pub(super) ','')
where=Path(s+'-proof').resolve()
where.mkdir(exist_ok=True)
probe=r'''
use std::ops::Range;
#[derive(Clone, Debug)]
struct Extent{stride:u64,size:u64,valid:Range<u64>}
const LOCAL_PACKED_BYTES:u64=8192;
__CODE__
fn main(){
    let (mut domains,mut plans,mut allowed,mut checked,mut equal)=(0u64,0u64,0u64,0u64,0u64);
    let (mut sparse_large,mut dense_large)=(0u64,0u64);
    let mut local=0u64;
    for lane in [Lane::I16,Lane::I32] {for (height,depth,planes) in [(25,1,1),(18,1,1),(8,5,1),(4,4,3)] {
    for w in (4..=23).chain([60,81]) {
        let n=w*height*depth*planes;
        if n<128 {continue;}
        for top in 0..height { for end in top+1..=height {
        for front in 0..depth {for back in front+1..=depth {
        for p0 in 0..planes {for p1 in p0+1..=planes {
            let mut axes=vec![Extent{stride:1,size:w,valid:0..w},Extent{stride:w,size:height,valid:top..end}];
            if depth>1{axes.push(Extent{stride:w*height,size:depth,valid:front..back})}
            if planes>1{axes.push(Extent{stride:w*height*depth,size:planes,valid:p0..p1})}
            let mut interior=vec![];
            for p in p0..p1 {for z in front..back {for y in top..end {
                interior.push(((p*depth+z)*height+y)*w);
            }}}
            domains+=1;
            let dense=interior.windows(2).all(|r|r[1]-r[0]==w);
            assert_eq!(contiguous_rows(&axes),dense);
            for bytes in (16..=(n*8+16)).step_by(16) {
                plans+=1;
                if lane==Lane::I16 && bytes<=LOCAL_PACKED_BYTES {
                    assert_eq!(Packing::plan(n,&axes,bytes,lane),Packing::Stack{bytes:bytes as u32});
                    local+=1;
                    continue
                }
                let Some(base)=output_offset(n,&axes,bytes,lane) else { continue };
                if bytes>8192 && !dense{
                    assert_eq!(Packing::plan(n,&axes,bytes,lane),Packing::Heap{bytes});
                    sparse_large+=1;
                    continue;
                }
                assert_eq!(Packing::plan(n,&axes,bytes,lane),Packing::Output{offset:base});
                if bytes>8192 {dense_large+=1;}
                assert_eq!(base+bytes,n*8);allowed+=1;
                for batch in 1usize..=if axes.len()==2 {3}else{1}{
                    let bulk=interior.len().saturating_sub(batch.saturating_sub(2))/batch*batch;
                    for rows in interior[..bulk].chunks(batch).chain(interior[bulk..].chunks(1)) {
                        let first=base+lane.bytes()*(rows[0]-interior[0]);
                        let end=8*(rows.last().unwrap()+w);
                        assert!(end<=first,"{:?} {:?} {} {} {}",axes,rows,bytes,first,end);
                        checked+=1;
                        equal+=u64::from(end==first);
                    }
                }
            }
        }}}}}}
    }}}
    println!("{local} separate local banks");
    println!("{dense_large} large contiguous plans, {sparse_large} large discontinuous plans");
    assert!(sparse_large>0 && dense_large>0);
    assert!(equal>0 && allowed<plans && checked>allowed);
    println!("{domains} domains, {plans} layouts, {allowed} admitted, {checked} row groups, {equal} exact boundaries");
}
'''.replace('__CODE__',placement.replace('pub(super) enum Packing','enum Packing'))
(where/'check.rs').write_text(probe)
run(['rustc','--edition=2024','-O','-C','overflow-checks=yes','check.rs','-o','check'],where,'check-build')
result=run(['./check'],where,'check')
print(result)
(where/'check.stdout').write_text(result)
