
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::ffi::c_void;

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn mech_compact_closed_v1(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn borrowed(data: &[f64], len: u64) -> [u64; 6] {
    [data.as_ptr() as u64, len, data.len() as u64, 1, len, 0]
}

fn owned(heap: &mut Heap, data: &[f64], len: u64) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(heap, data.len() as u64, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut f64, data.len()) };
    [view[0], len, data.len() as u64, 1, len, view[5]]
}

fn check([point, start, end, xl, yl, data_kind]: [u64; 6], backing: u64, seed: u64) {
    let mut xs = [1., -0., 2., -3., 1., 1., f64::MAX, 2.];
    let mut ys = [0., 0., -1., 3., 0., 0., -f64::MAX, 2.];
    match data_kind {
        1 => { xs.fill(1.0); ys.fill(-0.0); }
        2 => xs[1] = f64::from_bits(0x7ff8_0000_0000_0003),
        3 => ys[4] = f64::INFINITY,
        4 => { xs.fill(0.0); ys.fill(-0.0); }
        _ => (),
    }
    let (sx, sy, scale): (f64, f64, f64) = match seed {
        1 => (-0.0, 0.0, 0.0),
        2 => (1e-310, -7.2, -1.25),
        3 => (0.0, -0.0, f64::INFINITY),
        _ => (0.125, 7.0, 1.5),
    };
    let mut heap = Heap::new();
    let (x, y) = match backing {
        0 => (borrowed(&xs,xl), borrowed(&ys,yl)),
        1 => (owned(&mut heap,&xs,xl), owned(&mut heap,&ys,yl)),
        2 => {
            ys = xs;
            (borrowed(&xs,xl), borrowed(&xs,yl))
        }
        3 => {
            ys = xs;
            let x = owned(&mut heap,&xs,xl);
            (x, [x[0],yl,8,1,yl,x[5]])
        }
        _ => unreachable!(),
    };
    let mut packet = [0; 18];
    packet[0..0+6].copy_from_slice(&x);
    packet[6..6+6].copy_from_slice(&y);
    packet[12] = point;
    packet[13] = start;
    packet[14] = end;
    packet[15] = sx.to_bits();
    packet[16] = sy.to_bits();
    packet[17] = scale.to_bits();
    let mut output = [u64::MAX; 3];
    let status = unsafe { mech_compact_closed_v1((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    let expected = (|| {
        let get = |data: &[f64], len, at: u64| {
            ((1..=len).contains(&at)).then(|| data[(at - 1) as usize])
        };
        let (mut a, mut b) = (sx, sy);
        for q in start..end {
            let x0 = get(&xs,xl,point)?;
            let x1 = get(&xs,xl,q)?;
            let y0 = get(&ys,yl,point)?;
            if 1 == 1 && x0 == x1 && y0 == get(&ys,yl,q)? { continue; }
            if 1 == 2 && x0 == x1 { continue; }
            let y1 = get(&ys,yl,q.checked_add(0)?)?;
            let dx = x0 - x1;
            let dy = y1 - y0;
            let term = scale / (dx * dx + dy * dy);
            a = a + term * dx;
            b = b - term * dy;
        }
        Some([a.to_bits(), b.to_bits(), start.max(end)])
    })();
    assert_eq!(status.status == 0, expected.is_some(), "{point} {start} {end} {xl} {yl} {data_kind} {backing} {seed}");
    if let Some(bits) = expected {
        assert_eq!(output[2], bits[2]);
        for (a,b) in output.iter().zip(bits).take(2) {
            if f64::from_bits(b).is_nan() {
                assert!(f64::from_bits(*a).is_nan());
            } else {
                assert_eq!(*a,b);
            }
        }
    } else {
        assert_eq!(output, [u64::MAX; 3]);
    }
    println!("{point} {start} {end} {xl} {yl} {data_kind} {backing} {seed} {} {} {:?} {} {}",
        status.status, status.origin, output, heap.counters.payload_requests, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes,0);
}

fn main() {
    for case in [
        [1,1,9,8,8,0], [2,2,7,8,8,0], [5,1,7,8,8,1], [5,1,7,8,8,4],
        [1,1,8,8,8,2], [2,2,6,8,8,3], [7,7,9,8,8,0],
        [0,4,4,0,0,0], [9,6,5,8,8,0], [5,0,9,8,8,0], [8,1,9,7,8,0],
        [6,2,9,8,6,0], [0,2,5,8,8,0], [1,1,9,8,3,1],
        [4,7,9,8,8,0], [1,u64::MAX-1,u64::MAX,8,8,0],
        [1,1,u64::MAX,8,8,1], [1,0,0,8,8,4], [1,3,9,8,1,1],
    ] {
        for backing in 0..=3 {
            for seed in 0..=3 { check(case, backing, seed); }
        }
    }
}
