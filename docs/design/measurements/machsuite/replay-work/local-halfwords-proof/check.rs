
use std::ops::Range;
#[derive(Clone, Debug)]
struct Extent{stride:u64,size:u64,valid:Range<u64>}
const LOCAL_PACKED_BYTES:u64=8192;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lane {
    I32,
    I16,
}

impl Lane {
    fn bytes(self) -> u64 {
        match self {
            Self::I32 => 4,
            Self::I16 => 2,
        }
    }

}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Packing {
    None,
    Output { offset: u64 },
    Stack { bytes: u32 },
    Heap { bytes: u64 },
}

impl Packing {
    fn plan(count: u64, axes: &[Extent], bytes: u64, lane: Lane) -> Self {
        if bytes == 0 {
            return Self::None;
        }
        // Paired halfword transfers fill two vectors at once. For banks
        // within the local budget, keep those stores on a 16-byte-aligned
        // slot independent of the progressing result writes.
        if lane == Lane::I16 && bytes <= LOCAL_PACKED_BYTES {
            return Self::Stack {
                bytes: bytes as u32,
            };
        }
        // When disjoint bands of interior rows are separated by edge-only
        // rows, keep a large packed input independent of the output sweep.
        // Reusing the result still removes a local frame for small banks.
        if bytes > LOCAL_PACKED_BYTES && !contiguous_rows(axes) {
            return Self::Heap { bytes };
        }
        if let Some(offset) = output_offset(count, axes, bytes, lane) {
            return Self::Output { offset };
        }
        if bytes <= LOCAL_PACKED_BYTES {
            Self::Stack {
                bytes: bytes as u32,
            }
        } else {
            Self::Heap { bytes }
        }
    }
}

// In a rectangular domain the rows are contiguous exactly when the number
// of rows equals the distance from the first through the last, inclusive.
fn contiguous_rows(axes: &[Extent]) -> bool {
    let Some((columns, outer)) = axes.split_first() else {
        return false;
    };
    let rows: u64 = outer
        .iter()
        .map(|axis| axis.valid.end - axis.valid.start)
        .product();
    let distance: u64 = outer
        .iter()
        .map(|axis| (axis.valid.end - axis.valid.start - 1) * axis.stride)
        .sum();
    distance == (rows - 1) * columns.size
}

// The packed banks are filled before the first result store. At each row
// allow *all* its stores, including the edges, to precede any interior read.
// The two-dimensional emitter may process adjacent rows as a single batch.
// Edge expressions load the original input directly.
//
// A load at a fixed displacement advances one packed lane per cell
// since the first interior row. Every bank starts at or after the scratch
// base, and the first such load is within its bank. The output advances
// eight bytes per cell, so the final batch has the least separation. Bound
// even a single final row as a pair when pairing is possible. The emitter
// may add a third row only if the batch ends at least one row earlier
// (see RowBatch::bulk_rows).
fn output_offset(count: u64, axes: &[Extent], bytes: u64, lane: Lane) -> Option<u64> {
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
    let first_read = offset + lane.bytes() * batch_start.checked_sub(first)?;
    let written_end = (last + columns.size) * 8;
    (written_end <= first_read).then_some(offset)
}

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
