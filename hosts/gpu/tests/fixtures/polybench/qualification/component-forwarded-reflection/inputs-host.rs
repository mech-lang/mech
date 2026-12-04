#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{
    Heap, NativeStatus, Owner, OwnerStorage, View, Workspace, WorkspaceRequirements, WorkspaceSlot,
};
use std::{
    ffi::c_void,
    io::{self, Read},
    mem::MaybeUninit,
    slice,
};

unsafe extern "C" {
    fn mech_compact_closed_v2(
        heap: *mut c_void,
        inputs: *const u64,
        output: *mut u64,
    ) -> NativeStatus;
}
include!("layout.rs");

fn main() {
    let lim: Vec<_> = std::env::args()
        .skip(1)
        .map(|x| x.parse::<usize>().unwrap())
        .collect();
    let mut owner_storage = OwnerStorage::default();
    let mut slots: Vec<WorkspaceSlot> = (0..lim.get(1).copied().unwrap_or(0))
        .map(|_| Default::default())
        .collect();
    let mut pool =
        vec![MaybeUninit::<u64>::uninit(); lim.first().copied().unwrap_or(0).div_ceil(8)];
    let mut ws;
    let mut heap = if lim.is_empty() {
        Heap::with_owner_storage(&mut owner_storage)
    } else {
        let req = WorkspaceRequirements::from_limits(lim[0], lim[1], 8).unwrap();
        ws = Workspace::new(req, &mut pool, &mut slots).unwrap();
        Heap::with_workspace(&mut ws).unwrap()
    };
    let mut stream = String::new();
    io::stdin().read_to_string(&mut stream).unwrap();
    let mut tokens = stream.split_whitespace();
    let nat = |str: &str| str.parse::<usize>().unwrap();
    while let Some(label) = tokens.next() {
        let mut packet = [0; INPUT_WORDS];
        let mut loans: Vec<Vec<u64>> = vec![];
        let mut owned = None;
        for (n, (at, scalar)) in INPUTS.into_iter().enumerate() {
            if scalar {
                packet[at] = u64::from_str_radix(tokens.next().unwrap(), 16).unwrap();
                continue;
            }
            let rows = nat(tokens.next().unwrap());
            let cols = nat(tokens.next().unwrap());
            let len = rows * cols;
            let kind = tokens.next().unwrap();
            let mut donor = 0;
            let data = if kind == "new" || kind == "owned" {
                let values = (0..len)
                    .map(|_| u64::from_str_radix(tokens.next().unwrap(), 16).unwrap())
                    .collect::<Vec<_>>();
                if kind == "owned" {
                    assert!(owned.is_none() && lim.is_empty() && len > 0);
                    let mut view = [0; 6];
                    // SAFETY: Exclusive live heap, disjoint descriptor, initialized donor cells.
                    unsafe {
                        assert_eq!(
                            compact_runtime::mech_compact_allocate(
                                &mut heap,
                                len as u64,
                                8,
                                8,
                                0,
                                view.as_mut_ptr()
                            ),
                            0
                        );
                        std::ptr::copy_nonoverlapping(values.as_ptr(), view[0] as *mut u64, len);
                        (*(view[5] as *mut Owner)).references = 1;
                    }
                    donor = view[5];
                    owned = Some((view[0], donor, values));
                    view[0]
                } else {
                    loans.push(values);
                    loans.last().unwrap().as_ptr() as u64
                }
            } else {
                let prior = nat(kind);
                assert!(prior < n);
                let ofs = INPUTS[prior].0;
                assert_eq!(packet[ofs + 1], len as u64);
                donor = packet[ofs + 5];
                packet[ofs]
            };
            packet[at..at + 6].copy_from_slice(&[
                data,
                len as u64,
                len as u64,
                rows as u64,
                cols as u64,
                donor,
            ]);
        }
        if let Some(num) = label.strip_prefix("bad-packet-") {
            packet[INPUTS[nat(num)].0 + 1] += 1;
        }
        let before = loans.clone();
        let requests = heap.counters.payload_requests;
        let mut output = [u64::MAX; OUTPUT_WORDS];
        // SAFETY: every nonempty borrowed span stays live, including shared arrays.
        // The bad-packet marker changes only the numeric length; the validator must reject it.
        let status = unsafe {
            mech_compact_closed_v2(
                (&mut heap as *mut Heap<'_>).cast(),
                packet.as_ptr(),
                output.as_mut_ptr(),
            )
        };
        assert_eq!(before, loans);
        println!("status {label} {} {}", status.status, status.origin);
        if status.status != 0 {
            assert_eq!(output, [u64::MAX; OUTPUT_WORDS]);
        } else {
            for chunk in output.chunks_exact(6) {
                let [p, n, cap, r, c, owner]: View = chunk.try_into().unwrap();
                assert_eq!(n, r * c);
                assert!(n <= cap);
                if n > 0 {
                    assert!(p != 0 && p % 8 == 0);
                    if owner == 0 {
                        assert!(INPUTS.iter().any(|&(at, scalar)| !scalar
                            && packet[at] == p && packet[at + 1] >= n));
                    }
                }
                print!("out {label} {r} {c}");
                if n > 0 {
                    for x in unsafe { slice::from_raw_parts(p as *const u64, n as usize) } {
                        print!(" {x:016x}");
                    }
                }
                println!();
            }
        }
        println!(
            "storage {label} {} {} {} {}",
            heap.counters.payload_requests - requests,
            heap.counters.requested_payload_bytes,
            heap.counters.zeroed_bytes,
            heap.counters.peak_payload_bytes
        );
        if let Some((p, t, values)) = owned {
            // SAFETY: retained caller reference remains live across each source execution.
            unsafe {
                assert_eq!(slice::from_raw_parts(p as *const u64, values.len()), values);
                assert_eq!((*(t as *const Owner)).references, 1);
            }
        }
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        if !lim.is_empty() {
            heap.reset_workspace().unwrap();
        }
        heap.counters = Default::default();
    }
}
