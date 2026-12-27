//! Standalone host for the generated array ABI. No knowledge of operations,
//! shapes or layouts. The same host links against any compiled array program.
//! stdin is the packed input frame, stdout is times (LE f64) then the result.
//! Zero samples selects a single cold call, otherwise warm up once.
use std::{
    io::{Read, Write},
    sync::Barrier,
    time::Instant,
};

unsafe extern "C" {
    fn mech_array(
        input: *const u8,
        input_bytes: usize,
        output: *mut u8,
        output_bytes: usize,
        scratch: *mut u8,
        scratch_bytes: usize,
        worker: usize,
        workers: usize,
        barrier: *const std::ffi::c_void,
    ) -> i32;
}

#[unsafe(no_mangle)]
extern "C" fn mech_array_barrier(barrier: *const std::ffi::c_void) {
    // SAFETY: the generated entry forwards the shared barrier unchanged.
    unsafe { &*barrier.cast::<Barrier>() }.wait();
}

#[unsafe(no_mangle)]
extern "C" fn mech_fused_pow(x: f64, y: f64) -> f64 {
    x.powf(y)
}

fn invoke(input: &[u8], output_bytes: usize, scratch_bytes: usize, workers: usize) -> Vec<u8> {
    let mut scratch = vec![0u8; scratch_bytes];
    let mut output = vec![0u8; output_bytes];
    let barrier = Barrier::new(workers);
    let out = output.as_mut_ptr().expose_provenance();
    let temp = scratch.as_mut_ptr().expose_provenance();
    let call = |worker| {
        // SAFETY: all three allocations stay live and disjoint through join.
        // The generated entry validates lengths and team size. Each worker
        // owns its output rows. Shared scratch reads follow team barriers.
        unsafe {
            mech_array(
                input.as_ptr(),
                input.len(),
                std::ptr::with_exposed_provenance_mut(out),
                output_bytes,
                std::ptr::with_exposed_provenance_mut(temp),
                scratch_bytes,
                worker,
                workers,
                std::ptr::from_ref(&barrier).cast(),
            )
        }
    };
    if workers == 1 {
        assert_eq!(call(0), 0, "invalid frame");
    } else {
        std::thread::scope(|team| {
            for worker in 1..workers {
                let call = &call;
                team.spawn(move || assert_eq!(call(worker), 0, "invalid frame"));
            }
            assert_eq!(call(0), 0, "invalid frame");
        });
    }
    output
}

fn main() {
    let args = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect::<Vec<usize>>();
    let &[bytes, scratch, workers, samples] = args.as_slice() else {
        panic!("expected output bytes, scratch bytes, workers, samples")
    };
    assert!((1..=64).contains(&workers) && bytes <= 1 << 29 && scratch <= 1 << 30);
    let mut input = vec![];
    std::io::stdin().read_to_end(&mut input).unwrap();
    let mut previous = (samples != 0).then(|| invoke(&input, bytes, scratch, workers));
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    for _ in 0..samples.max(1) {
        let start = Instant::now();
        let output = invoke(&input, bytes, scratch, workers);
        let elapsed = start.elapsed().as_secs_f64();
        if let Some(ref expected) = previous {
            assert!(expected == &output, "non-repeatable output");
        }
        stdout.write_all(&elapsed.to_le_bytes()).unwrap();
        previous = Some(output);
    }
    stdout.write_all(&previous.unwrap()).unwrap();
}
