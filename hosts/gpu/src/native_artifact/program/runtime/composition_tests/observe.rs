//! Observe logical admissions and physical helpers, delegating to the runtime.
use super::*;
use crate::native_artifact::program::protocol::abi::{Frame, Helper};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    ffi::c_void,
};
type Admit = unsafe extern "C" fn(*mut c_void, u64) -> u64;
type TailBoundary = (
    u64,
    u64,
    u64,
    Option<(usize, u32)>,
    Option<(usize, u32)>,
    u64,
);
#[derive(Default, Debug)]
pub(in crate::native_artifact::program::runtime) struct Counts {
    pub binary_input_validation: Vec<(usize, u64, bool)>,
    pub binary_product_cancellations: Vec<usize>,
    pub product_epilogues: Vec<(usize, usize, usize, bool)>,
    pub product_output_regions: Vec<(usize, Vec<usize>, bool)>,
    pub product_input_validation: Vec<(usize, usize, bool)>,
    pub product_tree_storage: Vec<(usize, usize, usize)>,
    pub product_cancellations: Vec<usize>,
    pub tail_entries: Vec<(u64, usize, Option<(usize, u32)>)>,
    pub tail_funding: Vec<(usize, u64, bool, u64)>,
    pub tail_bailouts: Vec<(usize, bool, Option<(usize, u32)>)>,
    pub settled_copy_rejections: Vec<usize>,
    pub tail_boundaries: Vec<TailBoundary>,
    // Admission attempts include visits composed inside zero-word helpers.
    pub admits: BTreeMap<u64, u64>,
    pub admission_callbacks: BTreeMap<u64, u64>,
    pub helpers: BTreeMap<(u64, u64), u64>,
    pub selected: u64,
    pub fused_numeric_entries: u64,
    pub phases: u64,
    pub phase_sites: BTreeMap<u64, u64>,
    pub phase_initial_fuel: Vec<u64>,
    pub phase_write_fuel: Vec<u64>,
    pub first_change_backings: Vec<(usize, usize)>,
    pub first_change_sites: Vec<(u64, usize, usize, usize)>,
    pub replacement_backings: Vec<(u64, usize, usize)>,
    pub terminal_backings: Vec<(usize, usize)>,
    pub prepaid_segment_charges: Vec<(u64, u64)>,
    pub segment_charges: Vec<(u64, u64, u64, bool, bool)>,
    pub paid_segment_declines: BTreeMap<usize, u64>,
    pub parent_marker_handoffs: Vec<(u32, u32, Option<usize>, Option<usize>, u64)>,
    pub completed_parent_children: Vec<(u32, u32)>,
    prepaid_segment_entry_work: Option<u64>,
    pub phase_settlements: Vec<(u64, u64, u64, u64)>,
    pub phase_summary_attempts: BTreeMap<usize, u64>,
    pub cold_private_arrays: Vec<usize>,
    pub poisoned_exit_words: usize,
    pub poisoned_private_homes: usize,
    pub checked_private_homes: usize,
    pub exit_modes: BTreeMap<u64, u64>,
    pub child_fuel_exits: Vec<(u64, bool)>,
    pub prepaid_source_visits: BTreeMap<usize, u64>,
    pub selected_sites: BTreeMap<u64, u64>,
    pub closed_tail_exits: Vec<[u64; 4]>,
    pub closed_tail_work: BTreeMap<u64, u64>,
    pub callback_work: Vec<(u64, u64, u64, u64)>,
    pub segment_retirements: BTreeMap<(u32, u32), u64>,
    pub virtual_retirements: BTreeMap<u32, u64>,
}
pub(in crate::native_artifact::program::runtime) fn prepaid_source_visit(site: usize) {
    COUNTS.with(|counts| {
        *counts
            .borrow_mut()
            .prepaid_source_visits
            .entry(site)
            .or_default() += 1;
    });
}
pub(in crate::native_artifact::program::runtime) fn segment_retirement(site: u32, value: u32) {
    COUNTS.with(|counts| {
        *counts
            .borrow_mut()
            .segment_retirements
            .entry((site, value))
            .or_default() += 1
    });
}
pub(in crate::native_artifact::program::runtime) fn virtual_retirement(site: u32) {
    COUNTS.with(|counts| {
        *counts
            .borrow_mut()
            .virtual_retirements
            .entry(site)
            .or_default() += 1
    });
}
pub(in crate::native_artifact::program::runtime) fn product_output_region(
    site: usize,
    cells: Vec<usize>,
    elided_present: bool,
) {
    COUNTS.with(|counts| {
        counts
            .borrow_mut()
            .product_output_regions
            .push((site, cells, elided_present))
    });
}
pub(in crate::native_artifact::program::runtime) fn binary_input_validation(
    site: usize,
    cells: u64,
    covered: bool,
) {
    COUNTS.with(|counts| {
        counts
            .borrow_mut()
            .binary_input_validation
            .push((site, cells, covered))
    });
}
pub(in crate::native_artifact::program::runtime) fn binary_product_cancelled(site: usize) {
    COUNTS.with(|counts| counts.borrow_mut().binary_product_cancellations.push(site));
}
thread_local! {
    static COUNTS: RefCell<Counts> = RefCell::new(Counts::default());
    static POISON_UNUSED_EXIT: Cell<bool> = const { Cell::new(false) };
    static LOCALS: Cell<(*mut u64, usize)> = const { Cell::new((std::ptr::null_mut(), 0)) };
    static ADMIT: Cell<Option<Admit>> = const { Cell::new(None) };
    static HELPER: Cell<Option<Helper>> = const { Cell::new(None) };
    static FIRST_CHANGE_COPY_LIMIT: Cell<Option<u64>> = const { Cell::new(None) };
    static FIRST_CHANGE_COPY_TARGET: Cell<Option<usize>> = const { Cell::new(None) };
    static TRACE_WORK: Cell<bool> = const { Cell::new(false) };
}
pub(in crate::native_artifact::program::runtime) fn trace_collection(event: std::fmt::Arguments<'_>) {
    if TRACE_WORK.get() {
        eprintln!("collection {event}");
    }
}
pub(super) fn with_work_trace<T>(run: impl FnOnce() -> T) -> T {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            TRACE_WORK.with(|trace| trace.set(self.0));
        }
    }
    let _reset = Reset(TRACE_WORK.with(|trace| trace.replace(true)));
    run()
}
unsafe fn before_work(context: *mut c_void) -> Option<u64> {
    TRACE_WORK.with(Cell::get).then(|| {
        // SAFETY: observation runs only while this same checked callback is suspended.
        unsafe { &*context.cast::<Invocation<'_, '_, '_>>() }
            .state
            .control
            .work
            .used()
    })
}
unsafe fn after_work(context: *mut c_void, site: u64, op: u64, before: Option<u64>) {
    if let Some(before) = before {
        // SAFETY: the delegated callback has ended its synchronous mutable borrow.
        let after = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() }
            .state
            .control
            .work
            .used();
        COUNTS.with(|counts| {
            counts
                .borrow_mut()
                .callback_work
                .push((site, op, before, after))
        });
    }
}

pub(in crate::native_artifact::program::runtime) fn decline_numeric_phase() -> bool {
    crate::native_artifact::program::prepare::readonly_numeric::test_decline_nested_phase()
}

/// Exercise the maintained parent path when a whole-phase gate declines.
/// The selected parent code, ordinary calls, and all admission remain real.
pub(super) fn without_numeric_phase<T>(run: impl FnOnce() -> T) -> T {
    crate::native_artifact::program::prepare::readonly_numeric::test_without_nested_phase(run)
}
pub(in crate::native_artifact::program::runtime) fn prepaid_segment_entry_work(entry: u64) {
    COUNTS.with(|v| v.borrow_mut().prepaid_segment_entry_work = Some(entry));
}
pub(in crate::native_artifact::program::runtime) fn paid_segment_decline(site: usize) {
    COUNTS.with(|v| {
        *v.borrow_mut()
            .paid_segment_declines
            .entry(site)
            .or_default() += 1
    });
}
pub(in crate::native_artifact::program::runtime) fn parent_marker_handoff(
    root: u32,
    active: u32,
    old: Option<usize>,
    next: Option<usize>,
    mode: u64,
) {
    COUNTS.with(|v| {
        v.borrow_mut()
            .parent_marker_handoffs
            .push((root, active, old, next, mode))
    });
}
pub(in crate::native_artifact::program::runtime) fn parent_child_completed(
    child: u32,
    parent: u32,
) {
    COUNTS.with(|v| {
        v.borrow_mut()
            .completed_parent_children
            .push((child, parent))
    });
}
fn private_homes(
    metadata: &crate::native_artifact::program::prepare::ProgramMetadata,
    words: usize,
) -> *mut u64 {
    let start = metadata.local_words().unwrap() - metadata.compositions.words + 1;
    let (locals, capacity) = LOCALS.with(Cell::get);
    assert!(!locals.is_null() && start + words <= capacity);
    // SAFETY: run_descriptor registers this checked frame's exact local bank.
    // The private composition range is disjoint from all source/owner lanes.
    unsafe { locals.add(start) }
}
unsafe extern "C" fn admit(context: *mut c_void, site: u64) -> u64 {
    let before = unsafe { before_work(context) };
    COUNTS.with(|v| {
        let mut counts = v.borrow_mut();
        *counts.admits.entry(site).or_default() += 1;
        *counts.admission_callbacks.entry(site).or_default() += 1;
    });
    // SAFETY: run retains and restores this same synchronous callback/context.
    let result = unsafe { ADMIT.with(Cell::get).unwrap()(context, site) };
    unsafe { after_work(context, site, u64::MAX, before) };
    result
}
unsafe extern "C" fn helper(
    context: *mut c_void,
    site: u64,
    op: u64,
    a: u64,
    b: u64,
    c: u64,
    out: *mut u64,
) -> u64 {
    let before = unsafe { before_work(context) };
    if matches!(
        GlobalHelper::decode(op),
        GlobalHelper::AdmitMove
            | GlobalHelper::AdmitStructuralObservation
            | GlobalHelper::AdmitNumericSegmentBegin
    ) {
        COUNTS.with(|v| *v.borrow_mut().admits.entry(site).or_default() += 1);
    }
    let fused_numeric = op == GlobalHelper::AdmitNumericSegmentBegin.raw();
    if fused_numeric {
        COUNTS.with(|v| v.borrow_mut().fused_numeric_entries += 1);
    }
    let logical_op = if fused_numeric {
        GlobalHelper::NumericSegmentBegin.raw()
    } else {
        op
    };
    COUNTS.with(|v| {
        *v.borrow_mut()
            .helpers
            .entry((site, logical_op))
            .or_default() += 1
    });
    if op == GlobalHelper::ClosedTailEnd.raw() {
        COUNTS.with(|v| v.borrow_mut().closed_tail_exits.push([site, a, b, c]));
    }
    // A secondary entry shares source membership with its primary parent.
    // Observe the actual loan, never infer it from that primary mapping.
    let (active_tail, prior_route) = {
        // SAFETY: this checked callback suspends the same synchronous entry.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        (ctx.active_numeric_tail(), ctx.numeric_prepaid_cursor())
    };
    if op == GlobalHelper::ClosedTailEnd.raw() && c == 1 {
        // SAFETY: inspect only the active loan in this suspended callback.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        COUNTS.with(|v| {
            v.borrow_mut().tail_bailouts.push((
                active_tail.unwrap(),
                ctx.numeric_tail_partial(),
                prior_route,
            ))
        });
    }
    if op == GlobalHelper::ClosedTailEnd.raw() && c == 7 {
        // SAFETY: inspect only the current immutable recipe, then delegate
        // this exact synchronous callback without retaining any native view.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let metadata = ctx.descriptor.metadata();
        let id = metadata.closed_tails.sites[site as usize].unwrap();
        let exit = metadata.closed_tails.regions[id]
            .numeric
            .as_ref()
            .unwrap()
            .exits
            .iter()
            .find(|exit| exit.to == site as usize)
            .unwrap();
        let header = matches!(
            exit.kind,
            crate::native_artifact::program::prepare::numeric_plan::ExitKind::ChildHeader { .. }
        );
        COUNTS.with(|v| v.borrow_mut().child_fuel_exits.push((site, header)));
    }
    if op == GlobalHelper::NumericSegmentEnd.raw() && POISON_UNUSED_EXIT.with(Cell::get) {
        // SAFETY: the synchronous checked entry retains this same Invocation;
        // no reference crosses the delegated helper or generated continuation.
        let ctx = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
        let metadata = ctx.descriptor.metadata();
        let segment = metadata
            .compositions
            .parents
            .iter()
            .flat_map(|p| &p.segments)
            .find(|segment| {
                metadata
                    .compositions
                    .entry(segment.entry as usize)
                    .is_some()
                    && segment.sites.contains(&(site as u32))
            })
            .unwrap();
        let proof = segment.numeric.as_ref().unwrap();
        let homes = private_homes(metadata, proof.words);
        for word in 0..proof.words {
            // SAFETY: this is only a private word home in the suspended checked
            // entry. Neither a canonical owner nor a source operand is touched.
            assert_eq!(unsafe { *homes.add(word) }, u64::MAX - word as u64);
        }
        let used = proof
            .exit_argument_words(segment.frame_plan.as_ref().unwrap())
            .unwrap();
        let omitted = (0..proof.words)
            .filter(|word| used.binary_search(word).is_err())
            .collect::<Vec<_>>();
        for &word in &omitted {
            ctx.write_borrowed_word(word, u64::MAX - word as u64)
                .unwrap();
        }
        COUNTS.with(|v| {
            let mut counts = v.borrow_mut();
            counts.poisoned_exit_words += omitted.len();
            counts.checked_private_homes += proof.words;
            *counts.exit_modes.entry(a).or_default() += 1;
        });
    }
    if matches!(
        GlobalHelper::decode(op),
        GlobalHelper::ClosedTailEnd | GlobalHelper::NumericWritePrepare
    ) {
        // Read the admitted generated counters before settlement consumes them.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let metadata = ctx.descriptor.metadata();
        if let Some(id) = active_tail
            && let Some(phase) = metadata.closed_tails.regions[id]
                .numeric
                .as_ref()
                .and_then(|p| p.phase.as_ref())
        {
            for debit in &phase.summaries {
                let count = ctx.read_borrowed_word(2 + debit.counter).unwrap();
                COUNTS.with(|v| {
                    *v.borrow_mut()
                        .phase_summary_attempts
                        .entry(debit.site)
                        .or_default() += count
                });
            }
            let root = ctx.read_borrowed_word(2 + phase.loops[0].counter).unwrap();
            let children = phase
                .loops
                .iter()
                .skip(1)
                .map(|l| ctx.read_borrowed_word(2 + l.counter).unwrap())
                .sum::<u64>();
            let mode = if op == GlobalHelper::NumericWritePrepare.raw() {
                5
            } else {
                c
            };
            COUNTS.with(|v| {
                v.borrow_mut()
                    .phase_settlements
                    .push((mode, root, children, a))
            });
            if mode == 6 {
                let count = metadata.closed_tails.regions[id]
                    .numeric
                    .as_ref()
                    .unwrap()
                    .arrays
                    .iter()
                    .enumerate()
                    .filter(|(array, _)| {
                        let proof = metadata.closed_tails.regions[id].numeric.as_ref().unwrap();
                        if !proof.writes() && proof.result.direct_array().is_none() {
                            return false;
                        }
                        // Observe only this current synchronous private owner.
                        let ctx = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
                        ctx.state
                            .buffer_frames
                            .private_array_mut(id, *array)
                            .unwrap()
                            .is_some()
                    })
                    .count();
                COUNTS.with(|v| v.borrow_mut().cold_private_arrays.push(count));
            }
        }
    }
    let prepaid_segment = if op == GlobalHelper::NumericSegmentBegin.raw() {
        // SAFETY: only current counter numbers and immutable prepared prices
        // cross this synchronous callback; no owner or account is retained.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let layout = &ctx.descriptor.metadata().compositions;
        layout.entry(site as usize).and_then(|id| {
            let (_, segment) = layout.region(id)?;
            let paid = ctx.numeric_prepaid.is_some()
                && ctx.numeric_prepaid_region() == segment.prepaid_region;
            let proof = segment.numeric.as_ref().unwrap();
            Some((
                ctx.state.library.used().0,
                proof.compute - if paid { proof.source_work } else { 0 },
                paid,
                ctx.numeric_prepaid.is_some(),
            ))
        })
    } else {
        None
    };
    if prepaid_segment.is_some() {
        COUNTS.with(|v| v.borrow_mut().prepaid_segment_entry_work = None);
    }
    let terminal = if op == GlobalHelper::ClosedTailEnd.raw() && c == 0 {
        // SAFETY: only pointer numbers from the current private carrier are
        // retained across its synchronous terminal synchronization callback.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let metadata = ctx.descriptor.metadata();
        active_tail.and_then(|id| {
            let region = &metadata.closed_tails.regions[id];
            let proof = region.numeric.as_ref()?;
            let frame = proof.frame(proof.result.frame()?)?;
            let pointers = frame
                .array_bindings
                .iter()
                .filter_map(|&(physical, array)| {
                    let array = &proof.arrays[array];
                    if array.width == 0 {
                        return None;
                    }
                    let owner = ctx.numeric_array_owner(array).unwrap()?;
                    let mech_core::ValueData::Matrix(matrix) = owner.data() else {
                        return None;
                    };
                    Some((physical, array.schema, address(matrix.elements())))
                })
                .collect::<Vec<_>>();
            Some((id, pointers))
        })
    } else {
        None
    };
    let replacement = if op == GlobalHelper::Library.raw() {
        // SAFETY: the same checked helper is suspended; only pointer numbers
        // are retained, with no new Value pin that could change exclusivity.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let metadata = ctx.descriptor.metadata();
        metadata
            .calls
            .get(site as usize)
            .and_then(Option::as_ref)
            .filter(|call| call.supports_unsigned_matrix_replace())
            .and_then(|_| {
                let mech_engine::native_artifact::NativeIterationAction::LibraryCall {
                    operands,
                    output,
                    ..
                } = metadata.plan.blocks()[site as usize].action()
                else {
                    return None;
                };
                let value = ctx.state.arena.test_current_value(operands[0].get())?;
                let mech_core::ValueData::Matrix(matrix) = value.data() else {
                    return None;
                };
                matches!(matrix.elements(), mech_core::snapshot::SequenceView::U32(_))
                    .then(|| (output.get(), address(matrix.elements())))
            })
    } else {
        None
    };
    let first_change = if op == GlobalHelper::NumericWritePrepare.raw() {
        // SAFETY: the generated entry is suspended at this same synchronous
        // helper. Only an address is retained across the original callback.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let metadata = ctx.descriptor.metadata();
        let id = active_tail.unwrap();
        let region = &metadata.closed_tails.regions[id];
        let proof = region.numeric.as_ref().unwrap();
        use crate::native_artifact::program::prepare::readonly_numeric::Operation;
        let (Operation::Write { array, .. }
        | Operation::CellWrite { array, .. }
        | Operation::Append { array, .. }
        | Operation::AppendLeBytes { array, .. }) = proof.action(site as usize).unwrap()
        else {
            panic!("first change requires a numeric store");
        };
        let owner = ctx
            .numeric_array_owner(&proof.arrays[*array])
            .unwrap()
            .unwrap();
        let mech_core::ValueData::Matrix(matrix) = owner.data() else {
            panic!("numeric store requires packed words");
        };
        Some((id, *array, address(matrix.elements())))
    } else {
        None
    };
    // An explicit alias control retains the CURRENT immutable backing across
    // the selected secondary's factory call. Normal observations add no pin.
    let retained_alias = first_change.and_then(|(id, array, _)| {
        (FIRST_CHANGE_COPY_TARGET.with(Cell::get) == Some(id)).then(|| {
            // SAFETY: the checked helper is suspended; only an owned Value
            // clone, never a frame borrow, survives the original callback.
            let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
            let metadata = ctx.descriptor.metadata();
            let region = &metadata.closed_tails.regions[id];
            let owner = ctx
                .numeric_array_owner(&region.numeric.as_ref().unwrap().arrays[array])
                .unwrap()
                .unwrap()
                .clone();
            let before = owner.canonical_data_draft().unwrap();
            (id, owner, before)
        })
    });
    let old_copy_limit = if first_change.is_some_and(|(id, _, _)| {
        FIRST_CHANGE_COPY_TARGET
            .with(Cell::get)
            .is_none_or(|target| target == id)
    }) && let Some(limit) =
        FIRST_CHANGE_COPY_LIMIT.with(|v| v.replace(None))
    {
        // SAFETY: the owning helper is suspended. Deny only its original copy
        // admission; earlier source setup and generated fuel remain intact.
        let ctx = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
        Some(ctx.limits.max_cloned_bytes.replace(limit))
    } else {
        None
    };
    // SAFETY: unchanged arguments and result pointer from the checked entry.
    let status = unsafe { HELPER.with(Cell::get).unwrap()(context, site, op, a, b, c, out) };
    unsafe { after_work(context, site, op, before) };
    if op == GlobalHelper::ClosedTailEnd.raw() && c == 0 && status == 0 {
        // SAFETY: the delegated callback has returned and ended its exclusive
        // borrow of this same live Invocation. Observe the actual settled work.
        let invocation = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        COUNTS.with(|v| {
            v.borrow_mut()
                .closed_tail_work
                .insert(site, invocation.state.library.used().0)
        });
    }
    if let Some((id, owner, before)) = retained_alias {
        assert_eq!(owner.canonical_data_draft().unwrap(), before);
        // SAFETY: the owning helper returned; no generated code is running.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        if status != 0 && ctx.active_numeric_tail().is_none() {
            COUNTS.with(|v| v.borrow_mut().settled_copy_rejections.push(id));
        }
    }
    if matches!(
        GlobalHelper::decode(op),
        GlobalHelper::ClosedTailEnd | GlobalHelper::NumericWritePrepare
    ) {
        // SAFETY: the original callback returned; observe its current cursor.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let mode = if op == GlobalHelper::NumericWritePrepare.raw() {
            5
        } else {
            c
        };
        COUNTS.with(|v| {
            v.borrow_mut().tail_boundaries.push((
                site,
                op,
                mode,
                prior_route,
                ctx.numeric_prepaid_cursor(),
                status,
            ))
        });
    }
    if status == 0
        && let Some((id, pointers)) = terminal
    {
        // SAFETY: the callback has finished; its returned frame still owns the
        // managed fields. No Value clone or new ownership pin is introduced.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let _ = id;
        for (physical, schema, before) in pointers {
            let owner = ctx
                .state
                .buffer_frames
                .numeric_owner(physical, schema)
                .unwrap();
            let mech_core::ValueData::Matrix(matrix) = owner.data() else {
                panic!("terminal managed array")
            };
            let after = address(matrix.elements());
            COUNTS.with(|v| v.borrow_mut().terminal_backings.push((before, after)));
        }
    }
    if status == 0
        && let Some((output, before)) = replacement
    {
        // SAFETY: the original callback has returned. Its normal output arena
        // retains this current immutable result through the generated resume.
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        if let Some(value) = ctx.state.arena.test_current_value(output)
            && let mech_core::ValueData::Matrix(matrix) = value.data()
        {
            let after = address(matrix.elements());
            COUNTS.with(|v| {
                v.borrow_mut()
                    .replacement_backings
                    .push((site, before, after))
            });
        }
    }
    if let Some(previous) = old_copy_limit {
        // SAFETY: the original callback returned and its borrow has ended.
        unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() }
            .limits
            .max_cloned_bytes = previous;
    }
    if status == 0
        && let Some((id, array, before)) = first_change
    {
        // SAFETY: the delegated callback has ended; its private owner is now
        // retained by this invocation until the generated continuation resumes.
        let ctx = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
        let private = ctx
            .state
            .buffer_frames
            .private_array_mut(id, array)
            .unwrap()
            .as_ref()
            .unwrap();
        let after = address(private.elements());
        COUNTS.with(|v| {
            let mut counts = v.borrow_mut();
            counts.first_change_backings.push((before, after));
            counts.first_change_sites.push((site, id, before, after));
        });
    }
    if op == GlobalHelper::ClosedTailBegin.raw() && status == 0 {
        // SAFETY: the checked helper completed and retained its result cell.
        let selected = unsafe { *out };
        if selected == 1 {
            let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
            let metadata = ctx.descriptor.metadata();
            let id = metadata.closed_tails.initializers[site as usize]
                .or(metadata.closed_tails.sites[site as usize])
                .unwrap();
            COUNTS.with(|v| {
                v.borrow_mut()
                    .tail_entries
                    .push((site, id, ctx.numeric_prepaid_cursor()))
            });
            COUNTS.with(|v| {
                v.borrow_mut().tail_funding.push((
                    id,
                    site,
                    false,
                    ctx.read_borrowed_word(0).unwrap(),
                ))
            });
            if metadata.closed_tails.regions[id]
                .numeric
                .as_ref()
                .is_some_and(|p| p.phase.is_some())
            {
                COUNTS.with(|v| {
                    let mut counts = v.borrow_mut();
                    counts.phases += 1;
                    counts
                        .phase_initial_fuel
                        .push(ctx.read_borrowed_word(0).unwrap());
                    *counts.phase_sites.entry(site).or_default() += 1;
                });
            }
        }
    }
    if op == GlobalHelper::NumericWritePrepare.raw() && status == 0 {
        let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
        let metadata = ctx.descriptor.metadata();
        COUNTS.with(|v| {
            v.borrow_mut().tail_funding.push((
                active_tail.unwrap(),
                site,
                true,
                ctx.read_borrowed_word(0).unwrap(),
            ))
        });
        if active_tail.is_some_and(|id| {
            metadata.closed_tails.regions[id]
                .numeric
                .as_ref()
                .is_some_and(|p| p.phase.is_some())
        }) {
            COUNTS.with(|v| {
                v.borrow_mut()
                    .phase_write_fuel
                    .push(ctx.read_borrowed_word(0).unwrap())
            });
        }
    }
    if logical_op == GlobalHelper::NumericSegmentBegin.raw() && status == 0 {
        // SAFETY: the original helper has successfully filled its live result.
        let selected = unsafe { *out } >> u32::from(fused_numeric);
        if selected == 1
            && let Some((before, expected, paid, ancestor)) = prepaid_segment
        {
            // SAFETY: the callback returned, and this same Invocation retains
            // its current account. Observe the actual debit without changing it.
            let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
            let charged = ctx.state.library.used().0 - before;
            COUNTS.with(|v| {
                let mut counts = v.borrow_mut();
                // The account also observes the separately charged current
                // entry work. Credit removes only original source prices.
                let entry = counts.prepaid_segment_entry_work.take().unwrap();
                counts
                    .segment_charges
                    .push((site, charged, expected + entry, paid, ancestor));
                if paid {
                    counts
                        .prepaid_segment_charges
                        .push((charged, expected + entry));
                }
            });
        }
        if selected == 1 && POISON_UNUSED_EXIT.with(Cell::get) {
            // Poison the unused physical homes before selected SSA entry. The
            // body must initialize from arguments, and no exit may spill here.
            let ctx = unsafe { &*context.cast::<Invocation<'_, '_, '_>>() };
            let metadata = ctx.descriptor.metadata();
            let (_, segment) = metadata
                .compositions
                .region(metadata.compositions.entry(site as usize).unwrap())
                .unwrap();
            let words = segment.numeric.as_ref().unwrap().words;
            let homes = private_homes(metadata, words);
            for word in 0..words {
                // SAFETY: same checked private range as private_homes above.
                unsafe { *homes.add(word) = u64::MAX - word as u64 };
            }
            COUNTS.with(|v| v.borrow_mut().poisoned_private_homes += words);
        }
        COUNTS.with(|v| {
            let mut counts = v.borrow_mut();
            counts.selected += u64::from(selected == 1);
            if selected == 1 {
                *counts.selected_sites.entry(site).or_default() += 1;
            }
        });
    }
    status
}
fn address(view: mech_core::snapshot::SequenceView<'_>) -> usize {
    use mech_core::snapshot::SequenceView as S;
    match view {
        S::Bool(v) => v.as_ptr() as usize,
        S::I64(v) => v.as_ptr() as usize,
        S::F64(v) => v.as_ptr() as usize,
        S::U8(v) => v.as_ptr() as usize,
        S::U16(v) => v.as_ptr() as usize,
        S::U32(v) => v.as_ptr() as usize,
        S::U64(v) => v.as_ptr() as usize,
        _ => panic!("first-change observation requires exact packed scalar words"),
    }
}
pub(super) fn run(
    jit: &JitProgramArtifact,
    args: &[Value],
    outputs: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    Counts,
) {
    run_descriptor(jit, jit.descriptor(), args, outputs, policy, memory)
}

pub(super) fn run_restored(
    jit: &JitProgramArtifact,
    args: &[Value],
    outputs: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    Counts,
) {
    let descriptor = super::super::tests::restore_admitted_helper_descriptor(jit);
    run_descriptor(jit, &descriptor, args, outputs, policy, memory)
}

pub(super) fn run_with_first_change_copy_limit(
    jit: &JitProgramArtifact,
    args: &[Value],
    outputs: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
    restored: bool,
    limit: u64,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    Counts,
) {
    FIRST_CHANGE_COPY_LIMIT.with(|v| v.set(Some(limit)));
    let result = if restored {
        run_restored(jit, args, outputs, policy, memory)
    } else {
        run(jit, args, outputs, policy, memory)
    };
    assert!(FIRST_CHANGE_COPY_LIMIT.with(|v| v.get()).is_none());
    result
}

pub(super) fn run_with_secondary_copy_limit(
    jit: &JitProgramArtifact,
    args: &[Value],
    outputs: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
    restored: bool,
    region: usize,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    Counts,
) {
    FIRST_CHANGE_COPY_TARGET.with(|v| {
        assert!(v.replace(Some(region)).is_none());
    });
    let result = run_with_first_change_copy_limit(jit, args, outputs, policy, memory, restored, 0);
    FIRST_CHANGE_COPY_TARGET.with(|v| v.set(None));
    result
}

pub(in crate::native_artifact::program::runtime) fn run_descriptor(
    jit: &JitProgramArtifact,
    descriptor: &NativeProgramDescriptor,
    args: &[Value],
    outputs: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    Counts,
) {
    COUNTS.with(|v| *v.borrow_mut() = Counts::default());
    let entry = jit.test_checked_entry();
    let result = execute(
        descriptor,
        |raw: *mut Frame| {
            // SAFETY: execute retains the initialized frame throughout this call;
            // only the callback fields change and are restored before returning.
            unsafe {
                let previous = ((*raw).base.admit_next, (*raw).helper);
                let previous_locals = LOCALS
                    .with(|v| v.replace(((*raw).base.locals, (*raw).base.local_count as usize)));
                ADMIT.with(|v| v.set(Some(previous.0)));
                HELPER.with(|v| v.set(Some(previous.1)));
                (*raw).base.admit_next = admit;
                (*raw).helper = helper;
                let status = entry(raw);
                (*raw).base.admit_next = previous.0;
                (*raw).helper = previous.1;
                LOCALS.with(|v| v.set(previous_locals));
                ADMIT.with(|v| v.set(None));
                HELPER.with(|v| v.set(None));
                status
            }
        },
        args,
        outputs,
        policy,
        memory,
    );
    (
        result,
        COUNTS.with(|v| std::mem::take(&mut *v.borrow_mut())),
    )
}

pub(super) fn run_with_unused_exit_poison(
    jit: &JitProgramArtifact,
    args: &[Value],
    outputs: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
    restored: bool,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    Counts,
) {
    POISON_UNUSED_EXIT.with(|v| v.set(true));
    let result = if restored {
        run_restored(jit, args, outputs, policy, memory)
    } else {
        run(jit, args, outputs, policy, memory)
    };
    POISON_UNUSED_EXIT.with(|v| v.set(false));
    result
}

pub(in crate::native_artifact::program::runtime) fn product_epilogue(
    site: usize,
    nodes: usize,
    cells: usize,
    present: bool,
) {
    COUNTS.with(|c| {
        c.borrow_mut()
            .product_epilogues
            .push((site, nodes, cells, present))
    });
}

// Physical input admission, independent of logical source fees. `guarded`
// means the checked native product consumes this complete current bank.
pub(in crate::native_artifact::program::runtime) fn product_tree_storage(
    site: usize,
    tile: usize,
    right: usize,
) {
    COUNTS.with(|counts| {
        counts
            .borrow_mut()
            .product_tree_storage
            .push((site, tile, right))
    });
}
pub(in crate::native_artifact::program::runtime) fn product_input_validation(
    site: usize,
    cells: usize,
    guarded: bool,
) {
    COUNTS.with(|counts| {
        counts
            .borrow_mut()
            .product_input_validation
            .push((site, cells, guarded));
    });
}
pub(in crate::native_artifact::program::runtime) fn product_cancelled(site: usize) {
    COUNTS.with(|counts| counts.borrow_mut().product_cancellations.push(site));
}
