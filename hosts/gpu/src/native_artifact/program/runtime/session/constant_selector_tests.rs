//! Source-wide selector proof and resident admission against canonical imports.
use super::call_cache_tests::artifacts;
use super::*;
use crate::native_artifact::program::prepare::{call_routes::LibraryCallRoute, constant_owners};
use crate::native_artifact::{JitProgramArtifact, NativeProgramLimitMode};
use mech_engine::native_artifact::{
    NativeBufferFrameLane as Lane, NativeBufferFrameOperation as Frame,
};
const DURBIN: &str = include_str!("../../../../../tests/fixtures/polybench/durbin.mec");

#[test]
fn constant_selector_claims_rederive_every_ordinal_and_decline_any_unproved_route() {
    for source in [DURBIN] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            for descriptor in [jit.descriptor(), &restored] {
                let m = descriptor.metadata();
                let facts = m.plan.facts();
                let original = constant_owners::index_claims(
                    &m.plan.facts(),
                    &m.call_routes,
                    &m.buffer_frames,
                    &m.calls,
                )
                .unwrap();
                assert!(
                    original.iter().any(Option::is_some),
                    "fixed selectors must actually qualify"
                );
                assert_eq!(
                    original.iter().map(Option::is_some).collect::<Vec<_>>(),
                    m.constant_index_claims
                        .iter()
                        .map(Option::is_some)
                        .collect::<Vec<_>>()
                );
                for (constant, witness) in m.plan.constants().iter().zip(&original) {
                    if witness.is_none() {
                        continue;
                    }
                    let ValueData::Index(selected) = constant.constant().data() else {
                        panic!("only Index");
                    };
                    let reads = facts.read_roles(constant.value()).unwrap();
                    assert!(!reads.is_empty());
                    for read in reads {
                        let mech_engine::native_artifact::NativeProgramReadRole::Action(site) =
                            read
                        else {
                            panic!("only exact actions");
                        };
                        let site = *site as usize;
                        let Some(Frame::EnumPack { ordinal, .. }) = m
                            .buffer_frames
                            .action(site)
                            .map(|action| action.operation())
                        else {
                            panic!("exact enum pack");
                        };
                        assert_eq!(*selected, u64::from(*ordinal) + 1);
                        let mut routes = m.call_routes.to_vec();
                        routes[site] = LibraryCallRoute::Canonical;
                        let declined = constant_owners::index_claims(
                            &m.plan.facts(),
                            &routes,
                            &m.buffer_frames,
                            &m.calls,
                        )
                        .unwrap();
                        let index = m
                            .plan
                            .constants()
                            .iter()
                            .position(|item| item.value() == constant.value())
                            .unwrap();
                        assert!(
                            declined[index].is_none(),
                            "one unproved reader keeps its entire canonical owner"
                        );
                        let mut prepared = (0..m.calls.len()).map(|_| None).collect::<Vec<_>>();
                        prepared[site] = None;
                        let declined = constant_owners::index_claims(
                            &m.plan.facts(),
                            &m.call_routes,
                            &m.buffer_frames,
                            &prepared,
                        )
                        .unwrap();
                        assert!(
                            declined[index].is_none(),
                            "a missing selected factory grants no observation"
                        );
                    }
                }
            }
        }
    }
}

fn import(value: Value, memory: &ManagedMemoryBudget) -> Value {
    let mut reservation = memory
        .reserve_capacity(value.memory_budget_admission_bytes(memory).unwrap())
        .unwrap();
    value
        .into_independent_memory_budget(&mut reservation)
        .unwrap()
}

fn current_leaf(
    field: mech_engine::native_artifact::NativeBufferFrameField,
    matrix_schema: mech_core::SchemaId,
    matrix: &Value,
) -> Option<(Option<&Value>, u64)> {
    match field.lane() {
        Lane::Managed { .. } if field.schema() == matrix_schema => Some((Some(matrix), 0)),
        Lane::Scalar { kind, .. } => Some((
            None,
            if kind == NativeScalarKind::F64 {
                0.5f64.to_bits()
            } else {
                1
            },
        )),
        _ => None,
    }
}

#[test]
fn constant_selector_claims_shared_frame_admission_matches_canonical_limits_and_accounting() {
    for artifact in artifacts(DURBIN) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
        for descriptor in [jit.descriptor(), &restored] {
            let m = descriptor.metadata();
            let facts = m.plan.facts();
            let (ci, constant) = m
                .plan
                .constants()
                .iter()
                .enumerate()
                .find(|(index, _)| m.constant_index_claims[*index].is_some())
                .unwrap();
            let mech_engine::native_artifact::NativeProgramReadRole::Action(site) =
                facts.read_roles(constant.value()).unwrap()[0]
            else {
                panic!("exact selected action");
            };
            let site = site as usize;
            let Frame::EnumPack { payload, .. } = m.buffer_frames.action(site).unwrap().operation()
            else {
                panic!("selected enum pack");
            };
            let direct_payload = m.buffer_frames.fields(*payload).is_none();
            let matrix_schema = if let Some(fields) = m.buffer_frames.fields(*payload) {
                fields
                    .iter()
                    .find(|field| matches!(field.lane(), Lane::Managed { .. }))
                    .expect("current matrix leaf")
                    .schema()
            } else {
                m.plan.values()[payload.get() as usize].schema()
            };
            let definition = m.schemas.get(matrix_schema).unwrap();
            let shape = mech_core::shape_for_resolved_extents(definition, &[40, 1]).unwrap();
            let text = ValueDraft {
                schema: matrix_schema,
                shape_values: shape.parameter_values().into(),
                data: ValueDataDraft::Matrix(
                    (0..40)
                        .map(|_| ValueDataDraft::F64(F64Bits::from_f64(0.5)))
                        .collect(),
                ),
            }
            .finalize(&SnapshotValidationContext::with_shared_schemas(&m.schemas))
            .unwrap();
            let call = m.calls[site].as_ref().unwrap();
            for dimension in 0..8 {
                for cap in [0, 1, 16, 127, 1024, 65535, 1_000_000_000] {
                    let mode = NativeProgramLimitMode::NoLimits;
                    let a = mode.memory_budget();
                    let b = mode.memory_budget();
                    let old_text = import(text.clone(), &a);
                    let new_text = import(text.clone(), &b);
                    let old_selector = import(constant.constant().clone(), &a);
                    let mut reservation = b.reserve_capacity(m.constant_bytes[ci]).unwrap();
                    let claim = constant
                        .constant()
                        .claim_index_snapshot_import(
                            m.constant_index_claims[ci].as_ref().unwrap(),
                            &mut reservation,
                        )
                        .unwrap()
                        .unwrap();
                    drop(reservation);
                    let observation = claim.observe(constant.constant()).unwrap();
                    let mut old_meter = NativeWorkMeter::new(1_000_000_000).unwrap();
                    let mut new_meter = NativeWorkMeter::new(1_000_000_000).unwrap();
                    let old_work = old_meter
                        .shared_library_budget(NativeExecutionPhase::Setup, 1_000_000_000, &a)
                        .unwrap();
                    let new_work = new_meter
                        .shared_library_budget(NativeExecutionPhase::Setup, 1_000_000_000, &b)
                        .unwrap();
                    let mut limits = mode.execution().library;
                    match dimension {
                        0 => limits.max_output_elements = Some(cap),
                        1 => limits.max_output_bytes = Some(cap),
                        2 => limits.max_temporary_bytes = Some(cap),
                        3 => limits.max_cloned_bytes = Some(cap),
                        4 => limits.max_retained_nodes = Some(cap),
                        5 => limits.max_compute_work = Some(cap),
                        6 => limits.max_comparison_work = Some(cap),
                        _ => limits.max_output_bytes = None,
                    }
                    let old_inputs = [Some(old_selector), direct_payload.then(|| old_text.clone())];
                    let new_inputs = [None, direct_payload.then(|| new_text.clone())];
                    let old = call.admit_buffer_frame_composition(
                        &old_inputs,
                        &[0, 0],
                        |leaf| current_leaf(leaf, matrix_schema, &old_text),
                        None,
                        limits,
                        &old_work,
                        mech_core::ResourceDemand::default(),
                    );
                    let new = call.admit_buffer_frame_index_claim(
                        &new_inputs,
                        &[0, 0],
                        |leaf| current_leaf(leaf, matrix_schema, &new_text),
                        observation,
                        limits,
                        &new_work,
                        mech_core::ResourceDemand::default(),
                    );
                    assert_eq!(
                        format!("{old:?}"),
                        format!("{new:?}"),
                        "dimension {dimension} cap {cap}"
                    );
                    assert_eq!(old_meter.used(), new_meter.used());
                    assert_eq!(
                        (
                            a.used_bytes(),
                            a.retained_nodes(),
                            a.retained_snapshot_nodes()
                        ),
                        (
                            b.used_bytes(),
                            b.retained_nodes(),
                            b.retained_snapshot_nodes()
                        )
                    );
                    let foreign = call.admit_buffer_frame_index_claim(
                        &new_inputs,
                        &[0, 0],
                        |leaf| current_leaf(leaf, matrix_schema, &old_text),
                        observation,
                        mode.execution().library,
                        &old_work,
                        mech_core::ResourceDemand::default(),
                    );
                    assert!(matches!(foreign, Err(mech_engine::native_artifact::NativeCollectionInvocationError::UnadmittedValue)));
                    drop((
                        old_inputs, new_inputs, old_text, new_text, claim, old_work, new_work,
                        old_meter, new_meter,
                    ));
                    assert_eq!(
                        (
                            a.used_bytes(),
                            a.retained_nodes(),
                            b.used_bytes(),
                            b.retained_nodes()
                        ),
                        (0, 0, 0, 0)
                    );
                }
            }
        }
    }
}

#[test]
fn constant_selector_claims_keep_captured_literal_owners_in_all_source_and_image_forms() {
    let source = super::worker_constant_owners::source();
    for artifact in artifacts(&source) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
        for descriptor in [jit.descriptor(), &restored] {
            let m = descriptor.metadata();
            assert!(
                !m.parallel.regions.is_empty(),
                "actual outlined source capture inventory"
            );
            let facts = m.plan.facts();
            let original =
                constant_owners::index_claims(&facts, &m.call_routes, &m.buffer_frames, &m.calls)
                    .unwrap();
            let words = constant_owners::scalar_claims(&facts, &m.call_routes).unwrap();
            let mut saw_literal_capture = false;
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let prepared = Prepared::new_complete(descriptor, mode.execution(), &memory).unwrap();
            let state = prepared.state.as_ref().unwrap();
            for (index, constant) in m.plan.constants().iter().enumerate() {
                let captured = m
                    .parallel
                    .regions
                    .iter()
                    .any(|region| region.captures.contains(&constant.value().get()));
                if !captured {
                    continue;
                }
                saw_literal_capture |= original[index].is_some() || words[index].is_some();
                assert!(
                    m.constant_scalar_claims
                        .get(index)
                        .and_then(Option::as_ref)
                        .is_none()
                );
                assert!(
                    m.constant_index_claims
                        .get(index)
                        .and_then(Option::as_ref)
                        .is_none()
                );
                assert!(
                    state
                        .arena
                        .native_entry_preview(constant.value().get(), &state.control.work)
                        .unwrap()
                        .is_some()
                );
            }
            assert!(
                saw_literal_capture,
                "source-only literal proof must actually be restricted by capture handoff"
            );
            drop(prepared);
            assert_eq!(
                (
                    memory.used_bytes(),
                    memory.retained_nodes(),
                    memory.retained_snapshot_nodes()
                ),
                (0, 0, 0)
            );
        }
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let mut outputs = vec![None; artifact.outputs().len()];
        let arguments = super::worker_constant_owners::arguments(&artifact, 1, &memory);
        jit.evaluate_into(&arguments, &mut outputs, mode.execution(), &memory)
            .unwrap();
        drop(arguments);
        assert!(outputs.iter().all(Option::is_some));
        drop(outputs);
        assert_eq!(memory.used_bytes(), 0);
    }
}
