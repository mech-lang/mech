//! Physical readers may outlive the producing scope. Dedicated storage can
//! follow a cell, but an arena offset promised to another object cannot.
use super::*;
use mech_core::{PlanObjectKey, RealizedMemoryPlan};

fn realize(
    domain: &MemoryDomain,
    allocations: &[AllocationPlan],
    arena: ArenaPlan,
) -> RealizedMemoryPlan {
    let revision = domain.issue_plan_revision().unwrap();
    let reservation = domain
        .prepare_realization(runtime_plan_view(
            revision,
            allocations,
            &[arena],
            ResourceDemand::default(),
            MemoryBudgetLimits::default(),
            &[],
        ))
        .unwrap();
    let realized = domain.materialize(reservation).unwrap();
    domain.activate_realization(&realized).unwrap();
    realized
}

#[test]
fn device_registration_waits_for_both_readers_after_owner_drop() {
    let domain = MemoryDomain::new().unwrap();
    let mut device = allocation(0, 0, 0, 8, 8, MemoryLifetime::Activation, None);
    device.space = MemorySpace::Device { region: 0 };
    let mut backing = arena(0, ArenaBackingKind::ContiguousBytes, 8, &[0]);
    backing.space = device.space;
    let realized = realize(&domain, &[device], backing);
    let object = domain
        .plan_object_key(realized.revision(), MemoryObjectId::new(0))
        .unwrap();
    let register = || domain.register_device_allocation(&realized, object, 8, 8);
    let owner = register().unwrap();
    let prepared = domain
        .prepare_device_submission(&realized, &[object], &[])
        .unwrap();
    let read = || {
        domain
            .begin_prepared_device_submission(&realized, &prepared)
            .unwrap()
    };
    let first = read();
    let second = read();
    drop(owner);
    for (last, pending) in [(second, 2), (first, 1)] {
        assert!(matches!(
            register(),
            Err(MemoryRuntimeError::InvalidLifetimeTransition { .. })
        ));
        let observation = domain.allocation_observations()[0];
        assert_eq!(observation.device_owner_pins, 0);
        assert_eq!(observation.submission_pins, pending);
        assert_eq!(
            domain.ledger().in_flight_device_bytes,
            8 * u64::from(pending)
        );
        last.complete().unwrap();
    }
    assert_eq!(domain.ledger().in_flight_device_bytes, 0);
    let replacement = register().unwrap();
    assert_eq!(
        domain.allocation_observations()[0].handle,
        replacement.handle()
    );
}

fn turn_region(id: u32, group: Option<u32>) -> AllocationPlan {
    let lifetime = MemoryLifetime::Turn {
        first: MemoryPlanPoint::new(2 * id),
        last: MemoryPlanPoint::new(2 * id + 1),
    };
    allocation(id, 0, 0, 8, 8, lifetime, group)
}

const WORD: MemoryAccessRegion = MemoryAccessRegion::Contiguous {
    offset_bytes: 0,
    length_bytes: 8,
};

fn write(domain: &MemoryDomain, realized: &RealizedMemoryPlan, object: PlanObjectKey, n: u64) {
    let prepared = domain
        .prepare_call(
            realized,
            &[CallAccessRequest {
                object,
                mode: MemoryAccessMode::Write,
                region: WORD,
            }],
        )
        .unwrap();
    domain
        .acquire_call(realized, &prepared)
        .unwrap()
        .with_object_init_writer::<u64>(object, |writer| writer.write_next(n))
        .unwrap();
}

fn candidate(
    cell: &ValueCell,
    realized: &RealizedMemoryPlan,
    object: PlanObjectKey,
) -> CellPublicationCandidate {
    CellPublicationCandidate {
        cell: cell.clone(),
        object,
        binding: realized.binding(object).unwrap(),
        region: WORD,
        evidence: CellPublicationEvidence::initialized_region(cell.shape().clone()),
        changed: true,
    }
}

#[test]
fn turn_arena_cannot_reuse_a_live_read_or_publish_reusable_storage() {
    let domain = MemoryDomain::new().unwrap();
    let cell = ValueCell::from_exact_in(&domain, 7_u64).unwrap();
    let version = cell.published_version();
    let realized = realize(
        &domain,
        &[turn_region(0, Some(1)), turn_region(1, Some(1))],
        arena(0, ArenaBackingKind::ContiguousBytes, 8, &[0, 1]),
    );
    let [first, next] = [0, 1].map(|id| {
        domain
            .plan_object_key(realized.revision(), MemoryObjectId::new(id))
            .unwrap()
    });
    let handle = realized.binding(first).unwrap().handle().unwrap();
    assert_eq!(realized.binding(next).unwrap().handle(), Some(handle));

    let scope = domain.enter_plan_point(MemoryPlanPoint::new(0)).unwrap();
    write(&domain, &realized, first, 11);
    let read = domain
        .prepare_call(
            &realized,
            &[CallAccessRequest {
                object: first,
                mode: MemoryAccessMode::Read,
                region: WORD,
            }],
        )
        .unwrap();
    let frame = domain.acquire_call(&realized, &read).unwrap();
    drop(scope);
    assert!(matches!(
        domain.enter_plan_point(MemoryPlanPoint::new(2)),
        Err(MemoryRuntimeError::OutstandingLease { handle: held }) if held == handle
    ));
    let saved = frame
        .with_bytes(first, |bytes| u64::from_ne_bytes(bytes.try_into().unwrap()))
        .unwrap();
    assert_eq!(saved, 11);
    drop(frame);

    let scope = domain.enter_plan_point(MemoryPlanPoint::new(1)).unwrap();
    let Err(error) =
        domain.prepare_cell_publication(&realized, vec![candidate(&cell, &realized, first)])
    else {
        panic!("a retained cell cannot bind directly to reusable turn storage");
    };
    assert_eq!(error.kind_name(), "MemoryRuntimeError");
    assert!(
        error.kind_message().contains("CandidateValidationFailed"),
        "{error:?}"
    );
    drop(scope);
    let scope = domain.enter_plan_point(MemoryPlanPoint::new(2)).unwrap();
    write(&domain, &realized, next, 22);
    assert!(matches!(
        domain.acquire_call(&realized, &read),
        Err(MemoryRuntimeError::InvalidLifetimeTransition { .. })
    ));
    drop(scope);

    // A new turn cannot read the successor's bytes through the old identity.
    let scope = domain.enter_plan_point(MemoryPlanPoint::new(0)).unwrap();
    assert!(matches!(
        domain.acquire_call(&realized, &read),
        Err(MemoryRuntimeError::UninitializedAccess { .. })
    ));
    drop(scope);
    assert_eq!(u64_cell(&cell), 7);
    assert_eq!(cell.published_version(), version);
    assert_eq!(saved, 11);
}

#[test]
fn dedicated_turn_storage_follows_a_published_cell_and_its_snapshot() {
    let domain = MemoryDomain::new().unwrap();
    let cell = ValueCell::from_exact_in(&domain, 7_u64).unwrap();
    let realized = realize(
        &domain,
        &[turn_region(0, None)],
        arena(0, ArenaBackingKind::ContiguousBytes, 8, &[0]),
    );
    let object = domain
        .plan_object_key(realized.revision(), MemoryObjectId::new(0))
        .unwrap();
    let handle = realized.binding(object).unwrap().handle().unwrap();
    let scope = domain.enter_plan_point(MemoryPlanPoint::new(0)).unwrap();
    write(&domain, &realized, object, 41);
    let prepared = domain
        .prepare_cell_publication(&realized, vec![candidate(&cell, &realized, object)])
        .unwrap();
    drop(scope);
    drop(realized);
    domain.ready_cell_publication(prepared).unwrap().commit();
    domain.collect_retired().unwrap();
    assert_eq!(u64_cell(&cell), 41);
    assert!(
        domain
            .allocation_observations()
            .iter()
            .any(|a| a.handle == handle)
    );
    let snapshot = cell.snapshot().unwrap();
    drop(cell);
    domain.collect_retired().unwrap();
    assert!(
        !domain
            .allocation_observations()
            .iter()
            .any(|a| a.handle == handle)
    );
    domain.close().unwrap();
    assert!(matches!(snapshot.data(), mech_core::ValueData::U64(41)));
}
