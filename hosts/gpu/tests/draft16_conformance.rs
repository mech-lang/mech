//! Exercise production code across numeric executors. The same expectations
//! are also used by the CPU-only runtime suite and the GPS/IMU replay.
#[path = "../../../src/core/tests/support/allocation_probe.rs"]
mod allocation_probe;
#[global_allocator]
static ALLOCATOR: allocation_probe::ProbeAllocator = allocation_probe::ProbeAllocator;

#[path = "../../../src/runtime/tests/support/decision_recovery.rs"]
mod decision_recovery;
#[path = "../../../src/runtime/tests/support/draft16_parity.rs"]
mod parity;
#[path = "../../../src/runtime/tests/support/queue.rs"]
mod queue;
#[cfg(all(feature = "draft16-native", feature = "draft16-gpu"))]
#[path = "support/temporal_flight.rs"]
mod temporal_flight;
#[path = "../../../src/runtime/tests/support/typed_physics.rs"]
mod typed_physics;
#[path = "../../../src/runtime/tests/support/writer_parity.rs"]
mod writer_parity;

use mech_engine::{
    draft16::{NumericBackend, Optimizations},
    resident::{GraphNumericBackend, ResidentBackend},
};

fn verify(name: &str, backend: impl Fn() -> Option<Box<dyn NumericBackend>>) {
    for (optimized, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let executor = GraphNumericBackend::new(backend(), optimized, optimized);
        assert_eq!(executor.name(), name);
        parity::quantities(&executor, options);
        parity::callbacks(&executor, options);
        writer_parity::writers(&executor, options);
        writer_parity::checked_writer_expressions(&executor, options);
        typed_physics::checked_root(&executor, options);
        typed_physics::ekf(&executor, options);
        typed_physics::trace::run(&executor, options, 4);
        typed_physics::n_body(&executor, options);
    }
}

#[test]
fn interpreter_and_resident_source_and_bytecode() {
    verify("interpreter", || None);
    verify("resident", || Some(Box::new(ResidentBackend::default())));
}

#[cfg(feature = "draft16-native")]
#[test]
fn native_source_and_bytecode() {
    verify("native", || {
        Some(Box::new(
            mech_gpu::draft16_native::NativeBackend::new().unwrap(),
        ))
    });
}

#[cfg(feature = "draft16-gpu")]
fn hardware() -> Option<Box<dyn NumericBackend>> {
    match mech_gpu::draft16_gpu::GpuBackend::new() {
        Ok(gpu) => {
            eprintln!("Testing {}", gpu.adapter_name());
            queue::ADAPTER.set(Some(gpu.adapter_name()));
            Some(Box::new(gpu))
        }
        Err(reason)
            if reason.contains("no hardware wgpu adapter")
                && std::env::var("MECH_REQUIRE_GPU").as_deref() != Ok("1") =>
        {
            eprintln!("Skipping optional hardware test. {reason}");
            None
        }
        Err(reason) => panic!("{reason}"),
    }
}

#[cfg(feature = "draft16-gpu")]
#[test]
fn gpu_source_and_bytecode() {
    if hardware().is_some() {
        verify("gpu", hardware);
    }
}

fn each_recovery_executor(probe: impl Fn(&GraphNumericBackend, Optimizations)) {
    each_numeric_executor(|_, executor, opt| probe(executor, opt));
}

fn each_numeric_executor(probe: impl Fn(&str, &GraphNumericBackend, Optimizations)) {
    let run = |name: &str, backend: Option<Box<dyn NumericBackend>>, opt: Optimizations| {
        let executor = GraphNumericBackend::new(backend, opt.lanes, opt.lanes);
        assert_eq!(executor.name(), name);
        probe(name, &executor, opt);
    };
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        run("interpreter", None, opt);
        run("resident", Some(Box::new(ResidentBackend::default())), opt);
        #[cfg(feature = "draft16-native")]
        run(
            "native",
            Some(Box::new(
                mech_gpu::draft16_native::NativeBackend::new().unwrap(),
            )),
            opt,
        );
        #[cfg(feature = "draft16-gpu")]
        if let Some(gpu) = hardware() {
            run("gpu", Some(gpu), opt);
        }
    }
}

#[test]
fn live_selection_schedules_all_executors() {
    each_recovery_executor(parity::review_composition::optional_scheduling::live_selection);
}

#[test]
fn counted_provider_stages_all_executors() {
    each_numeric_executor(|_, executor, opt| {
        writer_parity::write_evidence::repeated(executor, opt);
        writer_parity::write_evidence::repeated_failure(executor, opt);
        writer_parity::write_evidence::ordered_stage(executor, opt);
        writer_parity::write_evidence::cleanup(executor, opt);
        writer_parity::write_evidence::guarded_product(executor, opt);
        parity::composable_options::optional_positions(executor, opt);
        parity::counted_calls::arguments(executor, opt);
    });
}

#[test]
fn scheduled_writes_all_executors() {
    each_recovery_executor(writer_parity::scheduled_writes::scheduled_writes);
}

#[test]
fn quantity_powers_all_executors() {
    use parity::review_composition::quantity_powers;
    each_numeric_executor(|_, ex, opt| {
        quantity_powers::quantities(ex, opt);
        quantity_powers::ordinary(ex, opt);
        quantity_powers::failures(ex, opt);
        quantity_powers::boundaries(ex, opt);
    });
}

#[test]
fn map_keys_all_executors() {
    each_numeric_executor(|_, ex, opt| {
        parity::review_composition::quantity_keys::access(ex, opt);
        parity::review_composition::quantity_keys::mixed(ex, opt);
        parity::review_composition::quantity_keys::collision(ex, opt);
    });
}

#[test]
fn callback_contracts_survive_all_loaders() {
    each_numeric_executor(|_, executor, options| {
        parity::retained_text(executor, options);
        parity::callable_forms::check(executor, options);
        parity::callable_forms::captures(executor, options);
        writer_parity::linked_exports::check(executor, options);
        writer_parity::host_callbacks::check(executor, options);
        writer_parity::write_evidence::check(executor, options);
        writer_parity::write_evidence::choice(executor, options);
        writer_parity::write_evidence::checked_target(executor, options);
        writer_parity::provider_mutations::ordered(executor, options);
        writer_parity::provider_mutations::guards(executor, options);
        writer_parity::provider_mutations::retry(executor, options);
        writer_parity::provider_mutations::aliases(executor, options);
        writer_parity::provider_mutations::captures(executor, options);
        parity::review_composition::checked_activations::inactive_quantity_updates(
            executor, options,
        );
        parity::counted_calls::counted(executor, options);
        parity::counted_calls::live(executor, options);
        parity::counted_calls::recover(executor, options);
        parity::review_composition::checked_activations::recursive_observation(executor, options);
    });
}

#[test]
fn record_receivers_all_executors() {
    use parity::review_composition::numeric_receivers;
    each_numeric_executor(|_, ex, opt| {
        numeric_receivers::complex(ex, opt);
        numeric_receivers::integral(ex, opt);
        numeric_receivers::exact_product(ex, opt);
        numeric_receivers::reduced_scale(ex, opt);
    });
}

#[test]
fn live_float_edges_all_executors() {
    each_numeric_executor(|name, executor, opt| {
        parity::review_composition::check_refined_comparisons(executor, opt);
        parity::review_composition::check_imaginary_peers(executor, opt);
        parity::review_composition::check_remainder(executor, opt);
        parity::review_composition::check_float_edges(executor, opt);
        parity::review_composition::promotion_parity::check_live_receivers(executor, opt);
        parity::review_composition::promotion_parity::zero_rows(executor, opt);
        parity::review_composition::promotion_parity::zero_operations(executor, opt);
        parity::review_composition::check_float_stores(executor, opt);
        parity::review_composition::check_rational_limits(executor, opt);
        parity::review_composition::check_exact_aggregate_stores(executor, opt);
        parity::review_composition::literal_units::receivers(executor, opt);
        parity::review_composition::literal_units::tuple_positions(executor, opt);
        eprintln!("float boundaries {name} optimized={} passed", opt.lanes);
    });
}

#[test]
fn unit_and_shape_boundaries_all_executors() {
    use parity::review_composition::*;
    each_numeric_executor(|name, executor, opt| {
        size_identity::check_fixed_strips(executor, opt);
        size_identity::check_opaque_order(executor, opt);
        size_identity::check_opaque_receiver(executor, opt);
        size_identity::check_size_intervals(executor, opt);
        size_identity::check_live_strips(executor, opt);
        size_identity::check_substitutions(executor, opt);
        size_identity::check_independent(executor, opt);
        size_identity::check_fixed_consumer(executor, opt);
        size_identity::check_selected_call(executor, opt);
        size_identity::check_same_version(executor, opt);
        eprintln!(
            "filtered dot {name} optimized={} {:?}",
            opt.lanes,
            executor.stats()
        );
        scale_width(executor, opt);
        promotion_parity::unit_expressions(executor, opt);
        promotion_parity::normalized_rows(executor, opt);
        promotion_parity::receiver_units(executor, opt);
        catalog_parity::collections(executor, opt);
        catalog_parity::suffixes(executor, opt);
        promotion_parity::receiving_unit(executor, opt);
        eprintln!(
            "unit and shape boundaries {name} optimized={} final live sum {:?}",
            opt.lanes,
            executor.stats()
        );
    });
}

#[test]
fn decimal_steps_all_executors() {
    each_numeric_executor(|_, executor, opt| {
        typed_physics::decimals::models(executor, opt);
        typed_physics::decimals::particles(executor, opt);
    });
}

#[test]
fn explicit_measurements_all_executors() {
    use parity::review_composition::measurements;
    each_numeric_executor(|name, executor, opt| {
        measurements::temperatures(executor, opt);
        measurements::frames_and_rates(executor, opt);
        measurements::angles(executor, opt);
        measurements::levels(executor, opt);
        measurements::preconditions(executor, opt);
        measurements::live(executor, opt);
        eprintln!(
            "decoded amplitude retry {name} optimized={} {:?}",
            opt.lanes,
            executor.stats()
        );
    });
}

#[test]
fn shared_trigger_all_executors() {
    each_numeric_executor(|name, executor, opt| {
        parity::review_composition::checked_activations::same_event(executor, opt);
        eprintln!("shared trigger {name} optimized={}", opt.lanes);
    });
}

#[test]
fn dynamic_payloads_all_executors() {
    each_numeric_executor(|name, executor, opt| {
        parity::review_composition::namespace_parity::dynamic_payloads(executor, opt);
        eprintln!("dynamic payloads {name} optimized={}", opt.lanes);
    });
}

#[test]
fn structural_match_all_executors() {
    each_numeric_executor(|name, executor, opt| {
        parity::review_composition::namespace_parity::structural_match(executor, opt);
        eprintln!("structural match {name} optimized={}", opt.lanes);
    });
}

#[test]
fn matrix_positions_all_executors() {
    use parity::review_composition::{check_initial_version, matrix_lanes};
    each_numeric_executor(|name, executor, opt| {
        matrix_lanes::coordinates(executor, opt);
        matrix_lanes::filtered_positions(executor, opt);
        matrix_lanes::snapshot_pairs(executor, opt);
        matrix_lanes::collection_counts(executor, opt);
        check_initial_version(executor, opt);
        eprintln!(
            "matrix positions {name} optimized={} {:?}",
            opt.lanes,
            executor.stats()
        );
    });
}

#[test]
fn interval_membership_all_executors() {
    each_numeric_executor(|name, executor, opt| {
        parity::review_composition::interval_arguments::membership(executor, opt);
        eprintln!(
            "interval membership {name} optimized={} {:?}",
            opt.lanes,
            executor.stats()
        );
    });
}

#[test]
fn dependent_intervals_all_executors() {
    use parity::review_composition::interval_arguments as intervals;
    each_numeric_executor(|_, executor, opt| {
        intervals::forwarded(executor, opt);
        intervals::local_index(executor, opt);
        intervals::scalar(executor, opt);
        intervals::results(executor, opt);
        intervals::live_return(executor, opt);
        intervals::result_to_argument(executor, opt);
        intervals::width_alias(executor, opt);
        intervals::selected_guard(executor, opt);
        intervals::live_width(executor, opt);
        intervals::retained_argument(executor, opt);
        intervals::updated_argument(executor, opt);
    });
}

#[test]
fn selected_argument_checks_all_executors() {
    use parity::review_composition::selected_arguments;
    each_numeric_executor(|_, executor, opt| {
        selected_arguments::selected(executor, opt);
        selected_arguments::conditional_store(executor, opt);
    });
}

#[test]
fn retained_interval_checks_all_executors() {
    use parity::review_composition::retained_intervals as intervals;
    each_numeric_executor(|_, executor, opt| {
        intervals::retained(executor, opt);
        intervals::overwritten(executor, opt);
        intervals::candidate(executor, opt);
        intervals::seed(executor, opt);
        writer_parity::retained_interval_writes(executor, opt);
    });
}

#[test]
fn successful_integer_domains_all_executors() {
    use parity::review_composition::promotion_parity;
    each_numeric_executor(|_, executor, opt| {
        promotion_parity::bounds(executor, opt);
        promotion_parity::live_bounds(executor, opt);
        promotion_parity::interval_endpoints(executor, opt);
        promotion_parity::receiver_intervals(executor, opt);
        promotion_parity::live_interval(executor, opt);
        promotion_parity::checked_index_guards(executor, opt);
        promotion_parity::reference_dimensions(executor, opt);
        promotion_parity::measurement_roles(executor, opt);
    });
}

#[cfg(feature = "draft16-gpu")]
#[test]
fn typed_gpu_turn_commits_only_after_successful_readback() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let Some(gpu) = hardware() else { return };
        let executor = GraphNumericBackend::new(Some(gpu), opt.lanes, opt.lanes);
        writer_parity::typed_turn_after_readback(&executor, opt);
    }
}

#[test]
fn ieee_intermediates_all_executors() {
    use parity::review_composition::ieee_intermediates;
    each_numeric_executor(|name, ex, opt| {
        ieee_intermediates::checked_logistic(ex, opt);
        ex.reset_stats();
        if name == "gpu" {
            ieee_intermediates::unsupported_ieee_logistic(ex, opt);
        } else {
            ieee_intermediates::ieee_logistic(ex, opt);
            ieee_intermediates::ieee_arithmetic(ex, opt);
        }
        eprintln!("{name} {opt:?} IEEE logistic {:?}", ex.stats());
    });
}

#[test]
fn suspended_resume_guard_all_executors() {
    each_recovery_executor(parity::review_composition::suspension::resume_guard);
}

#[test]
fn suspended_ticket_all_executors() {
    each_numeric_executor(|name, executor, opt| {
        parity::review_composition::suspension::saved_ticket(executor, opt);
        eprintln!("{name} {opt:?} saved ticket {:?}", executor.stats());
    });
}

#[test]
fn measured_continuations_all_executors() {
    use parity::review_composition::suspension;
    each_numeric_executor(|name, executor, opt| {
        suspension::measured(executor, opt);
        suspension::local_steps(executor, opt);
        // Each load resets the counters. Read the arithmetic probe before
        // exact rational checks replace its sample.
        eprintln!("{name} {opt:?} suspended sum {:?}", executor.stats());
        suspension::guarded_units(executor, opt);
        suspension::checked_resume(executor, opt);
        suspension::rational_resume(executor, opt);
        eprintln!("{name} {opt:?} rational conversion {:?}", executor.stats());
    });
}

#[test]
fn owner_and_selector_versions_all_executors() {
    use parity::review_composition::{ownership_parity, specialization_parity, suspension};
    each_numeric_executor(|name, executor, opt| {
        suspension::held_row(executor, opt);
        suspension::changed_row(executor, opt);
        ownership_parity::selected_transfers(executor, opt);
        ownership_parity::owner_iterations(executor, opt);
        specialization_parity::live_aliases(executor, opt);
        parity::composable_options::counted_options(executor, opt);
        specialization_parity::table_results(executor, opt);
        eprintln!("{name} {opt:?} returned table {:?}", executor.stats());
        specialization_parity::saved_selector(executor, opt);
        eprintln!("{name} {opt:?} saved selector {:?}", executor.stats());
    });
}

#[test]
fn checked_call_boundaries() {
    use parity::review_composition::*;
    each_numeric_executor(|name, executor, opt| {
        parity::platform_composition::check(executor, opt);
        tick_publication(executor, opt);
        matrix_lanes::dynamic(executor, opt);
        matrix_lanes::rectangles(executor, opt);
        matrix_lanes::rollback(executor, opt);
        matrix_lanes::singletons(executor, opt);
        matrix_lanes::components(executor, opt);
        matrix_lanes::late_failure(executor, opt);
        matrix_lanes::large_broadcast(executor, opt);
        scaled_arguments::evidence(executor, opt);
        scaled_arguments::scaled_stores(executor, opt);
        scaled_arguments::owned_argument(executor, opt);
        scaled_arguments::whole_entries(executor, opt);
        promotion_parity::domains(executor, opt);
        promotion_parity::precision(executor, opt);
        promotion_parity::quantities(executor, opt);
        promotion_parity::comparisons(executor, opt);
        promotion_parity::broadcasts(executor, opt);
        promotion_parity::live_widths(executor, opt);
        promotion_parity::rounding(executor, opt);
        catalog_parity::calls(executor, opt);
        namespace_parity::enumerations(executor, opt);
        namespace_parity::constructors(executor, opt);
        namespace_parity::payload_limits(executor, opt);
        namespace_parity::selections(executor, opt);
        namespace_parity::reexports(executor, opt);
        namespace_parity::fences(executor, opt);
        namespace_parity::source_names(executor, opt);
        namespace_parity::scopes(executor, opt);
        namespace_parity::private_results(executor, opt);
        namespace_parity::navigation(executor, opt);
        namespace_parity::families(executor, opt);
        namespace_parity::identities(executor, opt);
        namespace_parity::refinement_identity(executor, opt);
        namespace_parity::arguments(executor, opt);
        writer_parity::linked_exports::owners(executor, opt);
        writer_parity::provider_mutations::forwarded(executor, opt);
        eprintln!(
            "{name} {opt:?} decoded forwarded provider {:?}",
            executor.stats()
        );
        declaration_identity::kind_arguments(executor, opt);
        declaration_identity::imported_kinds(executor, opt);
        declaration_identity::returned_kind(executor, opt);
        declaration_identity::nominal_kinds(executor, opt);
        lexical_constants::nested_constants(executor, opt);
        lexical_constants::nested_text(executor, opt);
        lexical_constants::named_capture(executor, opt);
        lexical_constants::imported_capture(executor, opt);
        eprintln!("{name} {opt:?} decoded captured row {:?}", executor.stats());
        specialization_parity::aliases(executor, opt);
        specialization_parity::dependent(executor, opt);
        specialization_parity::higher_order(executor, opt);
        specialization_parity::collection_results(executor, opt);
        specialization_parity::observe(executor, opt);
        specialization_parity::variance(executor, opt);
        specialization_parity::labels(executor, opt);
        specialization_parity::indices(executor, opt);
        specialization_parity::recursive_entries(executor, opt);
        writer_parity::named_arguments(executor, opt);
        check_revised_baseline(executor, opt);
        check_tick_result(executor, opt);
        check_opaque_results(executor, opt);
        check_complex_quantities(executor, opt);
        check_quantity_receivers(executor, opt);
        check_host_scaling(executor, opt);
        check_unit_declarations(executor, opt);
        check_fixed_receiver(executor, opt);
        check_wildcard_axis(executor, opt);
        check_dependent_result(executor, opt);
        check_rectangular_witnesses(executor, opt);
        check_optional_rectangle(executor, opt);
        check_tuple_extents(executor, opt);
        check_nested_receiver(executor, opt);
        check_optional_extents(executor, opt);
        check_quotient_kinds(executor, opt);
        check_closed_rationals(executor, opt);
        check_initial_version(executor, opt);
        check_signed_division(executor, opt);
        check_proven_ranges(executor, opt);
        check_scalar_witness(executor, opt);
        check_computed_witnesses(executor, opt);
        check_result_equations(executor, opt);
        check_selected_sizes(executor, opt);
        check_exact_scaling(executor, opt);
        check_callback_in_selector(executor, opt);
        check_boolean_table_cell(executor, opt);
        eprintln!(
            "checked call boundaries {name} optimized={} passed, final table division {:?}",
            opt.lanes,
            executor.stats()
        );
    });
}

fn full_trace(backend: impl Fn() -> Option<Box<dyn NumericBackend>>) {
    for (optimized, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let executor = GraphNumericBackend::new(backend(), optimized, optimized);
        typed_physics::trace::run(&executor, options, 4096);
    }
}

#[test]
#[ignore = "full 4,096-frame qualification, run in release mode"]
fn full_trace_resident() {
    full_trace(|| Some(Box::new(ResidentBackend::default())))
}

#[test]
#[ignore = "full 4,096-frame qualification, run in release mode"]
fn full_trace_interpreter() {
    full_trace(|| None)
}

#[cfg(feature = "draft16-native")]
#[test]
#[ignore = "full 4,096-frame qualification, run in release mode"]
fn full_trace_native() {
    full_trace(|| {
        Some(Box::new(
            mech_gpu::draft16_native::NativeBackend::new().unwrap(),
        ))
    })
}

#[cfg(feature = "draft16-gpu")]
#[test]
#[ignore = "requires a hardware adapter and synchronous scalar device readbacks"]
fn full_trace_gpu() {
    full_trace(|| Some(Box::new(mech_gpu::draft16_gpu::GpuBackend::new().unwrap())))
}

#[cfg(feature = "draft16-gpu")]
#[path = "support/trace_batch.rs"]
mod trace_batch;

/// Keep latency experiments separate from the hardware arithmetic gate.
/// Run this test alone on an idle machine. Retain every measured duration.
#[test]
#[cfg(all(feature = "draft16-native", feature = "draft16-gpu"))]
#[ignore = "single-filter synchronous timing, requires hardware"]
fn single_filter_latency() {
    use std::time::Duration;
    const WARMUP: usize = 4;
    const SAMPLES: usize = 100;
    let measure = |backend: Option<Box<dyn NumericBackend>>| {
        let executor = GraphNumericBackend::new(backend, true, true);
        let mut times = Vec::with_capacity(WARMUP + SAMPLES);
        typed_physics::trace::run_frames(
            &executor,
            Optimizations::ALL,
            WARMUP + SAMPLES,
            Some(&mut times),
        );
        let times = &mut times[WARMUP..];
        assert_eq!(times.len(), SAMPLES);
        let name = executor.name();
        let stats = executor.stats();
        if name == "gpu" {
            assert_eq!(stats.device_readbacks, stats.dispatched_kernels);
            assert!(stats.device_readbacks > 0);
        }
        for (i, t) in times.iter().enumerate() {
            eprintln!("frame,{name},{},{}", i + WARMUP + 1, t.as_nanos());
        }
        times.sort_unstable();
        let percentile = |p: usize| times[(SAMPLES * p).div_ceil(100) - 1];
        let misses = times
            .iter()
            .filter(|&&t| t > Duration::from_millis(50))
            .count();
        eprintln!(
            "{name} p50={:?} p95={:?} p99={:?} max={:?} misses={misses}/{SAMPLES}",
            percentile(50),
            percentile(95),
            percentile(99),
            percentile(100)
        );
    };
    measure(None);
    measure(Some(Box::new(ResidentBackend::default())));
    measure(Some(Box::new(
        mech_gpu::draft16_native::NativeBackend::new().unwrap(),
    )));
    let gpu = mech_gpu::draft16_gpu::GpuBackend::new().unwrap();
    eprintln!("Testing {}", gpu.adapter_name());
    measure(Some(Box::new(gpu)));
}
