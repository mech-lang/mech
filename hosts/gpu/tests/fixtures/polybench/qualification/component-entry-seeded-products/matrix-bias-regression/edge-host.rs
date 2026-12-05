#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, Owner, OwnerStorage, Workspace, WorkspaceRequirements, WorkspaceSlot};
use std::{ffi::c_void, io::{self, Read}, mem::MaybeUninit, slice};

include!("layout.rs");

unsafe extern "C" {
    #[cfg_attr(compact_borrowed_f64_packet, link_name = "mech_compact_borrowed_f64_packet_v1")]
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64)
        -> NativeStatus;
    fn mech_compact_f64_into_v1(input: *const u64, output: *mut u64, capacity: u64)
        -> NativeStatus;
}

fn main() {
    let limits: Vec<usize> = std::env::args().skip(1).map(|w| w.parse().unwrap()).collect();
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).unwrap();
    let mut words = text.split_whitespace();
    while let Some(label) = words.next() {
        let mut packet = [0; INPUT_WORDS];
        let mut loans = Vec::new();
        for (at, array) in INPUTS {
            if array {
                let rows: usize = words.next().unwrap().parse().unwrap();
                let columns: usize = words.next().unwrap().parse().unwrap();
                let n = rows * columns;
                let cells = (0..n)
                    .map(|_| u64::from_str_radix(words.next().unwrap(), 16).unwrap())
                    .collect::<Vec<_>>();
                packet[at..at+6].copy_from_slice(&[
                    cells.as_ptr() as u64, n as u64, n as u64, rows as u64, columns as u64, 0,
                ]);
                loans.push(cells);
            } else {
                packet[at] = u64::from_str_radix(words.next().unwrap(), 16).unwrap();
            }
        }
        let mut owner_storage = OwnerStorage::default();
        let mut workspace_bytes = Vec::new();
        let mut workspace_slots = Vec::new();
        let mut workspace;
        let mut heap = if limits.is_empty() {
            Heap::with_owner_storage(&mut owner_storage)
        } else {
            let req = WorkspaceRequirements::from_limits(limits[0], limits[1], 8).unwrap();
            workspace_bytes.resize(req.payload_words(), MaybeUninit::<u64>::uninit());
            workspace_slots.resize_with(limits[1], WorkspaceSlot::default);
            workspace = Workspace::new(req, &mut workspace_bytes, &mut workspace_slots).unwrap();
            Heap::with_workspace(&mut workspace).unwrap()
        };
        let saved_loans = loans.clone();
        let mut output = [u64::MAX; 6];
        let status = unsafe {
            mech_compact_closed_v2((&mut heap as *mut Heap<'_>).cast(), packet.as_ptr(), output.as_mut_ptr())
        };
        assert_eq!(loans, saved_loans);
        println!("status {label} {} {}", status.status, status.origin);
        if status.status == 0 {
            let [data,len,cap,rows,columns,owner] = output;
            assert_eq!(len,rows*columns);
            assert!(len<=cap);
            print!("out {label} {rows} {columns}");
            if len > 0 {
                for word in unsafe { slice::from_raw_parts(data as *const u64, len as usize) } {
                    print!(" {word:016x}");
                }
            }
            println!();
            if limits.is_empty() {
                let poison = 0x7ff8_3141_5926_5358;
                let mut direct = vec![poison; len as usize + 2];
                let status = unsafe {
                    mech_compact_f64_into_v1(packet.as_ptr(), direct.as_mut_ptr().add(1), len)
                };
                println!("direct {label} {} {}", status.status, status.origin);
                assert_eq!(direct[0], poison);
                assert_eq!(direct[len as usize + 1], poison);
                if status.status == 0 && len != 0 {
                    let expected = unsafe { slice::from_raw_parts(data as *const u64, len as usize) };
                    assert_eq!(&direct[1..=len as usize], expected, "{label}");
                    direct.fill(poison);
                    let short = unsafe {
                        mech_compact_f64_into_v1(packet.as_ptr(), direct.as_mut_ptr().add(1), len-1)
                    };
                    assert_ne!(short.status, 0);
                } else if status.status != 0 {
                    assert!(direct.iter().all(|&word| word == poison));
                }
            }
            if owner != 0 {
                assert_eq!(unsafe { compact_runtime::mech_compact_release_owner(&mut heap, owner as *mut Owner) }, 0);
            }
        } else {
            assert_eq!(output, [u64::MAX; 6]);
        }
        println!("storage {label} {} {} {} {}",
            heap.counters.payload_requests, heap.counters.requested_payload_bytes,
            heap.counters.zeroed_bytes, heap.counters.peak_payload_bytes);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes,0);
    }
}
