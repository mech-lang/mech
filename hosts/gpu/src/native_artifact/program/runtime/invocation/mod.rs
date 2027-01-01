//! Synchronous invocation borrows, dispatch and narrowly lent helper views.
use super::{NativeProgramExecutionError as Error, *};
use crate::native_artifact::iteration_runtime::ControlState;
use crate::native_artifact::program::runtime::maps::string::PublicationGeometry;
use crate::native_artifact::program::runtime::session::CallCacheLane;
use crate::native_artifact::{NativeValueHandle, NativeWorkMeter};
use mech_core::{MemoryBudgetLimits, Value};
use mech_engine::native_artifact::{NativeLibraryWorkBudget, NativeMatchValue};

mod buffer_frames;
mod captured_numeric;
pub(super) mod continuation;
mod helper_fallbacks;
mod histogram;
mod numeric_binary;
mod numeric_composite;
mod numeric_exits;
mod numeric_generator;
mod numeric_map;
mod numeric_map_banks;
mod numeric_phase_reductions;
mod numeric_prefix;
mod numeric_product_epilogues;
pub(in crate::native_artifact) use numeric_product_epilogues::ProductGeometries;
mod numeric_product_packs;
mod numeric_segments;
mod numeric_tree;
mod numeric_writes;
#[cfg(all(test, feature = "canonical-native-program"))]
mod paid_iterations;
mod readonly_numeric;
mod selected_calls;
mod string_reads;
mod uniform_fill;
mod unsigned_buffers;
mod utf8_read;
mod word_collections;
mod word_reads;
mod word_updates;

/// A synchronous reborrow with a map-specific surface, not execution authority.
/// The enclosing invocation still owns phase validation and terminal handling.
pub(in crate::native_artifact::program::runtime) struct MapExecution<'borrow, 'state, 'visit, 'plan>
{
    invocation: &'borrow mut Invocation<'state, 'visit, 'plan>,
}
impl<'borrow, 'state, 'visit, 'plan> MapExecution<'borrow, 'state, 'visit, 'plan> {
    pub(in crate::native_artifact::program::runtime) fn private_dictionary_eligible(&self) -> bool {
        self.invocation.worker.is_none() && !self.invocation.has_uninventoried_private_owners()
    }

    #[inline]
    pub(in crate::native_artifact::program::runtime) fn new(
        invocation: &'borrow mut Invocation<'state, 'visit, 'plan>,
    ) -> Self {
        Self { invocation }
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn descriptor(
        &self,
    ) -> &'plan NativeProgramDescriptor {
        self.invocation.descriptor
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn control(&self) -> &ControlState {
        &self.invocation.state.control
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn work(&mut self) -> &mut NativeWorkMeter {
        &mut self.invocation.state.control.work
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn library(&self) -> &NativeLibraryWorkBudget {
        &self.invocation.state.library
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn limits(&self) -> MemoryBudgetLimits {
        self.invocation.limits
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn consumed(&self) -> bool {
        self.invocation.state.consumed
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn stats(&mut self) -> &mut RuntimeStats {
        &mut self.invocation.state.stats
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arguments(&self) -> *mut u64 {
        self.invocation.arguments
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn argument_capacity(&self) -> usize {
        self.invocation.argument_capacity
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn result_lane(&self) -> *mut u64 {
        self.invocation.result
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn caches(&self) -> &CallCacheLane<'plan> {
        &self.invocation.state.call_caches
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn caches_and_library(
        &mut self,
    ) -> (&mut CallCacheLane<'plan>, &NativeLibraryWorkBudget) {
        (
            &mut self.invocation.state.call_caches,
            &self.invocation.state.library,
        )
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_copy_current(
        &mut self,
        slot: u32,
    ) -> Result<Value, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.copy_current(slot, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_current_handle(
        &mut self,
        slot: u32,
    ) -> Result<NativeValueHandle, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.current_handle(slot, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_check_virtual(
        &mut self,
        handle: NativeValueHandle,
    ) -> Result<(), Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.check_virtual(handle, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_get(
        &mut self,
        handle: NativeValueHandle,
    ) -> Result<&Value, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.get(handle, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_put(
        &mut self,
        slot: u32,
        value: &Value,
    ) -> Result<NativeValueHandle, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.put(slot, value, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn scalar(
        &mut self,
        value: NativeMatchValue,
        word: u64,
    ) -> Result<Value, Error> {
        self.invocation.scalar(value, word)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn retained_caller_geometry(
        &mut self,
        site: usize,
    ) -> Result<Option<PublicationGeometry>, Error> {
        self.invocation.retained_caller_geometry(site)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn retained_caller_fixed_geometry(
        &mut self,
        site: usize,
    ) -> Result<Option<u64>, Error> {
        self.invocation.retained_caller_fixed_geometry(site)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn retained_caller_dynamic_nodes(
        &self,
        site: usize,
    ) -> Result<u64, Error> {
        self.invocation.retained_caller_dynamic_nodes(site)
    }
    pub(in crate::native_artifact::program::runtime) fn retained_caller_dynamic_private_nodes(
        &self,
        site: usize,
    ) -> Result<u64, Error> {
        self.invocation.retained_caller_dynamic_private_nodes(site)
    }
    #[cfg(all(test, feature = "canonical-native-program"))]
    pub(in crate::native_artifact::program::runtime) fn retained_caller_fixed_inventory(
        &mut self,
    ) -> Result<Option<u64>, Error> {
        self.invocation.retained_caller_fixed_inventory()
    }
}

#[derive(Clone, Copy)]
pub(super) struct NumericPrepaid {
    region: usize,
    /// Deepest active traversal already paid before an exact cold edge.
    deepest: u32,
}
impl NumericPrepaid {
    /// Validated parents have smaller IDs, so no paid ancestor can be newer
    /// than the deepest paid iteration. This negative grants no source credit.
    fn may_include_iteration(self, wanted: Option<u32>) -> bool {
        wanted.is_some_and(|wanted| wanted <= self.deepest)
    }
}

pub(in crate::native_artifact::program::runtime) struct Invocation<'state, 'visit, 'plan> {
    pub(in crate::native_artifact::program::runtime) state: &'state mut ExecutionState<'plan>,
    pub(in crate::native_artifact::program::runtime) descriptor: &'plan NativeProgramDescriptor,
    pub(in crate::native_artifact::program::runtime) retirements: &'visit [u64],
    pub(in crate::native_artifact::program::runtime) progress: &'visit mut [u64],
    pub(in crate::native_artifact::program::runtime) borrowed_strings: Option<borrowed::State>,
    pub(in crate::native_artifact::program::runtime) closed_tail:
        Option<crate::native_artifact::program::runtime::invocation::tail::State>,
    pub(super) numeric_prepaid: Option<NumericPrepaid>,
    pub(super) numeric_binary: &'visit mut Option<numeric_binary::Pending>,
    pub(super) numeric_product: Option<Box<numeric_product_epilogues::Loan>>,
    // Scalar edge identity only; all owners remain in the inventoried frame/arena banks.
    pub(in crate::native_artifact::program::runtime) parent_continuation: continuation::Pending,
    pub(in crate::native_artifact::program::runtime) selected_join:
        Option<crate::native_artifact::program::runtime::invocation::joins::State>,
    pub(in crate::native_artifact::program::runtime) limits: MemoryBudgetLimits,
    pub(in crate::native_artifact::program::runtime) result: *mut u64,
    pub(in crate::native_artifact::program::runtime) arguments: *mut u64,
    pub(in crate::native_artifact::program::runtime) argument_capacity: usize,
    pub(in crate::native_artifact::program::runtime) error: Option<NativeProgramExecutionError>,
    pub(in crate::native_artifact::program::runtime) activation_phase: bool,
    pub(in crate::native_artifact::program::runtime) execution_limits: NativeExecutionLimits,
    // Worker-only receipts stay off the scalar caller's charged inline layout.
    pub(in crate::native_artifact::program::runtime) worker: Option<Box<parallel::Worker>>,
    pub(in crate::native_artifact::program::runtime) parallel_batch: Option<parallel::Batch>,
    pub(in crate::native_artifact::program::runtime) window_region: Option<(u32, u64)>,
    pub(in crate::native_artifact::program::runtime) histogram: Option<Box<histogram::Loan>>,
    pub(in crate::native_artifact::program::runtime) window_hashes: Option<
        Box<crate::native_artifact::program::runtime::invocation::window::hashes::WindowHashes>,
    >,
    pub(in crate::native_artifact::program::runtime) prefix: Option<prefix::State>,
    // Pins UTF-8 backing for this synchronous entry only.
    pub(in crate::native_artifact::program::runtime) line_window:
        Option<&'visit mech_engine::native_artifact::NativeTextLineWindow<'visit>>,
}
impl Invocation<'_, '_, '_> {
    #[cfg(all(test, feature = "canonical-native-program"))]
    pub(in crate::native_artifact::program::runtime) fn active_numeric_tail(
        &self,
    ) -> Option<usize> {
        self.closed_tail
            .as_ref()
            .and_then(|state| match state.region {
                tail::Region::Tail(id) => Some(id),
                tail::Region::Segment(_) => None,
            })
    }

    #[cfg(all(test, feature = "canonical-native-program"))]
    pub(in crate::native_artifact::program::runtime) fn numeric_tail_partial(&self) -> bool {
        self.closed_tail.as_ref().is_some_and(|state| state.partial)
    }

    #[cfg(all(test, feature = "canonical-native-program"))]
    pub(in crate::native_artifact::program::runtime) fn numeric_prepaid_cursor(
        &self,
    ) -> Option<(usize, u32)> {
        self.numeric_prepaid
            .map(|route| (route.region, route.deepest))
    }

    pub(in crate::native_artifact::program::runtime) fn numeric_prepaid_region(
        &self,
    ) -> Option<usize> {
        self.numeric_prepaid.map(|route| route.region)
    }

    fn numeric_source_prepaid(&self, site: usize) -> bool {
        let Some(route) = self.numeric_prepaid else {
            return false;
        };
        let metadata = self.descriptor.metadata();
        let region = &metadata.closed_tails.regions[route.region];
        let Some(proof) = &region.numeric else {
            return false;
        };
        if if proof.prepaid_sites.is_empty() {
            // Both inventories come from ordered sets and are independently
            // reconstructed on image load. Cold continuations can visit every
            // element of a large collection; do not scan the entire native
            // source inventory again at each ordinary source visit.
            proof.sites.binary_search(&site).is_err()
        } else {
            proof.prepaid_sites.binary_search(&site).is_err()
        } {
            return false;
        }
        let wanted = metadata.plan.blocks()[site].iteration();
        let mut at = route.deepest;
        loop {
            if wanted == Some(at) {
                return true;
            }
            if at == region.iteration {
                return false;
            }
            let Some(parent) = metadata.plan.iterations()[at as usize].as_ref().parent() else {
                return false;
            };
            at = parent;
        }
    }

    pub(in crate::native_artifact::program::runtime) fn control(
        &mut self,
    ) -> Control<'_, '_, NativeProgramDescriptor> {
        Control {
            state: &mut self.state.control,
            descriptor: self.descriptor,
            progress: self.progress,
            error: None,
        }
    }
}

impl Invocation<'_, '_, '_> {
    // Only the separate admitted transport bank changes. Immutable current
    // owner borrows can coexist with a write; no reference to this bank escapes
    // the callback, and generated code remains suspended until it returns.
    pub(in crate::native_artifact::program::runtime) fn write_borrowed_word(
        &self,
        index: usize,
        word: u64,
    ) -> Result<(), NativeProgramExecutionError> {
        if self.arguments.is_null() || index >= self.argument_capacity {
            return Err(invalid("borrowed String capture lane is too small"));
        }
        // SAFETY: the owning session registers this exact admitted lane.
        // Generated code is suspended; no reference survives this callback.
        unsafe {
            *self.arguments.add(index) = word;
        }
        Ok(())
    }
    pub(in crate::native_artifact::program::runtime) fn read_borrowed_word(
        &self,
        index: usize,
    ) -> Result<u64, NativeProgramExecutionError> {
        if self.arguments.is_null() || index >= self.argument_capacity {
            return Err(invalid("native reconciliation word outside admitted lane"));
        }
        // SAFETY: the owning session registers this exact admitted lane. The
        // generated entry is suspended and no Rust reference crosses execution.
        Ok(unsafe { *self.arguments.add(index) })
    }
    pub(in crate::native_artifact::program::runtime) fn write_window_arguments(
        &mut self,
        words: [u64; 5],
    ) -> Result<(), NativeProgramExecutionError> {
        if self.arguments.is_null() || self.argument_capacity < words.len() {
            return Err(invalid("compiled region argument lane is too small"));
        }
        // SAFETY: the owning session registers this exact disjoint five-word
        // lane. Generated code is suspended in this callback, and the loaned
        // canonical owners in call_inputs outlive its subsequent native read.
        unsafe { core::slice::from_raw_parts_mut(self.arguments, words.len()) }
            .copy_from_slice(&words);
        Ok(())
    }
    pub(in crate::native_artifact::program::runtime) fn needs_move(
        &self,
        site: usize,
    ) -> Option<(NativeMatchValue, NativeMatchValue)> {
        self.managed_move_operands(site)
            .filter(|_| !self.generated_action(site))
    }

    fn generated_action(&self, site: usize) -> bool {
        self.borrowed_action(site).is_some()
            || self.retained_native_action(site)
            || self.descriptor.metadata().scalar_aggregates.action(site).is_some()
    }

    fn managed_move_operands(&self, site: usize) -> Option<(NativeMatchValue, NativeMatchValue)> {
        let plan = &self.descriptor.metadata().plan;
        let pair = match plan.blocks()[site].action() {
            NativeIterationAction::Scalar(NativeMatchAction::Copy { source, output }) => {
                (*source, *output)
            }
            NativeIterationAction::Initialize { iteration } => {
                match plan.iterations()[*iteration as usize].as_ref() {
                    mech_engine::native_artifact::NativeControlLoopRef::Iteration(i) => {
                        (i.seed(), i.carrier())
                    }
                    mech_engine::native_artifact::NativeControlLoopRef::Tail(i) => {
                        (i.seed(), i.carrier())
                    }
                    _ => return None,
                }
            }
            NativeIterationAction::Latch { iteration } => {
                match plan.iterations()[*iteration as usize].as_ref() {
                    mech_engine::native_artifact::NativeControlLoopRef::Iteration(i) => {
                        (i.next(), i.carrier())
                    }
                    mech_engine::native_artifact::NativeControlLoopRef::Tail(i) => {
                        (i.next(), i.carrier())
                    }
                    _ => return None,
                }
            }
            _ => return None,
        };
        plan.values()[pair.1.get() as usize]
            .scalar_kind()
            .is_none()
            .then_some(pair)
    }
    pub(in crate::native_artifact::program::runtime) fn action_required(
        &self,
        site: usize,
    ) -> bool {
        let plan = &self.descriptor.metadata().plan;
        let required = match plan.blocks()[site].action() {
            NativeIterationAction::LibraryCall { .. }
            | NativeIterationAction::PrepareU64Range { .. }
            | NativeIterationAction::PrepareStringSpanSelector { .. }
            | NativeIterationAction::ProjectStringSpan { .. }
            | NativeIterationAction::ProjectStringMapEntry { .. }
            | NativeIterationAction::Structural { .. }
            | NativeIterationAction::CollectionBegin { .. }
            | NativeIterationAction::CollectionElement { .. }
            | NativeIterationAction::CollectionPush { .. }
            | NativeIterationAction::CollectionFinish { .. }
            | NativeIterationAction::TextJoinFinish { .. }
            | NativeIterationAction::HistogramQueryStep { .. }
            | NativeIterationAction::HistogramFinish { .. } => true,
            NativeIterationAction::Initialize { iteration } if matches!(
                plan.iterations()[*iteration as usize],
                mech_engine::native_artifact::NativeControlLoop::Collection(_)
            ) => true,
            NativeIterationAction::Initialize { .. }
            | NativeIterationAction::Latch { .. }
            | NativeIterationAction::Scalar(NativeMatchAction::Copy { .. }) => {
                self.managed_move_operands(site).is_some()
            }
            _ => false,
        };
        required && !self.generated_action(site)
    }
    pub(in crate::native_artifact::program::runtime) fn scalar(
        &mut self,
        value: NativeMatchValue,
        word: u64,
    ) -> Result<Value, NativeProgramExecutionError> {
        let descriptor = self.descriptor;
        let ty = &descriptor.metadata().plan.values()[value.get() as usize];
        let data = match ty.scalar_kind() {
            Some(NativeScalarKind::Bool) if word <= 1 => ValueDataDraft::Bool(word != 0),
            Some(NativeScalarKind::U8) => ValueDataDraft::U8(
                u8::try_from(word).map_err(|_| invalid("narrow scalar word exceeds its type"))?,
            ),
            Some(NativeScalarKind::U16) => ValueDataDraft::U16(
                u16::try_from(word).map_err(|_| invalid("narrow scalar word exceeds its type"))?,
            ),
            Some(NativeScalarKind::U32) => ValueDataDraft::U32(
                u32::try_from(word).map_err(|_| invalid("narrow scalar word exceeds its type"))?,
            ),
            Some(NativeScalarKind::U64) => ValueDataDraft::U64(word),
            Some(NativeScalarKind::I64) => ValueDataDraft::I64(word as i64),
            Some(NativeScalarKind::F64) => ValueDataDraft::F64(F64Bits::from_bits(word)),
            _ => return Err(invalid("invalid scalar helper operand")),
        };
        // Covers construction, validation, ownership import AND retirement on
        // any later failed insertion. No allocation happens before admission.
        let work =
            mech_engine::native_artifact::NativePreparedLibraryCall::scalar_argument_setup_work(
                descriptor.metadata().scalar_bytes,
            )
            .ok_or_else(|| invalid("scalar setup work overflow"))?;
        self.state
            .control
            .work
            .charge(NativeExecutionPhase::Setup, work)?;
        let memory = self.state.library.memory_budget();
        let mut reservation = memory.reserve_capacity(descriptor.metadata().scalar_bytes)?;
        ValueDraft {
            schema: ty.schema(),
            shape_values: Box::new([]),
            data,
        }
        .finalize(&SnapshotValidationContext::with_shared_schemas(
            &descriptor.metadata().schemas,
        ))
        .map_err(NativeProgramExecutionError::Snapshot)?
        .into_memory_budget(&mut reservation)
        .map_err(Into::into)
    }
    #[inline(always)]
    pub(in crate::native_artifact::program::runtime) fn helper(
        &mut self,
        site: u64,
        operation: u64,
        args: [u64; 3],
    ) -> Result<Option<u64>, NativeProgramExecutionError> {
        let tag = GlobalHelper::decode(operation);
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|c| c.has_numeric_generator())
            && tag != GlobalHelper::NumericGeneratorFinish
        {
            return Err(invalid("helper while native generator loan is active"));
        }
        if self
            .numeric_product
            .as_ref()
            .is_some_and(|loan| tag != loan.finish_tag())
        {
            return Err(invalid("helper while product epilogue loan is active"));
        }
        if self.numeric_binary.is_some() && tag != GlobalHelper::NumericBinaryFinish {
            return Err(invalid(
                "helper while native matrix arithmetic loan is active",
            ));
        }
        if self.histogram.is_some() && tag != GlobalHelper::HistogramFinish {
            return Err(invalid("helper while compiled histogram loan is active"));
        }
        if self
            .prefix
            .as_ref()
            .is_some_and(|prefix| prefix.paused.is_some())
        {
            return Err(invalid("helper after native prefix checkpoint"));
        }
        if tag == GlobalHelper::ClosedTailEnd {
            let site = usize::try_from(site).map_err(|_| invalid("closed Tail site overflow"))?;
            return self.end_closed_tail(site, args);
        }
        if tag == GlobalHelper::ClosedTailBegin {
            let site = usize::try_from(site).map_err(|_| invalid("closed Tail site overflow"))?;
            return self.begin_closed_tail(site, args);
        }
        if tag == GlobalHelper::NumericWritePrepare {
            let site = usize::try_from(site)
                .map_err(|_| invalid("numeric materialization site overflow"))?;
            return self.prepare_numeric_write(site, args);
        }
        if tag == GlobalHelper::NumericSegmentEnd {
            return self.end_numeric_segment(
                usize::try_from(site).map_err(|_| invalid("parent segment site overflow"))?,
                args,
            );
        }
        if self.closed_tail.is_some() {
            return Err(invalid(
                "ordinary helper while closed Tail fuel is outstanding",
            ));
        }
        if matches!(
            tag,
            GlobalHelper::ParallelRun
                | GlobalHelper::ParallelTake
                | GlobalHelper::ParallelYield
                | GlobalHelper::ParallelEnter
        ) {
            return self.parallel_helper(
                usize::try_from(site).map_err(|_| invalid("parallel helper site overflow"))?,
                operation,
                args,
            );
        }
        if matches!(
            tag,
            GlobalHelper::PrefixPause
                | GlobalHelper::PrefixBorrowedResume
                | GlobalHelper::PrefixTailResume
                | GlobalHelper::PrefixScanned
        ) {
            return self.prefix_helper(site, operation, args);
        }
        // Native path interiors have no callback. A selected map operation
        // admits its own observable boundary before reading any operands or
        // mutating storage. Canonical/refused execution keeps ordinary visits.
        if (tag == GlobalHelper::MapOwnerCall && self.retained_native_call(site as usize))
            || (tag == GlobalHelper::MapOwnerSpan && self.retained_native_span(site as usize))
        {
            self.visit(site)?;
        }
        if self.state.control.previous.map(u64::from) != Some(site) {
            return Err(invalid("helper outside exact admitted visit"));
        }
        let site = site as usize;
        if tag == GlobalHelper::MapKeys {
            return self.borrowed_map_keys_call(site, args);
        }
        if tag == GlobalHelper::MapMatrixKey {
            return self.matrix_map_key_call(site, args);
        }
        if matches!(
            tag,
            GlobalHelper::HistogramPrepare | GlobalHelper::HistogramFinish
        ) {
            return self.histogram_helper(site, tag, args);
        }
        #[cfg(all(test, feature = "canonical-native-program"))]
        crate::native_artifact::program::runtime::collections::before_span_helper(self, site)?;
        let descriptor = self.descriptor;
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|collections| collections.has_utf8_read())
            && tag != GlobalHelper::Utf8ReadFinish
        {
            return Err(invalid("helper while native String lookup loan is active"));
        }
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|state| state.has_uniform_fill())
            && tag != GlobalHelper::UniformFillFinish
        {
            return Err(invalid("helper while native fill loan is active"));
        }
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|state| state.has_numeric_map())
            && tag != GlobalHelper::NumericMapFinish
        {
            return Err(invalid("helper while native numeric map loan is active"));
        }
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|state| state.has_numeric_reduction())
            && tag != GlobalHelper::NumericReductionFinish
        {
            return Err(invalid(
                "helper while a numeric reduction completion is pending",
            ));
        }
        if matches!(
            tag,
            GlobalHelper::NumericBinaryPrepare | GlobalHelper::NumericBinaryFinish
        ) {
            return self.numeric_binary_helper(site, tag, args);
        }
        if matches!(
            tag,
            GlobalHelper::NumericProductPrepare | GlobalHelper::NumericProductFinish
        ) {
            return self.numeric_product_helper(site, tag, args);
        }
        if matches!(
            tag,
            GlobalHelper::NumericProductPackPrepare | GlobalHelper::NumericProductPackFinish
        ) {
            return self.numeric_product_pack_helper(site, tag, args);
        }
        if tag == GlobalHelper::NumericTransposeFinish {
            return self.finish_numeric_transpose(site, args);
        }
        if tag == GlobalHelper::NumericReductionFinish {
            return self.finish_numeric_reduction(site, args);
        }
        if tag == GlobalHelper::MapSeedFrame {
            return self.seed_frame_call(site, args);
        }
        if tag == GlobalHelper::MapOwnerConstructorCheck {
            return self.retained_constructor_check(site, args);
        }
        if matches!(
            tag,
            GlobalHelper::BorrowedRecordMapProject | GlobalHelper::BorrowedRecordMapRead
        ) {
            return self.borrowed_record_map_helper(site, tag, args);
        }
        if tag == GlobalHelper::Library && self.borrowed_record_map_pending(site) {
            return Err(invalid("ordinary helper at borrowed Record Map read"));
        }
        if tag == GlobalHelper::ClosedTailBegin {
            return self.begin_closed_tail(site, args);
        }
        if tag == GlobalHelper::NumericSegmentBegin {
            return self.begin_numeric_segment(site, args);
        }
        if matches!(
            tag,
            GlobalHelper::MapOwnerBegin
                | GlobalHelper::MapOwnerBeginBorrowedValues
                | GlobalHelper::MapOwnerCall
                | GlobalHelper::MapOwnerEnd
                | GlobalHelper::MapDictionaryEnd
                | GlobalHelper::MapOwnerSpan
        ) {
            return self.retained_map_helper(site, operation, args);
        }
        if matches!(
            tag,
            GlobalHelper::FrozenMapCopy | GlobalHelper::FrozenMapRead
        ) {
            return self.frozen_map_helper(site, operation, args);
        }
        if self.frozen_native_action(site)
            || self.retained_native_action(site)
            || self.retained_native_call(site)
            || self.retained_native_exit(site)
            || self.retained_native_span(site)
        {
            return Err(invalid("ordinary helper at retained native map site"));
        }
        if tag == GlobalHelper::BorrowedStringsPrepare {
            return self.prepare_borrowed_strings(site, args);
        }
        if tag == GlobalHelper::BorrowedStringFailure {
            return self.borrowed_string_failure(site, args);
        }
        if self.borrowed_action(site).is_some() {
            return Err(invalid("ordinary helper at native borrowed String site"));
        }
        if descriptor
            .metadata()
            .scalar_aggregates
            .action(site)
            .is_some()
        {
            return Err(invalid("helper at native-only aggregate site"));
        }
        if tag == GlobalHelper::WindowPrepare {
            self.prepare_window_region(site, args)
        } else if tag == GlobalHelper::WindowFinish {
            self.finish_window_region(site, args)
        } else if tag == GlobalHelper::StringMapPrepare {
            self.prepare_string_map_region(site, args)
        } else if tag == GlobalHelper::StringMapFinish {
            self.finish_string_map_region(site, args)
        } else if tag == GlobalHelper::WordCollectionPrepare {
            self.prepare_word_collection(site, args)
        } else if tag == GlobalHelper::WordCollectionFinish {
            self.finish_word_collection(site, args)
        } else if tag == GlobalHelper::JoinMapPrepare {
            self.prepare_join_map_chunk(site, args)
        } else if tag == GlobalHelper::JoinMapFinish {
            self.finish_join_map_chunk(site, args)
        } else if self.window_region.is_some() {
            Err(invalid("helper while compiled String loans are active"))
        } else if tag == GlobalHelper::StructuralObservation {
            if self.state.consumed || args != [0; 3] {
                return Err(invalid("duplicate or malformed structural observation"));
            }
            if let Some(result) = self.buffer_frame_action(site, tag, &[])? {
                self.state.consumed = true;
                return Ok(result);
            }
            self.canonical_structural_observation(site)
        } else if tag == GlobalHelper::Library {
            if self.state.consumed {
                return Err(invalid("duplicate library helper"));
            }
            let NativeIterationAction::LibraryCall {
                operands, output, ..
            } = descriptor.metadata().plan.blocks()[site].action()
            else {
                return Err(invalid("library helper outside selected call"));
            };
            if args[0] != self.arguments as u64
                || args[1] != operands.len() as u64
                || args[2] != 0
                || operands.len() > self.argument_capacity
            {
                return Err(invalid("library helper operand lane mismatch"));
            }
            // SAFETY: execute owns and initializes this disjoint word lane,
            // registers its exact pointer/capacity above, and retains it for
            // the synchronous entry. Native code is suspended in this callback;
            // no Rust reference to the lane survives across native writes.
            let words = unsafe { core::slice::from_raw_parts(self.arguments, operands.len()) };
            if let Some(result) = self.prepared_library_call(site, words)? {
                self.state.consumed = true;
                return Ok(result);
            }
            if let Some(result) = self.line_matrix_call(site, words)? {
                self.state.consumed = true;
                return Ok(result);
            }
            if self.captured_line_element_call(site, words)? {
                self.state.consumed = true;
                return Ok(None);
            }
            if self.selected_join_call(site, words)? {
                self.state.consumed = true;
                return Ok(self.join_map_is_fusing().then_some(1));
            }
            self.canonical_library_call(site, operands, *output, words)
        } else if tag == GlobalHelper::Move {
            if self.state.consumed {
                return Err(invalid("duplicate managed move"));
            }
            let (source, output) = self
                .needs_move(site)
                .ok_or_else(|| invalid("move outside managed copy/carrier"))?;
            let frame_move = self.buffer_frame_action(site, tag, &[])?.is_some();
            if !frame_move && self.move_joined_map(source.get(), output.get())? {
                self.state.consumed = true;
                return Ok(None);
            }
            if !frame_move {
                self.state.arena.copy_current_to(
                    source.get(),
                    output.get(),
                    &mut self.state.control.work,
                )?;
            }
            if let NativeIterationAction::Latch { iteration } =
                descriptor.metadata().plan.blocks()[site].action()
                && matches!(
                    descriptor.metadata().plan.iterations()[*iteration as usize],
                    mech_engine::native_artifact::NativeControlLoop::Tail(_)
                )
            {
                self.retire_tail_locals(*iteration, RetirementKind::TailLatch)?;
            }
            self.state.consumed = true;
            Ok(None)
        } else if matches!(
            tag,
            GlobalHelper::Utf8ReadPrepare | GlobalHelper::Utf8ReadFinish
        ) {
            self.utf8_read_helper(site, tag, args)
        } else if matches!(
            tag,
            GlobalHelper::UniformFillPrepare | GlobalHelper::UniformFillFinish
        ) {
            self.uniform_fill_helper(site, tag, args)
        } else if matches!(
            tag,
            GlobalHelper::NumericMapPrepare | GlobalHelper::NumericMapFinish
        ) {
            self.numeric_map_helper(site, tag, args)
        } else if matches!(
            tag,
            GlobalHelper::NumericGeneratorPrepare | GlobalHelper::NumericGeneratorFinish
        ) {
            self.numeric_generator_helper(site, tag, args)
        } else if tag == GlobalHelper::Collection {
            if self.state.consumed || args[2] != 0 {
                return Err(invalid("duplicate collection helper"));
            }
            self.collection_helper(site, args)
        } else {
            self.typed_output_helper(site, tag, args)
        }
    }
    #[cold]
    fn check_source_visit_loans(&self) -> Result<(), NativeProgramExecutionError> {
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|c| c.has_numeric_generator())
        {
            return Err(invalid(
                "source visit while native generator loan is active",
            ));
        }
        if self.numeric_product.is_some() {
            return Err(invalid(
                "source visit while product epilogue loan is active",
            ));
        }
        if self.numeric_binary.is_some() {
            return Err(invalid(
                "source visit while matrix arithmetic loan is active",
            ));
        }
        if self.histogram.is_some() {
            return Err(invalid(
                "source visit while compiled histogram loan is active",
            ));
        }

        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|collections| collections.has_utf8_read())
        {
            return Err(invalid(
                "source visit while native String lookup loan is active",
            ));
        }
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|state| state.has_uniform_fill())
        {
            return Err(invalid("source visit while native fill loan is active"));
        }
        if self
            .state
            .collections
            .as_ref()
            .is_some_and(|state| state.has_numeric_map())
        {
            return Err(invalid(
                "source visit while native numeric map loan is active",
            ));
        }
        if self
            .prefix
            .as_ref()
            .is_some_and(|prefix| prefix.paused.is_some())
        {
            return Err(invalid("visit after native prefix checkpoint"));
        }
        if self.closed_tail.is_some() {
            return Err(invalid(
                "ordinary visit while closed Tail fuel is outstanding",
            ));
        }
        if self.window_region.is_some() {
            return Err(invalid("compiled String loans escaped their region"));
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::runtime) fn visit(
        &mut self,
        site: u64,
    ) -> Result<(), NativeProgramExecutionError> {
        let collection_loan = self.state.collections.as_ref().is_some_and(|state| {
            state.has_numeric_generator()
                | state.has_utf8_read()
                | state.has_uniform_fill()
                | state.has_numeric_map()
        });
        if collection_loan
            | self.numeric_product.is_some()
            | self.numeric_binary.is_some()
            | self.histogram.is_some()
            | self.prefix.as_ref().is_some_and(|prefix| prefix.paused.is_some())
            | self.closed_tail.is_some()
            | self.window_region.is_some()
        {
            self.check_source_visit_loans()?;
        }
        if self.activation_phase
            && self
                .descriptor
                .metadata()
                .plan
                .activation_boundary()
                .map(u64::from)
                == Some(site)
        {
            return Err(invalid(
                "activation checkpoint must return before its fresh visit",
            ));
        }
        if !self.state.consumed
            && let Some(previous) = self.state.control.previous
            && self.action_required(previous as usize)
        {
            return Err(invalid("entry omitted current required helper"));
        }
        let previous = self.admission_predecessor(site)?;
        self.complete_parent_continuation(previous, site)?;
        // A native scalar/aggregate latch has no managed move callback. Retire the
        // OTHER managed loop locals after that generated copy, before the next
        // visit, exactly as the managed latch used to do. Aggregate words own
        // no heap payload and are absent from the retirement inventory.
        if let Some(previous) = previous
            && let NativeIterationAction::Latch { iteration } =
                self.descriptor.metadata().plan.blocks()[previous as usize].action()
            && let mech_engine::native_artifact::NativeControlLoop::Tail(tail) =
                &self.descriptor.metadata().plan.iterations()[*iteration as usize]
            && (self
                .descriptor
                .metadata()
                .scalar_aggregates
                .action(previous as usize)
                .is_some()
                || self.retained_native_action(previous as usize)
                || self.descriptor.metadata().plan.values()[tail.carrier().get() as usize]
                    .scalar_kind()
                    .is_some())
        {
            self.retire_tail_locals(*iteration, RetirementKind::TailLatch)?;
        }
        let index =
            usize::try_from(site).map_err(|_| invalid("program visit site outside descriptor"))?;
        if let Some(worker) = &self.worker
            && !self
                .descriptor
                .metadata()
                .parallel
                .regions
                .get(worker.region)
                .is_some_and(|region| region.contains(index as u32))
        {
            return Err(invalid("worker visited outside its outlined source body"));
        }
        let block = self
            .descriptor
            .metadata()
            .plan
            .blocks()
            .get(index)
            .ok_or_else(|| invalid("program visit site outside descriptor"))?;
        self.validate_selected_join_boundary(index)?;
        if let Some(state) = &self.state.collections {
            state.validate_span_boundary(block.action())?;
        }
        let prepaid = self.numeric_source_prepaid(index);
        #[cfg(test)]
        if prepaid {
            super::composition_tests::observe::prepaid_source_visit(index);
        }
        let group = self
            .descriptor
            .metadata()
            .map_admission
            .group(index)
            .filter(|group| match group.owner {
                Some(owner) => self.state.map_owners.has_retained_binding(owner),
                None => {
                    group.start() as usize == index
                        && self.worker.is_none()
                        && self
                            .state
                            .library
                            .unscoped_remaining()
                            .is_some_and(|remaining| remaining.0 >= group.work)
                        && self
                            .state
                            .control
                            .work
                            .limit()
                            .checked_sub(self.state.control.work.used())
                            .is_some_and(|remaining| remaining >= group.work)
                }
            });
        #[cfg(test)]
        super::composition_tests::observe::trace_collection(format_args!(
            "visit {site} scalar-group={:?} individual={} prepaid={prepaid}",
            group.map(|g| (g.start(), g.work)), self.descriptor.metadata().visits[index].work
        ));
        if group.is_some_and(|group| u64::from(group.start()) != site) {
            return Err(invalid("ordinary visit inside admitted scalar group"));
        }
        // Closed numeric membership excludes ordinary scalar groups. A later
        // grouping extension must prove its own paid coverage, not inherit it.
        if prepaid && group.is_some() {
            return Err(invalid(
                "prepaid numeric visit overlaps a scalar admission group",
            ));
        }
        if previous.is_none() && self.worker.is_some() {
            let worker = self.worker.as_ref().unwrap();
            let region = self
                .descriptor
                .metadata()
                .parallel
                .regions
                .get(worker.region)
                .ok_or_else(|| invalid("worker entry proof missing"))?;
            if site != u64::from(region.begin) || group.is_some() {
                return Err(invalid("worker entry outside constructor proof"));
            }
            self.control().visit_outlined_entry(site, region.begin)?;
        } else if prepaid {
            #[cfg(test)]
            let already_paid = self.state.control.work.used();
            self.control().visit_prepaid_from(site, previous)?;
            #[cfg(test)]
            assert_eq!(
                self.state.control.work.used(),
                already_paid,
                "a prepaid source visit must neither debit twice nor renew work"
            );
        } else {
            self.control()
                .visit_from(site, group.map(|group| group.work), previous)?;
        }
        self.arm_parent_continuation(index)?;
        self.state.scalar_path = group
            .filter(|group| group.owner.is_none())
            .map(|group| group.start());
        self.state.map_owners.closed_exit = None;
        if let Some(route) = self.numeric_prepaid {
            let metadata = self.descriptor.metadata();
            let mech_engine::native_artifact::NativeControlLoop::Tail(tail) =
                &metadata.plan.iterations()[route.deepest as usize]
            else {
                return Err(invalid("prepaid continuation lost its Tail"));
            };
            if index == tail.latch() as usize || index == tail.finish() as usize {
                self.numeric_prepaid =
                    if route.deepest == metadata.closed_tails.regions[route.region].iteration {
                        None
                    } else {
                        Some(NumericPrepaid {
                            region: route.region,
                            deepest: tail
                                .parent()
                                .ok_or_else(|| invalid("prepaid continuation lost its ancestor"))?,
                        })
                    };
            }
        }
        let descriptor = self.descriptor;
        if let Some(mech_engine::native_artifact::NativeBorrowedStringAction::Equal { .. }) =
            self.borrowed_action(index)
        {
            self.state.library.charge(32, 32).map_err(|error| {
                NativeProgramExecutionError::Collection {
                    origin: block.origin(),
                    error,
                }
            })?;
        }
        if let crate::native_artifact::iteration_abi::Progress::Exit(iteration) =
            descriptor.metadata().visits[index].progress
        {
            if self.borrowed_strings.as_ref().is_some_and(|state| {
                descriptor.metadata().borrowed_strings.regions[state.region]
                    .proof
                    .iteration()
                    == iteration
            }) {
                self.borrowed_strings = None;
            }
            match descriptor.metadata().plan.iterations()[iteration as usize] {
                mech_engine::native_artifact::NativeControlLoop::Tail(_) => {
                    // Retain the final return for the following generated copy.
                    self.retire_tail_locals(iteration, RetirementKind::TailExit)?;
                }
                mech_engine::native_artifact::NativeControlLoop::Collection(_) => {
                    let mut state = self
                        .state
                        .collections
                        .take()
                        .ok_or_else(|| invalid("collection exit without state"))?;
                    let result = state.release_source(&mut CollectionExecution::new(self), iteration);
                    self.state.collections = Some(state);
                    result?;
                }
                _ => {}
            }
        }
        if self.state.control.completed
            && self
                .state
                .collections
                .as_ref()
                .is_some_and(|state| !state.is_complete())
        {
            return Err(invalid("completion with an active collection builder"));
        }
        if self.state.control.completed && self.has_retained_maps() {
            return Err(invalid("completion with an active retained map owner"));
        }
        if self.state.control.completed && self.parent_continuation.is_pending() {
            return Err(invalid("completion with pending parent child edge"));
        }
        if let Some(state) = self.state.collections.as_mut() {
            state.advance_numeric_reduction_visit(
                self.descriptor,
                index,
                self.state.control.visits,
            )?;
        }
        self.state.consumed = false;
        // Keep the actual admitted anchor. The next callback must belong to
        // this prepaid path's exact frontier; interior failures retain their
        // original source sites. No synthetic per-instruction visits occur.
        Ok(())
    }

    /// Read the same proved predecessor at visits and phase checkpoints.
    /// A paid entry remains stored until the next boundary is actually visited.
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn admission_predecessor(
        &self,
        site: u64,
    ) -> Result<Option<u32>, NativeProgramExecutionError> {
        Ok(
            if let Some((from, to)) = self.state.map_owners.closed_exit {
                if self.state.control.previous != Some(from) || site != u64::from(to) {
                    return Err(invalid("visit outside closed map exit frontier"));
                }
                Some(from)
            } else if let Some(previous) = self.state.control.previous
                && let Some(group) = self
                    .descriptor
                    .metadata()
                    .map_admission
                    .group(previous as usize)
                && self.admission_active(group)
            {
                if previous != group.start() {
                    return Err(invalid("native path lost its entry"));
                }
                Some(
                    group
                        .predecessor(
                            u32::try_from(site)
                                .map_err(|_| invalid("map path frontier overflow"))?,
                        )
                        .ok_or_else(|| invalid("visit outside prepaid native path frontier"))?,
                )
            } else {
                self.state.control.previous
            },
        )
    }

    fn admission_active(
        &self,
        group: &crate::native_artifact::program::prepare::map_admission::Group,
    ) -> bool {
        match group.owner {
            Some(owner) => self.state.map_owners.has_retained_binding(owner),
            None => self.state.scalar_path == Some(group.start()),
        }
    }

    /// The existing one-word callback result is scratch between helpers.
    /// Scalar interiors contain no helper that could overwrite this decision.
    pub(in crate::native_artifact::program::runtime) fn scalar_admission_word(
        &self,
        site: u64,
    ) -> Option<u64> {
        self.descriptor
            .metadata()
            .map_admission
            .group(site as usize)
            .filter(|group| group.owner.is_none())
            .map(|group| u64::from(self.state.scalar_path == Some(group.start())))
    }

    pub(in crate::native_artifact::program::runtime) fn failure_site(
        &self,
        raw: u64,
    ) -> Result<u32, NativeProgramExecutionError> {
        let previous = self
            .state
            .control
            .previous
            .ok_or_else(|| invalid("program failure before visit"))?;
        let site = u32::try_from(raw).map_err(|_| invalid("program failure origin mismatch"))?;
        if site == previous {
            return Ok(site);
        }
        let layout = &self.descriptor.metadata().map_admission;
        if let Some(group) = layout.group(previous as usize)
            && self.admission_active(group)
            && group.start() == previous
            && group.sites.contains(&site)
        {
            return Ok(site);
        }
        Err(invalid("program failure origin mismatch"))
    }

    pub(in crate::native_artifact::program::runtime) fn retire_tail_locals(
        &mut self,
        iteration: u32,
        kind: RetirementKind,
    ) -> Result<(), NativeProgramExecutionError> {
        self.retire_keys(iteration)?;
        self.retire_frozen(iteration)?;
        let slots = self
            .descriptor
            .metadata()
            .retirements
            .slots(self.retirements, iteration, kind)
            .map_err(invalid)?;
        self.state
            .map_owners
            .retire_borrowed_keys(slots, &mut self.state.control.work)?;
        super::retirement::run(
            slots,
            &self.descriptor.metadata().frame_retirements,
            &mut self.state.buffer_frames,
            &mut self.state.arena,
            &mut self.state.control.work,
            self.descriptor
                .metadata()
                .cleanup_effects
                .get(iteration, kind),
        )
        .map(|_| ())
    }
}

/// The collection owner receives only admitted values, its input bank, ledger
/// and the exact continuation operations needed by existing selected sinks.
pub(in crate::native_artifact::program::runtime) struct CollectionExecution<
    'borrow,
    'state,
    'visit,
    'plan,
> {
    invocation: &'borrow mut Invocation<'state, 'visit, 'plan>,
}
impl<'borrow, 'state, 'visit, 'plan> CollectionExecution<'borrow, 'state, 'visit, 'plan> {
    pub(in crate::native_artifact::program::runtime) fn arena_check_virtual(
        &mut self,
        handle: NativeValueHandle,
    ) -> Result<(), Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.check_virtual(handle, &mut state.control.work)?)
    }

    #[inline]
    pub(in crate::native_artifact::program::runtime) fn new(
        invocation: &'borrow mut Invocation<'state, 'visit, 'plan>,
    ) -> Self {
        Self { invocation }
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn descriptor(
        &self,
    ) -> &'plan NativeProgramDescriptor {
        self.invocation.descriptor
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn work(&mut self) -> &mut NativeWorkMeter {
        &mut self.invocation.state.control.work
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn library(&self) -> &NativeLibraryWorkBudget {
        &self.invocation.state.library
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn limits(&self) -> MemoryBudgetLimits {
        self.invocation.limits
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn caches(&self) -> &CallCacheLane<'plan> {
        &self.invocation.state.call_caches
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn caches_and_library(
        &mut self,
    ) -> (&mut CallCacheLane<'plan>, &NativeLibraryWorkBudget) {
        (
            &mut self.invocation.state.call_caches,
            &self.invocation.state.library,
        )
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_entry_is_current(
        &self,
        slot: u32,
    ) -> Result<bool, Error> {
        Ok(self
            .invocation
            .state
            .arena
            .native_entry_preview(slot, &self.invocation.state.control.work)?
            .is_some())
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_copy_current(
        &mut self,
        slot: u32,
    ) -> Result<Value, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.copy_current(slot, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_current_handle(
        &mut self,
        slot: u32,
    ) -> Result<NativeValueHandle, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.current_handle(slot, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_get(
        &mut self,
        handle: NativeValueHandle,
    ) -> Result<&Value, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.get(handle, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_put(
        &mut self,
        slot: u32,
        value: &Value,
    ) -> Result<NativeValueHandle, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.put(slot, value, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn scalar(
        &mut self,
        value: NativeMatchValue,
        word: u64,
    ) -> Result<Value, Error> {
        self.invocation.scalar(value, word)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn ledger(&self) -> &ControlState {
        &self.invocation.state.control
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn control(
        &mut self,
    ) -> Control<'_, '_, NativeProgramDescriptor> {
        self.invocation.control()
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn inputs(&self) -> &[Option<Value>] {
        self.invocation.state.call_inputs.values()
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn inputs_mut(
        &mut self,
    ) -> &mut [Option<Value>] {
        self.invocation.state.call_inputs.values_mut()
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn progress(&self) -> &[u64] {
        self.invocation.progress
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn retirements(&self) -> &'visit [u64] {
        self.invocation.retirements
    }
    pub(in crate::native_artifact::program::runtime) fn frozen_retirement_work(
        &self,
    ) -> Result<u64, Error> {
        self.invocation.frozen_retirement_work()
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn worker(
        &self,
    ) -> &Option<Box<parallel::Worker>> {
        &self.invocation.worker
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn retire_frozen(
        &mut self,
        iteration: u32,
    ) -> Result<(), Error> {
        self.invocation.retire_frozen(iteration)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn initialize_joined_map(
        &mut self,
        iteration: u32,
        source: u32,
    ) -> Result<Option<u64>, Error> {
        self.invocation.initialize_joined_map(iteration, source)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn take_joined_map(
        &mut self,
        region: &mech_engine::native_artifact::NativeStringMapRegion,
    ) -> Result<Option<joins::Mapped>, Error> {
        self.invocation.take_joined_map(region)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_current_retained_bytes(
        &mut self,
        slot: u32,
    ) -> Result<Option<u64>, Error> {
        let state = &mut *self.invocation.state;
        Ok(state
            .arena
            .current_retained_bytes(slot, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_retire_current(
        &mut self,
        slot: u32,
    ) -> Result<(), Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.retire_current(slot, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_retire_current_matching(
        &mut self,
        slot: u32,
        owner: &Value,
    ) -> Result<(), Error> {
        let state = &mut *self.invocation.state;
        Ok(state
            .arena
            .retire_current_matching(slot, owner, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn arena_take(
        &mut self,
        handle: NativeValueHandle,
    ) -> Result<Value, Error> {
        let state = &mut *self.invocation.state;
        Ok(state.arena.take(handle, &mut state.control.work)?)
    }
    #[inline]
    pub(in crate::native_artifact::program::runtime) fn charge_input_bank_headers(
        &mut self,
    ) -> Result<(), Error> {
        let state = &mut *self.invocation.state;
        collections::charge(
            &mut state.control.work,
            amount(state.call_inputs.funded_len(), 16, 128)?,
        )
    }
}
/// Read-only accounting/observation access is statically dispatched. It cannot
/// lend mutable phase state or manufacture a native visit or resource permit.
pub(in crate::native_artifact::program::runtime) trait CollectionRead {
    fn descriptor(&self) -> &NativeProgramDescriptor;
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn library(&self) -> &NativeLibraryWorkBudget;
    fn limits(&self) -> MemoryBudgetLimits;
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn ledger(&self) -> &ControlState;
    fn progress(&self) -> &[u64];
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn arena_test_current_value(&self, slot: u32) -> Option<&Value>;
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn arena_test_handle_value(&self, handle: NativeValueHandle) -> Option<&Value>;
}
impl CollectionRead for Invocation<'_, '_, '_> {
    #[inline]
    fn progress(&self) -> &[u64] {
        self.progress
    }

    #[inline]
    fn descriptor(&self) -> &NativeProgramDescriptor {
        self.descriptor
    }
    #[inline]
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn library(&self) -> &NativeLibraryWorkBudget {
        &self.state.library
    }
    #[inline]
    fn limits(&self) -> MemoryBudgetLimits {
        self.limits
    }
    #[inline]
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn ledger(&self) -> &ControlState {
        &self.state.control
    }
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn arena_test_current_value(&self, slot: u32) -> Option<&Value> {
        self.state.arena.test_current_value(slot)
    }
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn arena_test_handle_value(&self, handle: NativeValueHandle) -> Option<&Value> {
        self.state.arena.test_handle_value(handle)
    }
}
impl CollectionRead for CollectionExecution<'_, '_, '_, '_> {
    #[inline]
    fn progress(&self) -> &[u64] {
        self.invocation.progress
    }

    #[inline]
    fn descriptor(&self) -> &NativeProgramDescriptor {
        self.invocation.descriptor
    }
    #[inline]
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn library(&self) -> &NativeLibraryWorkBudget {
        &self.invocation.state.library
    }
    #[inline]
    fn limits(&self) -> MemoryBudgetLimits {
        self.invocation.limits
    }
    #[inline]
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn ledger(&self) -> &ControlState {
        &self.invocation.state.control
    }
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn arena_test_current_value(&self, slot: u32) -> Option<&Value> {
        self.invocation.state.arena.test_current_value(slot)
    }
    #[cfg(all(test, feature = "canonical-native-program"))]
    fn arena_test_handle_value(&self, handle: NativeValueHandle) -> Option<&Value> {
        self.invocation.state.arena.test_handle_value(handle)
    }
}

pub(in crate::native_artifact::program::runtime) mod borrowed;

pub(in crate::native_artifact::program::runtime) mod caller_geometry;

pub(in crate::native_artifact::program::runtime) mod tail;

pub(in crate::native_artifact::program::runtime) mod parallel;

pub(in crate::native_artifact::program::runtime) mod joins;

pub(in crate::native_artifact::program::runtime) mod prefix;

pub(in crate::native_artifact::program::runtime) mod window;
