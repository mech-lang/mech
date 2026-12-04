mod allocation_events;
use allocation_events::capture;
use compact_runtime::{Owner, mech_compact_release_owner};
use std::collections::BTreeMap;

#[global_allocator]
static PROBE: allocation_events::Census = allocation_events::Census;

const ORDERS: [[usize; 3]; 6] = [[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]];

fn invocation(bindings: &Bindings, order: [usize; 3]) {
    let mut packet = [u64::MAX; OUTPUT_WORDS];
    let mut local = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut local);
    let ptr = (&mut heap as *mut Heap).cast();
    // The copied benchmark wrapper supplies the exact qualified packets and Object.
    let (status, entry) = capture(|| unsafe {
        mech_compact_closed_v2(ptr, black_box(bindings.input.as_ptr()), black_box(packet.as_mut_ptr()))
    });
    assert_eq!((status.status, status.origin), (0, 0));
    let [Output::Matrix(a, _, _), Output::Matrix(r, _, _), Output::Matrix(q, _, _)] = OUTPUTS else {
        panic!("qualified projection result shape differs");
    };
    let offsets = [*a, *r, *q];
    let views = offsets.map(|at| View::try_from(&packet[at..at+6]).unwrap());
    assert!(views.iter().all(|view| view[5] != 0));
    assert!(views[0][5] != views[1][5] && views[0][5] != views[2][5] && views[1][5] != views[2][5]);
    println!("order {order:?}");
    inspect(&packet, EXPECTED);
    println!("logical {} {} {} {}",
        heap.counters.payload_requests, heap.counters.requested_payload_bytes,
        heap.counters.peak_payload_bytes, heap.counters.live_payload_bytes);
    let snapshots: [Vec<u64>; 3] = views.map(|view| {
        // A validated returned view stays live until its own owner is released.
        unsafe { slice::from_raw_parts(view[0] as *const u64, view[1] as usize) }.to_vec()
    });
    let mut still_live = [true; 3];
    let mut records = BTreeMap::new();
    let mut next_id = 0;
    let mut show_events = |phase: &str, trace: allocation_events::Trace| {
        for ev in trace.events() {
            if ev.allocate {
                let id = next_id;
                next_id += 1;
                assert!(records.insert(ev.base, (id, ev.size, ev.alignment)).is_none());
                let attached: Vec<_> = views.iter().enumerate().filter_map(|(i, view)| {
                    (view[0] >= ev.base as u64 && view[0] + view[1]*8 <= (ev.base + ev.size) as u64)
                        .then_some(i)
                }).collect();
                println!("event {phase} allocate {id} {} {} {attached:?}", ev.size, ev.alignment);
            } else {
                let (id, size, alignment) = records.remove(&ev.base).expect("known backing release");
                assert_eq!((ev.size, ev.alignment), (size, alignment));
                println!("event {phase} free {id} {size} {alignment}");
            }
        }
    };
    show_events("entry", entry);
    for index in order {
        let (status, trace) = capture(|| unsafe {
            mech_compact_release_owner(&mut heap, views[index][5] as *mut Owner)
        });
        assert_eq!(status, 0);
        let phase = format!("release-{index}");
        show_events(&phase, trace);
        still_live[index] = false;
        for (other, view) in views.iter().enumerate().filter(|(i, _)| still_live[*i]) {
            // Releasing one independent result leaves the other views readable.
            let data = unsafe { slice::from_raw_parts(view[0] as *const u64, view[1] as usize) };
            assert_eq!(data, snapshots[other]);
        }
    }
    let ((), cleanup) = capture(|| { heap.discard_private(); drop(heap); });
    show_events("cleanup", cleanup);
    assert!(records.is_empty(), "physical backing leaked");
    println!("finished");
}

fn main() {
    let mut bindings = Bindings::new();
    for order in ORDERS {
        bindings.restore();
        invocation(&bindings, order);
    }
}
