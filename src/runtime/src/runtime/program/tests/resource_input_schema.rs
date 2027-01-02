//! Provider schemas retain their lifetimes, bounds, and actual observation geometry.
use super::*;
use mech_core::{
    DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
    DimensionParameterOrigin, FloatWidth, SchemaDraft, SchemaTableBuilder,
    snapshot::{F64Bits, SnapshotValidationContext, ValueDraft},
};

const SOURCE: &str = "@typed := test://typed/value{:read(data)}\nsample := @typed/data\nsample\n";

#[derive(Clone, Copy)]
enum Axis {
    Fixed(u64),
    InferredWidth,
    Parameter(DimensionLifetime, u64),
}

fn planned(rows: u64, columns: u64, axes: [Axis; 2]) -> Value {
    let cells = (0..rows * columns)
        .map(|i| ValueDataDraft::F64(F64Bits::from_f64(i as f64 + 0.5)))
        .collect();
    planned_matrix(
        rows,
        columns,
        axes,
        SchemaBody::FloatingPoint(FloatWidth::W64),
        cells,
    )
}

fn planned_matrix(
    rows: u64,
    columns: u64,
    axes: [Axis; 2],
    element: SchemaBody,
    cells: Box<[ValueDataDraft]>,
) -> Value {
    let mut parameters = Vec::new();
    let dimensions = axes
        .into_iter()
        .map(|axis| match axis {
            Axis::Fixed(extent) => DimensionExpr::Constant(extent),
            Axis::InferredWidth => {
                let id = DimensionParameterId::new(parameters.len() as u32);
                parameters.push(DimensionParameterDeclaration {
                    id,
                    origin: DimensionParameterOrigin::Inferred,
                    lifetime: DimensionLifetime::Turn,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound: None,
                });
                DimensionExpr::Parameter(id)
            }
            Axis::Parameter(lifetime, upper) => {
                let id = DimensionParameterId::new(parameters.len() as u32);
                parameters.push(DimensionParameterDeclaration {
                    id,
                    origin: DimensionParameterOrigin::Explicit,
                    lifetime,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound: Some(DimensionExpr::Constant(upper)),
                });
                DimensionExpr::Parameter(id)
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let mut schemas = SchemaTableBuilder::new();
    let schema = schemas
        .insert(
            SchemaDraft {
                body: SchemaBody::Matrix {
                    element: Box::new(element),
                    dimensions,
                },
                dimension_parameters: parameters.into_boxed_slice(),
            }
            .finalize()
            .unwrap(),
        )
        .unwrap();
    let built = schemas.finish().unwrap();
    let schema = built.resolve(schema).unwrap();
    let shape =
        mech_core::shape_for_resolved_extents(built.table.get(schema).unwrap(), &[rows, columns])
            .unwrap();
    ValueDraft {
        schema,
        shape_values: shape.parameter_values().to_vec().into_boxed_slice(),
        data: ValueDataDraft::Matrix(cells),
    }
    .finalize(&SnapshotValidationContext::new(&built.table))
    .unwrap()
}

#[derive(Debug)]
struct SchemaProvider {
    planned: Value,
    reads: Arc<AtomicUsize>,
}
impl RuntimeResourceProvider for SchemaProvider {
    fn scheme(&self) -> &str {
        "test"
    }
    fn base_uris(&self) -> Vec<String> {
        vec!["test://typed/value".to_owned()]
    }
    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(crate::resource_observation_contract())
    }
    fn plan_read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        Ok(self.planned.clone())
    }
    fn versioned_event(&self, req: &RuntimeResourceReadRequest) -> Option<(&str, &str)> {
        (req.path == "data" && self.planned.option_view().is_some()).then_some(("main", "gps"))
    }

    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        Ok(self.planned.clone())
    }
}
fn configured(value: Value, reads: Arc<AtomicUsize>) -> crate::MechRuntime {
    let mut result = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .input_driver(ResidentTestInputDriver)
        .build()
        .unwrap();
    result
        .register_resource_provider(Box::new(SchemaProvider {
            planned: value,
            reads,
        }))
        .unwrap();
    let subject = result.runtime_context().unwrap().subject;
    result
        .grant_capability(Arc::new(BasicCapability::from_keys(
            CapabilityId(90_150),
            subject,
            "test://typed/value/data",
            ["read"],
        )))
        .unwrap();
    result
}
fn loaded(value: Value, source: &str, decoded: bool) -> (crate::MechRuntime, Arc<AtomicUsize>) {
    let reads = Arc::new(AtomicUsize::new(0));
    let mut result = configured(value.clone(), Arc::clone(&reads));
    result
        .load_source_program(source, crate::ResidentDurabilityPolicy::Retained)
        .unwrap();
    if decoded {
        let ActiveProgramExecution::ResidentExternal(execution) = &result.active_program else {
            panic!()
        };
        let bytes = encode_program_artifact_bytecode_v1(&execution.artifact).unwrap();
        result = configured(value, Arc::clone(&reads));
        result
            .load_bytecode_program(&bytes, crate::ResidentDurabilityPolicy::Retained)
            .unwrap();
    }
    (result, reads)
}
fn packet(rows: usize, columns: usize) -> crate::RuntimeHostInput {
    crate::RuntimeHostInput::single(
        RuntimeHostInputSource::new("test://typed/value", "data").unwrap(),
        RuntimeHostInputValue::F64Matrix {
            rows,
            columns,
            values: (0..rows * columns).map(|i| i as f64 + 0.5).collect(),
        },
    )
}
fn submit(runtime: &mut crate::MechRuntime, rows: usize, columns: usize) {
    runtime.ingress().submit(packet(rows, columns)).unwrap();
}
fn output(runtime: &crate::MechRuntime) -> Value {
    runtime
        .program_output_value()
        .unwrap()
        .unwrap()
        .value()
        .clone()
}
fn assert_same_output(runtime: &crate::MechRuntime, expected: &Value) {
    let actual = output(runtime);
    assert_eq!(actual.schema_key(), expected.schema_key());
    assert_eq!(actual.shape(), expected.shape());
    assert_eq!(
        actual.value_hash(&actual.schemas().unwrap()).unwrap(),
        expected.value_hash(&expected.schemas().unwrap()).unwrap()
    );
}
fn execution(runtime: &crate::MechRuntime) -> &ResidentExternalExecution {
    let ActiveProgramExecution::ResidentExternal(execution) = &runtime.active_program else {
        panic!()
    };
    execution
}
fn accept(runtime: &mut crate::MechRuntime, rows: usize, columns: usize) {
    submit(runtime, rows, columns);
    expect_accepted(runtime, rows, columns);
}
fn expect_accepted(runtime: &mut crate::MechRuntime, rows: usize, columns: usize) {
    assert!(matches!(
        runtime.drain_resident_host_inputs(1).unwrap().turn,
        Some(crate::ResidentExternalTurnOutcome::Accepted { .. })
    ));
    let actual = output(runtime);
    assert_eq!(canonical_matrix_shape(&actual), (rows, columns));
    assert_eq!(
        canonical_f64_matrix(&actual),
        (0..rows * columns)
            .map(|i| i as f64 + 0.5)
            .collect::<Vec<_>>()
    );
    let fact = &execution(runtime)
        .coordinator
        .input_facts()
        .last()
        .unwrap()
        .1
        .facts[0];
    assert_eq!(canonical_matrix_shape(&fact.value), (rows, columns));
    assert_eq!(fact.shape, *fact.value.shape());
}
fn reject_geometry(runtime: &mut crate::MechRuntime, rows: usize, columns: usize) {
    let prior = output(runtime);
    let epoch = execution(runtime).coordinator.instance().published_epoch();
    submit(runtime, rows, columns);
    assert!(runtime.drain_resident_host_inputs(1).is_err());
    assert_eq!(
        execution(runtime).coordinator.instance().published_epoch(),
        epoch
    );
    assert_same_output(runtime, &prior);
}

fn correct_geometry(rt: &mut crate::MechRuntime, rows: usize, columns: usize) {
    // Admission restores invalid input to the head of the queue.
    // Replace only that source's packet before retrying.
    assert_eq!(rt.pending_host_input_count().unwrap(), 1);
    rt.ingress().submit_latest(packet(rows, columns)).unwrap();
    expect_accepted(rt, rows, columns);
    assert_eq!(rt.pending_host_input_count().unwrap(), 0);
}

#[test]
fn resource_schema_planning_preserves_identity_lifetimes_and_bounds() {
    for axes in [
        [Axis::Fixed(1), Axis::InferredWidth],
        [Axis::Fixed(1), Axis::Fixed(2)],
        [Axis::Fixed(1), Axis::Parameter(DimensionLifetime::Turn, 8)],
        [
            Axis::Fixed(1),
            Axis::Parameter(DimensionLifetime::Activation, 8),
        ],
        [
            Axis::Parameter(DimensionLifetime::Activation, 3),
            Axis::Parameter(DimensionLifetime::Turn, 8),
        ],
    ] {
        let planned = planned(1, 2, axes);
        for decoded in [false, true] {
            let (runtime, reads) = loaded(planned.clone(), SOURCE, decoded);
            let execution = execution(&runtime);
            assert_eq!(execution.coordinator.instance().plan.inputs.len(), 1);
            let input = &execution.coordinator.instance().plan.inputs[0];
            let actual = execution.artifact.schemas().get(input.schema).unwrap();
            let expected_schemas = planned.schemas().unwrap();
            let expected = expected_schemas.get(planned.schema()).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(actual.key(), planned.schema_key());
            assert_eq!(reads.load(Ordering::SeqCst), 0);
        }
    }
}

#[test]
fn resource_schema_turn_observations_retain_actual_shapes_in_source_and_bytecode() {
    for decoded in [false, true] {
        let (mut runtime, reads) = loaded(
            planned(
                1,
                0,
                [Axis::Fixed(1), Axis::Parameter(DimensionLifetime::Turn, 8)],
            ),
            SOURCE,
            decoded,
        );
        let baseline_reads = reads.load(Ordering::SeqCst);
        for width in [3, 1, 8, 1] {
            accept(&mut runtime, 1, width);
        }
        assert_eq!(reads.load(Ordering::SeqCst), baseline_reads);
        reject_geometry(&mut runtime, 1, 9);
    }
}

#[test]
fn resource_schema_fixed_and_activation_axes_reject_geometry_changes() {
    for axes in [
        [Axis::Fixed(1), Axis::Fixed(2)],
        [
            Axis::Fixed(1),
            Axis::Parameter(DimensionLifetime::Activation, 8),
        ],
    ] {
        for decoded in [false, true] {
            let (mut runtime, _) = loaded(planned(1, 2, axes), SOURCE, decoded);
            accept(&mut runtime, 1, 2);
            reject_geometry(&mut runtime, 1, 3);
        }
    }
}

#[test]
fn resource_schema_mixed_axes_keep_activation_extent_and_allow_turn_changes() {
    for decoded in [false, true] {
        for bad_shape in [(3, 1), (2, 9)] {
            let axes = [
                Axis::Parameter(DimensionLifetime::Activation, 3),
                Axis::Parameter(DimensionLifetime::Turn, 8),
            ];
            let (mut runtime, _) = loaded(planned(2, 0, axes), SOURCE, decoded);
            for width in [3, 1, 8, 1] {
                accept(&mut runtime, 2, width);
            }
            reject_geometry(&mut runtime, bad_shape.0, bad_shape.1);
        }
    }
}

#[test]
fn resource_schema_mixed_axes_preserve_activation_width_across_numeric_checks() {
    for decoded in [false, true] {
        let axes = [
            Axis::Parameter(DimensionLifetime::Turn, 8),
            Axis::Parameter(DimensionLifetime::Activation, 3),
        ];
        let (mut runtime, _) = loaded(planned(1, 2, axes), SOURCE, decoded);
        for height in [3, 1, 8] {
            accept(&mut runtime, height, 2);
        }
        reject_geometry(&mut runtime, 3, 1);
        correct_geometry(&mut runtime, 2, 2);
        reject_geometry(&mut runtime, 9, 2);
    }
}

#[test]
fn resource_schema_rejected_turn_keeps_published_value_and_accepts_next_shape() {
    let source = "+> sequence\n@typed := test://typed/value{:read(data)}\nsample := @typed/data\nsafe! := sequence/length(sample) <= 3u64\nsample\n";
    for decoded in [false, true] {
        let (mut runtime, reads) = loaded(
            planned(
                1,
                0,
                [Axis::Fixed(1), Axis::Parameter(DimensionLifetime::Turn, 8)],
            ),
            source,
            decoded,
        );
        accept(&mut runtime, 1, 2);
        let prior = output(&runtime);
        let epoch = execution(&runtime).coordinator.instance().published_epoch();
        submit(&mut runtime, 1, 4);
        assert!(matches!(
            runtime.drain_resident_host_inputs(1).unwrap().turn,
            Some(crate::ResidentExternalTurnOutcome::Rejected { .. })
        ));
        assert_same_output(&runtime, &prior);
        assert_eq!(
            execution(&runtime).coordinator.instance().published_epoch(),
            epoch
        );
        let fact = &execution(&runtime)
            .coordinator
            .input_facts()
            .last()
            .unwrap()
            .1
            .facts[0];
        assert_eq!(canonical_matrix_shape(&fact.value), (1, 4));
        assert_eq!(fact.shape, *fact.value.shape());
        accept(&mut runtime, 1, 1);
        assert_eq!(reads.load(Ordering::SeqCst), 0);
    }
}

const SAMPLE_SOURCE: &str = "+> sequence\n@typed := test://typed/value{:read(data)}\nobserved := @typed/data\n~selected := 0u64\n~> tick { selected = sequence/length(observed) }\nselected\n";
fn sample(runtime: &mut crate::MechRuntime, width: usize) {
    submit(runtime, 1, width);
    assert!(
        runtime
            .drain_resident_host_inputs(1)
            .unwrap()
            .turn
            .is_none()
    );
}
fn assert_count(runtime: &crate::MechRuntime, expected: u64) {
    assert!(matches!(output(runtime).data(), ValueData::U64(actual) if *actual == expected));
}
fn assert_last_fact_width(runtime: &crate::MechRuntime, width: usize) {
    let fact = &execution(runtime)
        .coordinator
        .input_facts()
        .last()
        .unwrap()
        .1
        .facts[0];
    assert_eq!(canonical_matrix_shape(&fact.value), (1, width));
    assert_eq!(fact.shape, *fact.value.shape());
}
#[test]
fn resource_schema_compatible_replacement_migrates_latest_turn_geometry() {
    let planned = planned(
        1,
        0,
        [Axis::Fixed(1), Axis::Parameter(DimensionLifetime::Turn, 8)],
    );
    let (mut previous, _) = loaded(planned.clone(), SAMPLE_SOURCE, false);
    sample(&mut previous, 3);
    previous.step_active_program().unwrap();
    assert_count(&previous, 3);
    let (mut replacement, reads) = loaded(planned, SAMPLE_SOURCE, true);
    let baseline_reads = reads.load(Ordering::SeqCst);
    replacement
        .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
        .unwrap();
    // No new host packet: the replacement must use the migrated width-three
    // observation rather than its width-zero representative planning value.
    replacement.step_active_program().unwrap();
    assert_count(&replacement, 3);
    assert_last_fact_width(&replacement, 3);
    sample(&mut replacement, 1);
    replacement.step_active_program().unwrap();
    assert_count(&replacement, 1);
    assert_eq!(reads.load(Ordering::SeqCst), baseline_reads);
}

#[test]
fn resource_schema_sampled_shapes_survive_rejected_steps_and_recover() {
    let source = SAMPLE_SOURCE.replace("selected\n", "safe! := selected <= 3u64\nselected\n");
    for decoded in [false, true] {
        let (mut runtime, reads) = loaded(
            planned(
                1,
                0,
                [Axis::Fixed(1), Axis::Parameter(DimensionLifetime::Turn, 8)],
            ),
            &source,
            decoded,
        );
        let baseline_reads = reads.load(Ordering::SeqCst);
        sample(&mut runtime, 3);
        runtime.step_active_program().unwrap();
        assert_count(&runtime, 3);
        assert_last_fact_width(&runtime, 3);
        let epoch = execution(&runtime).coordinator.instance().published_epoch();
        sample(&mut runtime, 5);
        assert!(runtime.step_active_program().is_err());
        assert_count(&runtime, 3);
        assert_eq!(
            execution(&runtime).coordinator.instance().published_epoch(),
            epoch
        );
        assert_last_fact_width(&runtime, 5);
        sample(&mut runtime, 2);
        runtime.step_active_program().unwrap();
        assert_count(&runtime, 2);
        assert_last_fact_width(&runtime, 2);
        assert_eq!(reads.load(Ordering::SeqCst), baseline_reads);
    }
}

#[test]
fn resource_schema_replay_checks_actual_geometry_and_original_payload_hash() {
    let (mut runtime, _) = loaded(
        planned(
            1,
            0,
            [Axis::Fixed(1), Axis::Parameter(DimensionLifetime::Turn, 8)],
        ),
        SOURCE,
        false,
    );
    for width in [3, 1, 2] {
        accept(&mut runtime, 1, width);
    }
    let execution = execution(&runtime);
    let mut facts = mech_engine::__resident::ActivationFacts::default();
    for input in execution.coordinator.instance().plan.inputs.iter() {
        facts
            .slot_shape_seeds
            .insert(input.artifact_slot, input.shape.clone());
    }
    let instance = mech_engine::__resident::activate_external(
        execution.coordinator.instance().id,
        &execution.artifact,
        &mech_stdlib::source_catalog(),
        &facts,
        mech_engine::__resident::ResidentIntegrityMode::Checked,
    )
    .unwrap();
    let mut replay = external::ResidentExternalCoordinator::new_replay(
        instance,
        Arc::clone(&execution.artifact),
        execution.coordinator.replay_bootstrap(),
        crate::ResidentDurabilityPolicy::Retained,
        external::ResidentExternalLimits::default(),
    )
    .unwrap();
    let batches = execution
        .coordinator
        .input_facts()
        .map(|(_, batch)| batch.clone())
        .collect::<Vec<_>>();
    let records = execution
        .coordinator
        .receipts()
        .map(|(_, record)| record.clone())
        .collect::<Vec<_>>();
    assert_eq!(batches.len(), 3);
    assert_eq!(records.len(), 3);
    for (batch, record) in batches.iter().zip(&records) {
        // Keep the original batch hash: replacing the fact must be rejected
        // before canonical rebinding can normalize away forged evidence.
        let mut forged = batch.clone();
        forged.facts[0].payload_hash = mech_core::ValueHash::from_bytes([91; 32]);
        assert!(replay.execute_replay_batch(Some(&forged), record).is_err());
        let mut forged = batch.clone();
        let input = &execution.coordinator.instance().plan.inputs[0];
        let schema = execution.artifact.schemas().get(input.schema).unwrap();
        let width = canonical_matrix_shape(&batch.facts[0].value).1;
        forged.facts[0].shape =
            mech_core::shape_for_resolved_extents(schema, &[1, (width + 1) as u64]).unwrap();
        assert!(replay.execute_replay_batch(Some(&forged), record).is_err());
        assert!(matches!(
            replay.execute_replay_batch(Some(batch), record).unwrap(),
            crate::ResidentExternalTurnOutcome::Accepted { .. }
        ));
    }
    assert_eq!(
        canonical_matrix_shape(&replay.instance().copied_output(0).unwrap()),
        (1, 2)
    );
}

#[cfg(all(
    feature = "full_compiler",
    feature = "matrix",
    feature = "u16",
    not(feature = "no_std")
))]
#[test]
fn replacing_an_event_program_never_relabels_committed_magnitudes() {
    use crate::ResidentDurabilityPolicy::Retained;
    let source = "@feed := test://typed/value{:read(data<[u16]:1,*>)}\n\
                  ~current<[mm_u16]:1,*> := []\n\
                  ~> gps {\n  raw := @feed/data\n  current = [r * 1<mm_u16> | r <- raw, r <= 30000u16]\n}\n";
    let plan = planned_matrix(
        1,
        0,
        [Axis::Fixed(1), Axis::InferredWidth],
        SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W16),
        Box::new([]),
    );
    let reads = Arc::new(AtomicUsize::new(0));
    let load = |program: &str, decoded| {
        let mut runtime = configured(plan.clone(), reads.clone());
        runtime.load_source_program(program, Retained).unwrap();
        if decoded {
            let bytes = encode_program_artifact_bytecode_v1(&execution(&runtime).artifact).unwrap();
            runtime = configured(plan.clone(), reads.clone());
            runtime.load_bytecode_program(&bytes, Retained).unwrap();
        }
        runtime
    };
    let send = |runtime: &mut crate::MechRuntime, values: Vec<u16>| {
        runtime
            .ingress()
            .submit(crate::RuntimeHostInput::single(
                RuntimeHostInputSource::new("test://typed/value", "data").unwrap(),
                RuntimeHostInputValue::U16Matrix {
                    rows: 1,
                    columns: values.len(),
                    values,
                },
            ))
            .unwrap();
        assert!(
            runtime
                .drain_resident_host_inputs(1)
                .unwrap()
                .turn
                .is_some()
        );
    };
    let current = |runtime: &crate::MechRuntime| {
        runtime
            .root_symbol_value("current")
            .unwrap()
            .value()
            .canonical_data_draft()
            .unwrap()
    };
    let cells = |values: &[u16]| {
        ValueDataDraft::Matrix(values.iter().copied().map(ValueDataDraft::U16).collect())
    };
    for decoded in [false, true] {
        let mut previous = load(source, decoded);
        send(&mut previous, vec![20, 30_001, 40]);
        assert_eq!(current(&previous), cells(&[20, 40]));
        for (edit, expected) in [
            (source.replace("30000u16", "20000u16"), cells(&[20, 40])),
            (
                source.replace("[mm_u16]", "[quantity(mm, u16)]"),
                cells(&[20, 40]),
            ),
            (source.replace("mm_u16", "cm_u16"), cells(&[])),
            (source.replace("mm_u16", "s_u16"), cells(&[])),
        ] {
            let mut next = load(&edit, !decoded);
            let before = reads.load(Ordering::SeqCst);
            next.preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
                .unwrap();
            assert_eq!(reads.load(Ordering::SeqCst), before);
            assert_eq!(current(&next), expected);
            send(&mut next, vec![7]);
            assert_eq!(current(&next), cells(&[7]));
            assert_eq!(current(&previous), cells(&[20, 40]));
        }
    }
    // An explicitly mapped storage-compatible slot cannot override its unit.
    // Use the engine directly, without asking the runtime to select the map.
    use mech_engine::__resident::{StateMigrationMapping, StateMigrationPolicy::*};
    let state = |artifact: &mech_engine::ProgramArtifact| {
        artifact
            .slots()
            .iter()
            .find(|s| s.role == SlotRole::State)
            .unwrap()
            .slot
    };
    let edit = load(&source.replace("mm_u16", "cm_u16"), true);
    let target = &execution(&edit).artifact;
    let facts =
        crate::runtime::program::loading::plan_resident_activation_facts(&edit.resources, target)
            .unwrap();
    let catalog = mech_stdlib::source_native_plan_catalog();
    let mut previous = load(source, false);
    send(&mut previous, vec![20]);
    let map = [StateMigrationMapping {
        source: state(&execution(&previous).artifact),
        target: state(target),
    }];
    let ActiveProgramExecution::ResidentExternal(active) = &mut previous.active_program else {
        panic!()
    };
    let instance = active.coordinator.instance_mut();
    let epoch = instance.published_epoch();
    let snapshot = |instance: &mech_engine::resident::ReactiveInstance| {
        let Some(mech_engine::resident::ResidentValueBorrow::Snapshot {
            values: [Some(value)],
            ..
        }) = instance.state_borrow(map[0].target)
        else {
            panic!()
        };
        value.canonical_data_draft().unwrap()
    };
    assert!(matches!(
        instance.reactivate_with_state_map(
            target,
            &catalog,
            &facts,
            PreserveCompatibleRejectIncompatible,
            &map
        ),
        Err(mech_engine::resident::ResidentActivationError::IncompatibleState { .. })
    ));
    assert_eq!(snapshot(instance), cells(&[20]));
    assert_eq!(instance.published_epoch(), epoch);
    instance
        .reactivate_with_state_map(
            target,
            &catalog,
            &facts,
            PreserveCompatibleResetIncompatible,
            &map,
        )
        .unwrap();
    assert_eq!(snapshot(instance), cells(&[]));

    // A held or pending reading cannot reintroduce the old magnitude when
    // state has just been reset. A same-unit edit keeps its sample.
    let typed = "@feed := test://typed/value{:read(data<[mm_u16]:1,*>)}\n\
                 ~current<[mm_u16]:1,*> := []\n\
                 ~> gps { current = @feed/data }\n";
    for decoded in [false, true] {
        for pending in [false, true] {
            let mut previous = load(typed, decoded);
            send(&mut previous, vec![20]);
            let ActiveProgramExecution::ResidentExternal(old) = &mut previous.active_program else {
                panic!()
            };
            if pending {
                old.coordinator
                    .sample_host_updates(&[crate::RuntimeHostInputUpdate {
                        source: RuntimeHostInputSource::new("test://typed/value", "data").unwrap(),
                        value: RuntimeHostInputValue::U16Matrix {
                            rows: 1,
                            columns: 1,
                            values: vec![25],
                        },
                    }])
                    .unwrap();
            }
            for (unit, expected) in [
                ("mm", cells(&[if pending { 25 } else { 20 }])),
                ("cm", cells(&[])),
                ("s", cells(&[])),
            ] {
                let mut edited = load(&typed.replace("mm_u16", &format!("{unit}_u16")), !decoded);
                edited
                    .preserve_compatible_resident_state_from(&previous, &BTreeSet::new())
                    .unwrap();
                let ActiveProgramExecution::ResidentExternal(next) = &mut edited.active_program
                else {
                    panic!()
                };
                next.coordinator
                    .execute_turn_with_host_updates(&[])
                    .unwrap();
                let captured = next.coordinator.input_facts().last().unwrap().1;
                assert_eq!(
                    captured.facts[0].value.canonical_data_draft().unwrap(),
                    expected
                );
                send(&mut edited, vec![3]);
                assert_eq!(current(&edited), cells(&[3]));
            }
        }
    }
}

#[cfg(all(feature = "full_compiler", not(feature = "no_std")))]
#[test]
fn checked_observations_preserve_two_live_axes_through_a_handler() {
    use crate::ResidentDurabilityPolicy::Retained;
    use mech_engine::draft16::Optimizations;
    let reads = Arc::new(AtomicUsize::new(0));
    for axes in ["", ":*,*", ":2,*", ":*,1"] {
        let sample = match axes {
            ":2,*" => planned(2, 2, [Axis::Fixed(2), Axis::InferredWidth]),
            ":*,1" => planned(2, 1, [Axis::InferredWidth, Axis::Fixed(1)]),
            _ => planned(1, 2, [Axis::InferredWidth, Axis::InferredWidth]),
        };
        let source = format!(
            "@typed := test://typed/value{{:read(data<[m_f64]{axes}>)}}\nobserved := @typed/data\n~row<[m_f64]:*,*> := [0 0]\n~> observed {{ row = observed }}\nrow"
        );
        for opt in [Optimizations::NONE, Optimizations::ALL] {
            let product = RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_native_plan_catalog())
                .resource_provider(Box::new(SchemaProvider {
                    planned: sample.clone(),
                    reads: reads.clone(),
                }))
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .compile_source_artifact(&source)
                .unwrap();
            let bytes = encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
            if matches!(axes, ":2,*" | ":*,1") {
                let wide = planned(2, 1, [Axis::InferredWidth, Axis::InferredWidth]);
                let mut mismatch = configured(wide, reads.clone());
                let error = mismatch
                    .load_bytecode_program(&bytes, Retained)
                    .unwrap_err();
                assert!(
                    error.kind_message().contains("ProviderContractMismatch"),
                    "{error:?}"
                );
            }
            for route in ["source", "artifact", "bytecode"] {
                let mut rt = configured(sample.clone(), reads.clone());
                rt.set_graph_optimizations(opt);
                match route {
                    "source" => rt.load_source_program(&source, Retained),
                    "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                    _ => rt.load_bytecode_program(&bytes, Retained),
                }
                .unwrap_or_else(|e| panic!("{route} {axes}: {e:?}"));
                match axes {
                    ":2,*" => {
                        accept(&mut rt, 2, 3);
                        reject_geometry(&mut rt, 3, 2);
                        correct_geometry(&mut rt, 2, 4);
                    }
                    ":*,1" => {
                        accept(&mut rt, 3, 1);
                        reject_geometry(&mut rt, 1, 3);
                        correct_geometry(&mut rt, 4, 1);
                    }
                    _ => {
                        accept(&mut rt, 2, 3);
                        accept(&mut rt, 3, 2);
                    }
                }
            }
        }
    }
    assert_eq!(reads.load(Ordering::SeqCst), 0);
}

#[test]
fn nonfinite_packets_cannot_replace_a_pending_sample() {
    use crate::RuntimeHostInput as Packet;
    use RuntimeHostInputValue::{F32, F32Matrix, F64, F64Matrix};

    let source = RuntimeHostInputSource::new("test://typed/value", "data").unwrap();
    for decoded in [false, true] {
        let (mut rt, reads) = loaded(
            planned(
                1,
                0,
                [Axis::Fixed(1), Axis::Parameter(DimensionLifetime::Turn, 8)],
            ),
            SAMPLE_SOURCE,
            decoded,
        );
        let before = reads.load(Ordering::SeqCst);
        let ingress = rt.ingress();
        let pair = |x| F64Matrix {
            rows: 1,
            columns: 2,
            values: vec![-0.0, x],
        };
        let sample = pair(f64::from_bits(1));
        let raw = sample
            .clone()
            .into_value()
            .unwrap()
            .canonical_data_draft()
            .unwrap();
        ingress
            .submit(Packet::single(source.clone(), sample))
            .unwrap();
        for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            for bad in [
                F32(x as f32),
                F64(x),
                pair(x),
                F32Matrix {
                    rows: 1,
                    columns: 2,
                    values: vec![1., x as f32],
                },
            ] {
                let bad = Packet::single(source.clone(), bad);
                assert!(ingress.submit_latest(bad.clone()).is_err(), "{bad:?}");
                assert!(ingress.submit(bad).is_err());
                assert_eq!(rt.pending_host_input_count().unwrap(), 1);
            }
        }
        // This is a sample-only port. The later step must see the original
        // negative zero and least subnormal, even after failed replacements.
        assert!(rt.drain_resident_host_inputs(1).unwrap().turn.is_none());
        rt.step_active_program().unwrap();
        assert_count(&rt, 2);
        let fact = &execution(&rt)
            .coordinator
            .input_facts()
            .last()
            .unwrap()
            .1
            .facts[0];
        assert_eq!(fact.value.canonical_data_draft().unwrap(), raw);
        assert_eq!(reads.load(Ordering::SeqCst), before);
    }
}

#[test]
fn public_reads_validate_every_real_and_complex_provider_lane() {
    use ValueDataDraft::{Complex32, Complex64, F32, F64};
    use mech_core::snapshot::{Complex32Bits, Complex64Bits, F32Bits};
    let read = |sample: Value| {
        let reads = Arc::new(AtomicUsize::new(0));
        let mut rt = configured(sample, reads.clone());
        let result = rt.read_resource(RuntimeResourceReadRequest {
            base_uri: "test://typed/value".into(),
            path: "data".into(),
            context_name: "typed".into(),
        });
        assert_eq!(reads.load(Ordering::SeqCst), 1);
        result
    };
    let single = |x: f64| F32Bits::from_f32(x as f32);
    let double = F64Bits::from_f64;
    for width in [FloatWidth::W32, FloatWidth::W64] {
        let tiny = match width {
            FloatWidth::W32 => f32::from_bits(1) as f64,
            FloatWidth::W64 => f64::from_bits(1),
        };
        for complex in [false, true] {
            let element = if complex {
                SchemaBody::Complex(width.clone())
            } else {
                SchemaBody::FloatingPoint(width.clone())
            };
            let cell = |x, y| match (&width, complex) {
                (FloatWidth::W32, false) => F32(single(x)),
                (FloatWidth::W64, false) => F64(double(x)),
                (FloatWidth::W32, true) => Complex32(Complex32Bits::new(single(x), single(y))),
                (FloatWidth::W64, true) => Complex64(Complex64Bits::new(double(x), double(y))),
            };
            let row = |x, y| {
                planned_matrix(
                    1,
                    2,
                    [Axis::Fixed(1), Axis::Fixed(2)],
                    element.clone(),
                    Box::new([cell(1., 0.), cell(x, y)]),
                )
            };
            for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                assert!(read(row(bad, 1.)).is_err(), "{element:?} real {bad}");
                if complex {
                    assert!(read(row(1., bad)).is_err(), "{element:?} imaginary {bad}");
                }
            }
            let good = row(-0.0, tiny);
            let expected = good.canonical_data_draft().unwrap();
            let actual = read(good).unwrap();
            assert_eq!(actual.value().canonical_data_draft().unwrap(), expected);
        }
    }
}

#[test]
fn nested_provider_values_are_checked_before_public_read() {
    use SchemaBody as S;
    use ValueDataDraft as D;
    use mech_core::{
        CanonicalNominalPath, EnumVariantSchema, NominalKey, NominalKind, SchemaField,
        snapshot::{EnumDraft, MapEntryDraft, NamedValueDraft, OptionDraft, TableColumnDraft},
    };

    let f = S::FloatingPoint(FloatWidth::W64);
    let reading = S::Enum {
        key: NominalKey::from_path(
            NominalKind::Enum,
            &CanonicalNominalPath::new(vec!["reading".into()]).unwrap(),
        ),
        variants: [EnumVariantSchema {
            name: "value".into(),
            payload: Some(f.clone()),
        }]
        .into(),
    };
    let one = DimensionExpr::Constant(1);
    let body = S::Tuple(Box::new([
        S::Record(Box::new([SchemaField {
            name: "sample".into(),
            schema: S::Matrix {
                element: Box::new(S::Option(Box::new(reading))),
                dimensions: Box::new([one.clone(), one.clone()]),
            },
        }])),
        S::Table {
            columns: Box::new([SchemaField {
                name: "column".into(),
                schema: f.clone(),
            }]),
            rows: DimensionExpr::Constant(2).into(),
        },
        S::Set {
            element: Box::new(f.clone()),
            cardinality: one.clone().into(),
        },
        S::Map {
            key: Box::new(f.clone()),
            value: Box::new(f.clone()),
            cardinality: one.into(),
        },
        S::Dynamic,
    ]));
    let mut schemas = SchemaTableBuilder::new();
    let [scalar, tuple] = [f, body].map(|body| {
        schemas
            .insert(
                SchemaDraft {
                    body,
                    dimension_parameters: Box::new([]),
                }
                .finalize()
                .unwrap(),
            )
            .unwrap()
    });
    let built = schemas.finish().unwrap();
    let wrap = |handle, data| ValueDraft {
        schema: built.resolve(handle).unwrap(),
        shape_values: Box::new([]),
        data,
    };

    // Change exactly one leaf in an otherwise finite packet. Each supported
    // container has to inspect the payload it owns, including map keys.
    for target in 0..6 {
        for x in [
            f64::from_bits(1),
            -0.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ] {
            let leaf = |index| D::F64(F64Bits::from_f64(if index == target { x } else { 1. }));
            let payload = D::Enum(EnumDraft {
                ordinal: 0,
                payload: Some(Box::new(leaf(0))),
            });
            let tuple_data = D::Tuple(Box::new([
                D::Record(Box::new([NamedValueDraft {
                    name: "sample".into(),
                    value: D::Matrix(Box::new([D::Option(OptionDraft {
                        present: true,
                        value: Some(Box::new(payload)),
                    })])),
                }])),
                D::Table(Box::new([TableColumnDraft {
                    name: "column".into(),
                    values: Box::new([D::F64(F64Bits::from_f64(1.0)), leaf(1)]),
                }])),
                D::Set(Box::new([leaf(2)])),
                D::Map(Box::new([MapEntryDraft {
                    items: Box::new([leaf(3), leaf(4)]),
                }])),
                D::Dynamic(Some(Box::new(wrap(scalar, leaf(5))))),
            ]));
            let sample = wrap(tuple, tuple_data)
                .finalize(&SnapshotValidationContext::new(&built.table))
                .unwrap();
            assert_eq!(
                sample.data().has_finite_components(),
                x.is_finite(),
                "leaf {target} {x}"
            );
            let mut rt = configured(sample, Arc::new(AtomicUsize::new(0)));
            let result = rt.read_resource(RuntimeResourceReadRequest {
                base_uri: "test://typed/value".into(),
                path: "data".into(),
                context_name: "typed".into(),
            });
            assert_eq!(
                result.is_ok(),
                x.is_finite(),
                "leaf {target} {x}: {:?}",
                result.err()
            );
        }
    }
}

#[test]
fn nonfinite_host_defaults_fail_before_live_input_projection() {
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_native_plan_catalog())
        .build_compiler()
        .unwrap();
    let external = BTreeSet::from(["port".to_owned()]);
    for ieee in [false, true] {
        let document = canonical_planning_test_document("next := 1.0 / port\nnext\n")
            .with_ieee_intermediates(ieee);
        let mut compile = |x| {
            let supplied = BTreeMap::from([("port".to_owned(), RuntimeHostInputValue::F64(x))]);
            compiler
                .compile_document_artifact_with_input_initializers(&document, &supplied, &external)
        };
        for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let err = compile(bad).unwrap_err();
            assert!(err.display_message().contains("non-finite"), "{err:?}");
        }
        let (_, initializers) = compile(2.0).unwrap();
        assert_eq!(initializers["port"], RuntimeHostInputValue::F64(2.0));
    }
}

#[test]
fn temporal_optional_row_version_requires_an_actual_payload() {
    use mech_core::snapshot::OptionDraft;
    let row = |width: Option<u64>| {
        let mut schemas = SchemaTableBuilder::new();
        let id = DimensionParameterId::new(0);
        let schema = schemas
            .insert(
                SchemaDraft {
                    body: SchemaBody::Option(Box::new(SchemaBody::Matrix {
                        element: Box::new(SchemaBody::FloatingPoint(FloatWidth::W64)),
                        dimensions: Box::new([
                            DimensionExpr::Constant(1),
                            DimensionExpr::Parameter(id),
                        ]),
                    })),
                    dimension_parameters: Box::new([DimensionParameterDeclaration {
                        id,
                        origin: DimensionParameterOrigin::Inferred,
                        lifetime: DimensionLifetime::Turn,
                        lower_bound: DimensionExpr::Constant(0),
                        upper_bound: None,
                    }]),
                }
                .finalize()
                .unwrap(),
            )
            .unwrap();
        let built = schemas.finish().unwrap();
        ValueDraft {
            schema: built.resolve(schema).unwrap(),
            shape_values: Box::new([width.unwrap_or(0)]),
            data: ValueDataDraft::Option(OptionDraft {
                present: width.is_some(),
                value: width.map(|n| {
                    Box::new(ValueDataDraft::Matrix(
                        (0..n)
                            .map(|i| ValueDataDraft::F64(F64Bits::from_f64(i as f64)))
                            .collect(),
                    ))
                }),
            }),
        }
        .finalize(&SnapshotValidationContext::new(&built.table))
        .unwrap()
    };
    let source = r#"accept(x<[f64]:1,*? ~ :fresh(gps)>) => <u64> := 1u64.
@typed := test://typed/value{:read(data<[f64]:1,*?>)}
gps := @typed/data
~calls<u64> := 0
~> gps {
    calls += accept(gps)
}
calls"#;
    for decoded in [false, true] {
        let guarded = source.replace(
            "calls += accept(gps)",
            "calls = (calls > 0u64)? | true => accept(gps) | false => 1u64.",
        );
        for (program, deferred) in [(source, false), (guarded.as_str(), true)] {
            let (mut rt, reads) = loaded(row(Some(1)), program, decoded);
            let ActiveProgramExecution::ResidentExternal(execution) = &mut rt.active_program else {
                panic!()
            };
            let protected = execution
                .artifact
                .slots()
                .iter()
                .filter_map(|s| execution.artifact.sample_producer(s.slot))
                .collect::<Vec<_>>();
            assert_eq!(protected, [("main", "gps")]);
            assert_eq!(
                execution
                    .artifact
                    .slots()
                    .iter()
                    .any(|s| execution.artifact.sample_at_use(s.slot)),
                deferred
            );
            let c = &mut execution.coordinator;
            let key = RuntimeHostInputSource::new("test://typed/value", "data").unwrap();
            // A skipped arm can commit a new occurrence. It may not reuse
            // that watermark for a subsequent call, even with present data.
            for (n, v, accepted) in [
                (None, 1, deferred),
                (Some(0), 1, !deferred),
                (Some(2), 2, true),
                (None, 3, false),
                (Some(0), 3, true),
            ] {
                let before = c.instance().published_epoch();
                let packet = c
                    .admit_values([(&key, || Ok(row(n)))], Some(&[(key.clone(), v)].into()))
                    .unwrap();
                let result = c.execute_admitted_host_turn(packet, |_| Ok(())).unwrap();
                eprintln!(
                    "optional {decoded} deferred={deferred} width={n:?} version={v} {result:?}"
                );
                assert_eq!(
                    matches!(result, crate::ResidentExternalTurnOutcome::Accepted { .. }),
                    accepted
                );
                assert_eq!(c.instance().published_epoch() != before, accepted);
                if !accepted {
                    assert!(format!("{result:?}").contains(":fresh(gps)"));
                }
            }
            assert_eq!(reads.load(Ordering::SeqCst), 0);
        }
    }
}
