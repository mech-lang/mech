//! Exercise actual device readers, including the interval in which only
//! outstanding submissions keep a retired source alive.
use super::*;
use crate::execution_plan::test_execution_plan;
use wgpu::util::DeviceExt;

#[test]
#[ignore = "requires a native wgpu adapter and real queue submissions"]
fn retired_device_storage_waits_for_the_last_submitted_reader() {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .expect("this qualification needs a wgpu adapter");
    let info = adapter.get_info();
    eprintln!("reader qualification on {} ({:?})", info.name, info.backend);
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("Mech physical reader qualification"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
        },
        None,
    ))
    .unwrap();

    let planned = PlannedGpuExecution::from_execution(
        test_execution_plan(2),
        gpu_memory_limits(&device.limits()),
    )
    .unwrap();
    let object = planned.binding_object(0).unwrap();
    let mut memory = planned.managed_memory().unwrap();
    let domain = memory.domain.clone();
    let bytes = [11_u8, 22, 33, 44, 55, 66, 77, 88];
    let size = bytes.len() as u64;
    let source = memory
        .register_device_buffer(
            object,
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("retiring input"),
                contents: &bytes,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            }),
            size,
        )
        .unwrap();
    let handle = source.allocation_handle();
    let prepared = memory.prepare_submission(&[object], &[]).unwrap();
    let mut tracker = DeviceSubmissionTracker::new(2).unwrap();
    tracker.observe_device_loss(&device);

    // Readback buffers belong to the test observer and stay live until mapped.
    let submit = |tracker: &mut DeviceSubmissionTracker| {
        let output = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("observer readback"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let hold = memory.begin_prepared_submission(&prepared).unwrap();
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(source.buffer(), 0, &output, 0, size);
        let batch = tracker.reserve_batch(core::iter::once(hold)).unwrap();
        batch.record_submitted(queue.submit(Some(encoder.finish())));
        output
    };
    let first = submit(&mut tracker);
    // Observe the first serial but defer its accounting until the second
    // submission is outstanding. No timing assumption about the GPU is needed.
    tracker.wait_for_submitted(&device).unwrap();
    let second = submit(&mut tracker);
    assert_eq!(memory.allocations()[0].submission_pins, 2);
    drop(source);
    memory.close().unwrap();
    drop(memory);
    tracker.reap().unwrap();

    assert!(tracker.has_pending());
    assert_eq!(domain.collect_retired().unwrap(), 0);
    let remaining = domain.allocation_observations();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].handle, handle);
    assert_eq!(remaining[0].state, mech_core::OwnedAllocationState::Retired);
    assert_eq!(remaining[0].device_owner_pins, 0);
    assert_eq!(remaining[0].submission_pins, 1);
    assert_eq!(domain.ledger().in_flight_device_bytes, size);

    tracker.wait_for_submitted(&device).unwrap();
    assert!(!tracker.device_was_lost());
    tracker.reap().unwrap();
    assert!(!tracker.has_pending());
    assert_eq!(domain.ledger().in_flight_device_bytes, 0);
    assert_eq!(domain.collect_retired().unwrap(), 1);
    assert!(domain.allocation_observations().is_empty());

    for output in [first, second] {
        let slice = output.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            sender.send(result).unwrap();
        });
        device.poll(wgpu::Maintain::Wait);
        receiver.recv().unwrap().unwrap();
        assert_eq!(&*slice.get_mapped_range(), &bytes);
        output.unmap();
    }
}
