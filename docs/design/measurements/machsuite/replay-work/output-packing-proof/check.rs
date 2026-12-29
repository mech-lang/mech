
use std::ops::Range;
#[derive(Clone, Debug)]
struct Extent{stride:u64,size:u64,valid:Range<u64>}
fn output_offset(count: u64, axes: &[Extent], bytes: u64) -> Option<u64> {
    let (columns, outer) = axes.split_first()?;
    let first: u64 = outer
        .iter()
        .map(|axis| axis.stride * axis.valid.start)
        .sum();
    let last: u64 = outer
        .iter()
        .map(|axis| axis.stride * (axis.valid.end - 1))
        .sum();
    let batch_start = match outer {
        [rows] if rows.valid.end - rows.valid.start >= 2 => last.checked_sub(columns.size)?,
        _ => last,
    };
    let offset = (count * 8).checked_sub(bytes)?;
    let first_read = offset + 4 * batch_start.checked_sub(first)?;
    let written_end = (last + columns.size) * 8;
    (written_end <= first_read).then_some(offset)
}

fn main(){
    let (mut domains,mut plans,mut allowed,mut checked,mut equal)=(0u64,0u64,0u64,0u64,0u64);
    for (height,depth,planes) in [(25,1,1),(18,1,1),(8,5,1),(4,4,3)] {
    for w in 4..=23 {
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
            for bytes in (16..=(n*8+16)).step_by(16) {
                plans+=1;
                let Some(base)=output_offset(n,&axes,bytes) else { continue };
                assert_eq!(base+bytes,n*8);allowed+=1;
                for batch in 1..=if axes.len()==2 {2}else{1}{
                    for rows in interior.chunks(batch) {
                        let first=base+4*(rows[0]-interior[0]);
                        let end=8*(rows.last().unwrap()+w);
                        assert!(end<=first,"{:?} {:?} {} {} {}",axes,rows,bytes,first,end);
                        checked+=1;
                        equal+=u64::from(end==first);
                    }
                }
            }
        }}}}}}
    }}
    assert!(equal>0 && allowed<plans && checked>allowed);
    println!("{domains} domains, {plans} layouts, {allowed} admitted, {checked} row groups, {equal} exact boundaries");
}
