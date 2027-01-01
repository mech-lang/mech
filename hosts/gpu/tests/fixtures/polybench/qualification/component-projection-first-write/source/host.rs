#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, OwnerStorage, View, Workspace, WorkspaceRequirements, WorkspaceSlot};
use std::mem::MaybeUninit;
use std::ffi::c_void;
use std::io::{self, Read};
use std::slice;
#[cfg(work_observer)]
#[path = "compact_runtime/work_diagnostic.rs"]
mod work_diagnostic;
include!("layout.rs");

unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> NativeStatus;
}

fn main() {
    let mut stream = String::new();
    io::stdin().read_to_string(&mut stream).unwrap();
    let mut words = stream.split_whitespace();
    let mut storage = OwnerStorage::default();
    let limits = std::env::args().skip(1).map(|n| n.parse::<usize>().unwrap()).collect::<Vec<_>>();
    let mut space = vec![MaybeUninit::<u64>::uninit(); limits.first().copied().unwrap_or(0).div_ceil(8)];
    let mut owners: Vec<WorkspaceSlot> = (0..limits.get(1).copied().unwrap_or(0)).map(|_| WorkspaceSlot::default()).collect();
    let mut workspace;
    let mut heap = if limits.is_empty() {
        Heap::with_owner_storage(&mut storage)
    } else {
        assert_eq!(limits.len(),2);
        let req = WorkspaceRequirements::from_limits(limits[0],limits[1],8).unwrap();
        workspace = Workspace::new(req,&mut space,&mut owners).unwrap();
        Heap::with_workspace(&mut workspace).unwrap()
    };
    while let Some(label) = words.next() {
        let mut input = [0; INPUT_WORDS];
        let mut arrays: Vec<(usize, Vec<u64>)> = Vec::new();
        let mut original = Vec::new();
        for &(at, rows, cols) in INPUTS {
            if rows == 0 {
                input[at] = u64::from_str_radix(words.next().unwrap(),16).unwrap();
                continue;
            }
            let selection: i32 = words.next().unwrap().parse().unwrap();
            let n = rows * cols;
            let ptr = if selection == -1 {
                let cells: Vec<_> = (0..n).map(|_| u64::from_str_radix(words.next().unwrap(),16).unwrap()).collect();
                original.push(cells.clone());
                arrays.push((at,cells));
                arrays.last().unwrap().1.as_ptr()
            } else {
                let (start, owned) = arrays.iter().find(|x| x.0 == selection as usize).unwrap();
                assert_eq!(owned.len(),n);
                owned.as_ptr()
            };
            input[at..at+6].copy_from_slice(&[ptr as u64, n as u64, n as u64, rows as u64, cols as u64, 0]);
        }
        if label == "bad-shape" {
            let &(at,rows,cols) = INPUTS.iter().find(|(_,r,c)| *r != 0 && *c != 0).unwrap();
            input[at+3..at+5].copy_from_slice(&[1,(rows*cols) as u64]);
        }
        const CANARY:u64=0x0234_dead_873a_feef;
        let mut output = [CANARY; OUTPUT_WORDS];
        // SAFETY: all views describe live, aligned borrowed inputs, including explicitly shared
        // inputs. The nonoverlapping result packet remains live through full inspection.
        let invoke = |h: &mut Heap<'_>| unsafe {
            mech_compact_closed_v2((h as *mut Heap<'_>).cast(), input.as_ptr(), output.as_mut_ptr())
        };
        #[cfg(work_observer)]
        let (status, observed) = work_diagnostic::collect(&mut heap, invoke);
        #[cfg(not(work_observer))]
        let status = { let mut invoke = invoke; invoke(&mut heap) };
        println!("status {label} {} {}",status.status,status.origin);
        for ((_, data), expected) in arrays.iter().zip(&original) { assert_eq!(data, expected, "borrowed input was mutated at {label}"); }
        if status.status != 0 {
            assert_eq!(output,[CANARY;OUTPUT_WORDS],"partial publication at {label}");
        } else {
            for &(at, nr, nc) in OUTPUTS {
                let [p,n,cap,r,c,_]: View = output[at..at+6].try_into().unwrap();
                assert_eq!([r,c],[nr as u64,nc as u64]);
                assert_eq!(n,r.checked_mul(c).unwrap());
                assert!(n <= cap && p != 0 && p % 8 == 0);
                // SAFETY: the successful typed entry returned this validated F64 matrix.
                // Each returned view and its backing stay live until discard_private below.
                let cells = unsafe { slice::from_raw_parts(p as *const u64, nr*nc) };
                print!("out {label} {nr} {nc}");
                for cell in cells { print!(" {cell:016x}"); }
                println!();
                let owner = output[at + 5];
                if owner != 0 {
                    // This published lane carries its own owner reference,
                    // including the independently returned alias.
                    let released = unsafe { compact_runtime::mech_compact_release_owner(&mut heap, owner as *mut _) };
                    assert_eq!(released, 0, "could not release return lane at {label}");
                }
            }
        }
        #[cfg(work_observer)]
        for (site,r) in observed {
            println!("site {label} {} {} {} {} {} {} {} {} {} {}",
                site.map(|s|s.to_string()).unwrap_or_else(||"none".to_string()),r.payload_requests,r.requested_bytes,
                r.heap_copy_bytes,r.emitted_copy_bytes,r.zeroed_bytes,r.materialized_cells,r.phase_calls,
                r.live_on_last_exit,r.peak_while_active);
        }
        println!("storage {label} {} {} {} {} {}",heap.counters.payload_requests,
            heap.counters.requested_payload_bytes,heap.counters.initialized_bytes_copied,
            heap.counters.zeroed_bytes,heap.counters.peak_payload_bytes);
        if status.status == 0 {
            assert_eq!(heap.counters.live_payload_bytes,0, "live backing after result release at {label}");
        }
        println!("before-cleanup {label} {}",heap.counters.live_payload_bytes);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0, "live backing after heap cleanup at {label}");
        if !limits.is_empty() { heap.reset_workspace().unwrap(); }
        heap.counters = Default::default();
    }
}
