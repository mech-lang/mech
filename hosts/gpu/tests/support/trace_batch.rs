//! Differential device qualification for long deterministic traces.
//! First observe the actual resident operand stream, including failing
//! prefixes. Evaluate independent chunks of those pairs on the adapter.
//! Then run fresh runtimes whose numeric executor *only* returns the device
//! results, in original order, after bitwise verification of both operands.
//! This measures lane agreement, never interactive GPU latency.
use super::*;
use mech_engine::draft16::{FloatOp, FloatOutput, FloatSlice};
use mech_gpu::draft16_gpu::GpuBackend;
use std::{cell::RefCell, rc::Rc};

struct Lane {
    op: FloatOp,
    a: f64,
    b: f64,
    value: f64,
}
struct Record(Rc<RefCell<Vec<Lane>>>);
struct Playback(Rc<RefCell<std::vec::IntoIter<Lane>>>);

impl NumericBackend for Record {
    fn name(&self) -> &'static str {
        "resident-capture"
    }
    fn execute(
        &self,
        op: FloatOp,
        a: FloatSlice<'_>,
        b: FloatSlice<'_>,
        optimized: bool,
    ) -> Result<Option<FloatOutput>, String> {
        let output = ResidentBackend::default().execute(op, a, b, optimized)?;
        let (FloatSlice::F64(a), FloatSlice::F64(b), Some(FloatOutput::F64(out))) = (a, b, &output)
        else {
            panic!("unexpected operand type")
        };
        self.0
            .borrow_mut()
            .extend(
                a.iter()
                    .zip(b)
                    .zip(out)
                    .map(|((&a, &b), &value)| Lane { op, a, b, value }),
            );
        Ok(output)
    }
}

impl NumericBackend for Playback {
    fn name(&self) -> &'static str {
        "gpu-batch-replay"
    }
    fn execute(
        &self,
        op: FloatOp,
        a: FloatSlice<'_>,
        b: FloatSlice<'_>,
        _: bool,
    ) -> Result<Option<FloatOutput>, String> {
        let (FloatSlice::F64(a), FloatSlice::F64(b)) = (a, b) else {
            panic!("unexpected operand type")
        };
        assert_eq!(a.len(), b.len());
        let mut lanes = self.0.borrow_mut();
        let out = a
            .iter()
            .zip(b)
            .map(|(x, y)| {
                let lane = lanes.next().expect("unrecorded operation");
                assert_eq!(
                    (op, x.to_bits(), y.to_bits()),
                    (lane.op, lane.a.to_bits(), lane.b.to_bits())
                );
                lane.value
            })
            .collect();
        Ok(Some(FloatOutput::F64(out)))
    }
}

#[test]
#[ignore = "full deterministic trace and bitwise device qualification in release mode"]
fn all_ekf_lanes_on_hardware() {
    for (optimized, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let lanes = Rc::new(RefCell::new(Vec::new()));
        let capture =
            GraphNumericBackend::new(Some(Box::new(Record(lanes.clone()))), optimized, optimized);
        typed_physics::trace::run(&capture, options, 4096);
        drop(capture);
        let mut lanes = Rc::into_inner(lanes).unwrap().into_inner();
        let gpu = GpuBackend::new().unwrap();
        let mut calls = 0;
        let mut checked = 0;
        for op in [FloatOp::Add, FloatOp::Sub, FloatOp::Mul, FloatOp::Div] {
            let mut pending = lanes.iter_mut().filter(|l| l.op == op);
            loop {
                let chunk: Vec<_> = pending.by_ref().take(16384).collect();
                if chunk.is_empty() {
                    break;
                }
                let left: Vec<_> = chunk.iter().map(|l| l.a).collect();
                let right: Vec<_> = chunk.iter().map(|l| l.b).collect();
                let Some(FloatOutput::F64(out)) = gpu
                    .execute(
                        op,
                        FloatSlice::F64(&left),
                        FloatSlice::F64(&right),
                        optimized,
                    )
                    .unwrap()
                else {
                    panic!("GPU did not execute {op:?}")
                };
                assert_eq!(out.len(), chunk.len());
                checked += out.len();
                calls += 1;
                for (lane, v) in chunk.into_iter().zip(out) {
                    assert_eq!(
                        lane.value.to_bits(),
                        v.to_bits(),
                        "{op:?} {} {}",
                        lane.a,
                        lane.b
                    );
                    lane.value = v;
                }
            }
        }
        assert_eq!(checked, lanes.len());
        assert_eq!(calls, gpu.device_work().0);
        eprintln!(
            "checked {} optimized={optimized} lanes={checked} GPU work={:?}",
            gpu.adapter_name(),
            gpu.device_work()
        );
        let playback = Playback(Rc::new(RefCell::new(lanes.into_iter())));
        let remaining = playback.0.clone();
        let replay = GraphNumericBackend::new(Some(Box::new(playback)), optimized, optimized);
        typed_physics::trace::run(&replay, options, 4096);
        assert_eq!(remaining.borrow().len(), 0, "unconsumed device results");
    }
}
