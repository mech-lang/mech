//! Paired, single-threaded probe for type-directed turn optimizations.
//! All assertions apply in release. The allocator only counts requests in
//! a separate, untimed pass. A request total is not a peak memory estimate.

use mech_engine::{
    draft16::{
        Bound, Capability, Delivery, FloatOp, FloatOutput, FloatSlice, Host, Interface, Module,
        NumericBackend, Operation, Program, State, Value,
    },
    resident::ResidentBackend,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    time::Instant,
};

struct Meter;
#[global_allocator]
static ALLOCATOR: Meter = Meter;
static ENABLED: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

fn request(bytes: usize) {
    if ENABLED.load(Relaxed) {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(bytes as u64, Relaxed);
    }
}

// SAFETY: All pointer and layout arguments are forwarded unmodified to
// System. The instrumentation does not allocate or inspect the memory.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        request(l.size());
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        request(l.size());
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        request(n);
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

const RELAY: &str = include_str!("../../../examples/draft16/relay.mec");
const SENSORS: &str = include_str!("../../../examples/draft16/sensors.mec");
const WIDTH: usize = 1080;
const PAIRS: usize = 9;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Case {
    Limited,
    Open,
    Plain,
    Meters,
    Mixed,
}
impl Case {
    fn source(self) -> String {
        let (left, right) = match self {
            Self::Limited => return SENSORS.into(),
            Self::Open => return SENSORS.replace("limited", "writer"),
            Self::Plain => ("f64", "f64"),
            Self::Meters => ("m_f64", "m_f64"),
            Self::Mixed => ("m_f64", "ft_f64"),
        };
        let row = |n: usize| {
            (0..WIDTH)
                .map(|i| ((i + n) % 37).to_string())
                .collect::<Vec<_>>()
                .join(" ")
        };
        format!(
            "~a<[{left}]:1,{WIDTH}> := [{}]\n~b<[{right}]:1,{WIDTH}> := [{}]\n~total<[{left}]:1,{WIDTH}> := a\n~> tick {{\n  total = a + b\n}}",
            row(0),
            row(11)
        )
    }
    fn expected(self) -> Vec<u64> {
        if self.queue() {
            return vec![];
        }
        (0..WIDTH)
            .map(|i| {
                let a = (i % 37) as f64;
                let b = ((i + 11) % 37) as f64;
                // b * 381 is a small, exactly representable integer. Round the
                // feet-to-meters conversion once before adding the left lane.
                let b = if self == Self::Mixed {
                    (b * 381.0) / 1250.0
                } else {
                    b
                };
                (a + b).to_bits()
            })
            .collect()
    }
    fn queue(self) -> bool {
        matches!(self, Self::Limited | Self::Open)
    }
}

// Keep the existing optimized resident arithmetic kernel in both arms
// to isolate work removed above dispatch. --full also changes the kernel.
#[derive(Default)]
struct FixedKernel(ResidentBackend);
impl NumericBackend for FixedKernel {
    fn name(&self) -> &'static str {
        self.0.name()
    }
    fn execute(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        _: bool,
    ) -> Result<Option<FloatOutput>, String> {
        self.0.execute(op, left, right, true)
    }
}

struct Bench {
    program: Program,
    state: State,
    host: Host<Value>,
    case: Case,
    bound: Bound,
    full: bool,
    compile_us: u128,
    activation_us: u128,
}
impl Bench {
    fn new(case: Case, optimized: bool, full: bool) -> Self {
        let source = case.source();
        let mut program = Program::default();
        if full {
            program.set_backend(ResidentBackend::default());
        } else {
            program.set_backend(FixedKernel::default());
        }
        program.set_optimized(optimized);
        let mut host = Host::<Value>::default();
        let mut state = State::default();
        let mut imports = vec![];
        if case.queue() {
            let relay = Module::compile("relay", RELAY, &[]).unwrap();
            imports.push(Interface::decode(&relay.interface().encode().unwrap()).unwrap());
            program.link(relay).unwrap();
            host.bind(
                "cli/stdout",
                "sink",
                vec![Capability::write("line", "string")],
            )
            .unwrap();
            host.grant("sink", Operation::Write, "line", None).unwrap();
            host.set_budget(8, 8, |v| v.text().unwrap().len()).unwrap();
        }
        let start = Instant::now();
        let module = Module::compile("bench", &source, &imports).unwrap();
        let bound = module.handler_writes("tick").unwrap();
        assert_eq!(
            bound,
            match case {
                Case::Limited => Bound::Finite(8),
                Case::Open => Bound::Unknown,
                _ => Bound::ZERO,
            }
        );
        program.link(module).unwrap();
        let compile_us = start.elapsed().as_micros();
        let start = Instant::now();
        program.run("bench", &mut host, &mut state).unwrap();
        let activation_us = start.elapsed().as_micros();
        Self {
            program,
            state,
            host,
            case,
            bound,
            full,
            compile_us,
            activation_us,
        }
    }
    fn turn(&mut self) -> (u8, usize) {
        self.program
            .trigger("bench", "tick", &mut self.host, &mut self.state)
            .unwrap();
        let mut delivered = 0;
        let mut bytes = 0;
        while !self.host.pending().is_empty() {
            let outcome = self
                .host
                .dispatch(|intent| {
                    let text = intent.payload.text().unwrap();
                    assert_eq!(text.as_bytes(), &[b'1' + delivered]);
                    bytes += text.len();
                    delivered += 1;
                    Delivery::Delivered
                })
                .unwrap();
            assert_eq!(outcome, Some(Delivery::Delivered));
        }
        if self.case.queue() {
            assert_eq!((delivered, bytes), (8, 8));
        } else {
            assert_eq!(self.program.execution_stats().dispatched_lanes, WIDTH);
            black_box(self.state.get("total").unwrap());
        }
        (delivered, bytes)
    }
    fn bits(&self) -> Vec<u64> {
        if self.case.queue() {
            return vec![];
        }
        let row = self.state.get("total").unwrap().items().unwrap();
        assert_eq!(row.len(), WIDTH);
        row.iter()
            .map(|x| x.number().unwrap().as_f64().unwrap().to_bits())
            .collect()
    }
    fn measure(&mut self, n: usize) -> u128 {
        let start = Instant::now();
        for _ in 0..n {
            self.turn();
        }
        start.elapsed().as_nanos() / n as u128
    }
    fn report(&mut self, opt: bool, n: usize, mut samples: Vec<u128>) {
        ALLOCS.store(0, Relaxed);
        BYTES.store(0, Relaxed);
        ENABLED.store(true, Relaxed);
        let (delivered, bytes) = self.turn();
        ENABLED.store(false, Relaxed);
        let allocs = ALLOCS.load(Relaxed);
        let requested = BYTES.load(Relaxed);
        let s = self.host.staging_stats();
        let k = self.program.execution_stats();
        if self.case == Case::Limited && opt {
            assert_eq!(
                (s.reserved_slots, s.capacity_growths, s.commit_moves),
                (8, 0, 0)
            );
        } else if self.case.queue() {
            assert_eq!((s.reserved_slots, s.commit_moves), (0, 8));
        } else {
            assert_eq!(
                k.binary_plans,
                if opt && self.case != Case::Mixed {
                    1
                } else {
                    WIDTH
                }
            );
        }
        if !self.case.queue() {
            assert_eq!(k.hoisted_lanes + k.binary_plans, WIDTH);
            assert_eq!(k.host_lanes, 0);
        }
        let raw = samples
            .iter()
            .map(u128::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        samples.sort_unstable();
        let bound = self.bound;
        let fits = bound <= Bound::Finite(8);
        let mode = if self.full { "full" } else { "fixed-kernel" };
        println!(
            "{mode},{:?},{opt},{n},{},{},{},{},{},{allocs},{requested},{},{},{},{},{},{},{},{bound},{fits},{delivered},{bytes},{raw}",
            self.case,
            self.compile_us,
            self.activation_us,
            samples[2],
            samples[4],
            samples[6],
            s.staged_actions,
            s.reserved_slots,
            s.capacity_growths,
            s.commit_moves,
            k.binary_plans,
            k.hoisted_lanes,
            k.dispatched_lanes
        );
    }
}
fn main() {
    let full = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [arg] if arg == "--full" => true,
        _ => panic!("usage: draft16_measure [--full]"),
    };
    println!(
        "comparison,case,optimized,turns_per_sample,compile_link_us,activation_us,p25_ns,median_ns,p75_ns,allocation_requests,requested_bytes,staged_actions,reserved_slots,queue_growths,commit_moves,binary_plans,hoisted_lanes,executed_lanes,write_bound,proves_eight_slot_budget,delivered_actions,payload_bytes,raw_ns_per_turn"
    );
    for case in [
        Case::Limited,
        Case::Open,
        Case::Plain,
        Case::Meters,
        Case::Mixed,
    ] {
        let n = if case.queue() { 200 } else { 3 };
        let (mut a, mut b) = (Bench::new(case, false, full), Bench::new(case, true, full));
        for _ in 0..3 {
            a.turn();
            b.turn();
        }
        let expected = case.expected();
        assert_eq!(expected, a.bits());
        assert_eq!(expected, b.bits());
        let (mut off, mut on) = (vec![], vec![]);
        for i in 0..PAIRS {
            if i % 2 == 0 {
                off.push(a.measure(n));
                on.push(b.measure(n));
            } else {
                on.push(b.measure(n));
                off.push(a.measure(n));
            }
            assert_eq!(a.bits(), expected);
            assert_eq!(b.bits(), expected);
        }
        a.report(false, n, off);
        b.report(true, n, on);
    }
}
