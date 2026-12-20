//! Existing same-Plan numeric phases through a compact concrete array boundary.
//! The generic source CFG remains the fallback when an actual writable owner
//! is shared. Real unit append growth uses the existing concrete array helper.
use super::checked_entry::resources::ResourceModule;
use super::profile_inputs::SelectedProfiles;
use super::{
    arrays::Arrays,
    compile_jobs::{Pool, RecordedModule},
    immutable_arrays::LiteralViews,
    layout::Layout,
    owner_flow::OwnerFlow,
    phase_bodies::PhaseBodies,
    phase_storage, vector_guard_facts,
};
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use crate::native_artifact::codegen::compilation_policy::PhaseBodySharing;
use crate::native_artifact::codegen::route_work::RouteWorkCollector;
use crate::native_artifact::codegen::{
    common::ssa_words::Words,
    control::plan::CodePlan,
    options::{CompilationControls, OptimizationOptions},
};
use crate::native_artifact::program::{
    codegen::{append_run::PacketSpans, cfg_cleanup, numeric_minimal},
    prepare::{PreparedNativeProgram, readonly_numeric::Operation},
};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, compiled_stack_bytes, offset},
};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{AbiParam, Block, FuncRef, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::NativeProgramFacts;
use std::collections::{BTreeMap, BTreeSet};
#[path = "phase_function.rs"]
mod function;
#[path = "private_phase.rs"]
mod private;
#[path = "phase_seed.rs"]
mod seeded_histograms;
pub(in crate::native_artifact) use private::{HANDOFF as PRIVATE_HANDOFF, PrivatePhase};
pub(super) use seeded_histograms::{define_seeded_histograms, prove_seeded_histograms};

// Only this caller constructs the contract and emits its current-view guards.
// General matrices retain the original native body, not a weakened index rule.
pub(in crate::native_artifact) struct VectorContract {
    guards: Vec<(usize, bool)>,
    // The caller tests these exact fixed-view lengths before either body.
    admitted_lengths: Vec<(usize, u64)>,
    // Hints for a locally dispatched vector alternative. Only a successful
    // comparison with a current packet length can establish a new floor.
    index_limits: BTreeMap<usize, u64>,
    // This caller adopts and guards additional fixed lengths from the fast body.
    extend_bounds: bool,
    // Only a refused private body can add relational guards to its caller.
    extend_spans: bool,
}
impl VectorContract {
    fn additional(
        proof: &crate::native_artifact::program::prepare::readonly_numeric::Proof,
        existing: &[(usize, u64, bool)],
    ) -> Option<Self> {
        let accessed = proof
            .actions
            .iter()
            .filter_map(|(_, action)| match action {
                Operation::Read { array, .. } | Operation::Write { array, .. } => Some(*array),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        let guards = accessed
            .into_iter()
            .filter(|array| !existing.iter().any(|&(old, _, _)| old == *array))
            .map(|array| (array, proof.arrays[array].appends))
            .collect::<Vec<_>>();
        (!guards.is_empty()).then(|| Self {
            guards,
            index_limits: BTreeMap::new(),
            extend_bounds: false,
            extend_spans: false,
            admitted_lengths: existing
                .iter()
                .filter_map(|&(array, length, grows)| (!grows).then_some((array, length)))
                .collect(),
        })
    }
    fn fixed_views(
        &mut self,
        prepared: &PreparedNativeProgram,
        proof: &crate::native_artifact::program::prepare::readonly_numeric::Proof,
    ) {
        use mech_core::{DimensionExpr, SchemaBody};
        use mech_engine::native_artifact::NativeIterationAction;
        for &(array, grows) in &self.guards {
            let view = &proof.arrays[array];
            if grows || !view.writable {
                continue;
            }
            let Some(block) = prepared.plan().blocks().get(view.witness) else {
                continue;
            };
            let NativeIterationAction::LibraryCall { template, .. } = block.action() else {
                continue;
            };
            let Some(SchemaBody::Matrix { dimensions, .. }) =
                template.inputs().first().map(|input| input.body())
            else {
                continue;
            };
            if let [DimensionExpr::Constant(rows), DimensionExpr::Constant(cols)] = dimensions.as_ref()
                && let Some(limit) = rows.checked_mul(*cols)
            {
                self.index_limits.insert(array, limit);
            }
        }
    }

    pub(in crate::native_artifact) fn arrays(&self) -> impl Iterator<Item = usize> + '_ {
        self.guards.iter().map(|&(array, _)| array)
    }
}
struct VectorAlternative {
    function: FuncId,
    contract: VectorContract,
    guarded_lengths: Vec<(usize, u64)>,
}

// Only the compact caller can construct this contract. Its current owner
// must pass the existing uniqueness gate before the additional capacity gate.
pub(in crate::native_artifact) struct NoGrowth {
    pub(super) array: usize,
    countdown: usize,
    append_value_forwarding: bool,
    append_capacity_words: Option<[usize; 2]>,
    append_spans: std::cell::Cell<Option<PacketSpans>>,
}
impl NoGrowth {
    fn derive(
        prepared: &PreparedNativeProgram,
        facts: &NativeProgramFacts<'_>,
        region: &crate::native_artifact::program::prepare::tail::Region,
    ) -> Option<Self> {
        let proof = region.numeric.as_ref()?;
        let phase = proof.phase.as_ref()?;
        if !proof.exits.is_empty() || phase.checked_children || !phase.cold.is_empty() {
            return None;
        }
        let mut appends = proof.actions.iter().filter(|(_, a)| a.grows());
        let (Some((site, Operation::Append { array, .. })), None) =
            (appends.next(), appends.next())
        else {
            return None;
        };
        let array = *array;
        if proof.arrays.iter().enumerate().any(|(index, view)| {
            view.writable != (index == array) || view.appends != (index == array)
        }) || proof
            .actions
            .iter()
            .any(|(_, a)| matches!(a, Operation::Fallback))
        {
            return None;
        }
        let field = crate::native_artifact::program::prepare::numeric_phase::unit_append_countdown(
            facts,
            &region.tail,
            &prepared.metadata().buffer_frames,
            &prepared.metadata().scalar_aggregates,
            *site,
        )?;
        let countdown = proof
            .fields(region.tail.carrier().get())?
            .get(field)
            .copied()
            .flatten()?;
        let append_value_forwarding = proof.arrays[array].width == 8
            && proof.actions.iter().all(|(_, action)| {
                matches!(action,
                Operation::Append { array: target, .. } if *target == array)
                    || matches!(
                        action,
                        Operation::Aggregate
                            | Operation::Frame
                            | Operation::ArrayCopy
                            | Operation::Length { .. }
                            | Operation::Read { .. }
                    )
            })
            && proof
                .frames
                .iter()
                .all(|frame| frame.scalar_slots().all(|slot| slot < proof.scalar_words));
        let append_capacity_words = (|| {
            let packet = numeric_minimal::input_words(proof, region.tail.carrier().get()).ok()?;
            let word = |slot| packet.iter().position(|&candidate| candidate == slot);
            Some([word(proof.view(array))?, word(proof.capacity(array)?)?])
        })();
        Some(Self {
            array,
            countdown,
            append_value_forwarding,
            append_capacity_words,
            append_spans: std::cell::Cell::new(None),
        })
    }

    pub(in crate::native_artifact) fn permits_append_value_forwarding(&self) -> bool {
        self.append_value_forwarding
    }

    pub(in crate::native_artifact) fn append_capacity_words(&self) -> Option<[usize; 2]> {
        self.append_capacity_words
    }

    pub(in crate::native_artifact) fn bind_append_spans(&self, spans: PacketSpans) -> bool {
        if self.append_spans.get().is_some_and(|current| current != spans) {
            return false;
        }
        self.append_spans.set(Some(spans));
        true
    }

    pub(in crate::native_artifact) fn proves_append(&self, array: usize, maximum: usize) -> bool {
        self.array == array && maximum == 1
    }
}
struct NoGrowthAlternative {
    function: Option<FuncId>,
    array: usize,
    countdown_slot: usize,
    composed: Option<function::Composed>,
    refuse_growth: bool,
    append_spans: Option<PacketSpans>,
}

enum Output {
    Stack(usize),
    Word(usize),
}

pub(super) struct Phase {
    compiler_inputs: CompilationInputs,
    pub header: usize,
    pub exit: usize,
    function: FuncId,
    vector: Option<VectorAlternative>,
    refuse_general_vector: bool,
    no_growth: Option<NoGrowthAlternative>,
    inputs: Vec<usize>,
    arrays: Vec<(usize, bool)>,
    fixed_arrays: Vec<usize>,
    entry_bounds: Vec<(usize, u64, bool)>,
    entry_spans: Vec<cfg_cleanup::admitted_spans::Admission>,
    entry_halfwords: Vec<usize>,
    invariant_views: BTreeSet<usize>,
    outputs: Vec<(usize, Output)>,
    output_owners: Vec<usize>,
    result_words: usize,
    packet_words: (usize, usize),
    summary: serde_json::Value,
    observe: bool,
    private: Option<PrivatePhase>,
    relative_error_origins: bool,
    histogram: Option<function::Histogram>,
    seeded: Option<cfg_cleanup::grouped_histogram::seeded::Seeded>,
    fixed_transform_scalars: Option<usize>,
    history_port: Option<(usize, crate::native_artifact::compact_runtime::HistoryLayout)>,
}
impl Phase {
    #[cfg(feature = "early-region-emission")]
    pub(super) fn word_effects(
        &self,
        owners: &OwnerFlow,
    ) -> Vec<(usize, super::word_boundary::Effects)> {
        use super::word_boundary::Effects;
        let effects =
            |site: usize, outputs: &[(usize, Output)], output_owners: &[usize], normal: bool| {
                let mut effect = Effects::default();
                for &word in &self.inputs {
                    effect.read(word);
                }
                for &word in &self.entry_halfwords {
                    effect.read(word);
                }
                for span in &self.entry_spans {
                    for word in span
                        .begin_word
                        .into_iter()
                        .chain([span.end_word, span.length_word])
                    {
                        effect.read(word);
                    }
                }
                for &(base, _) in &self.arrays {
                    for word in base..base + 6 {
                        effect.read(word);
                    }
                }
                for &word in output_owners {
                    if owners.live_at_entry(self.header, word) {
                        effect.read(word);
                    }
                }
                // The normal adapter refreshes writable current views before
                // publishing outputs. Stack results are deliberately opaque here.
                let mut updated = BTreeSet::new();
                if normal {
                    for (array, &(base, writable)) in self.arrays.iter().enumerate() {
                        if writable && !self.invariant_views.contains(&array) {
                            for word in base..base + 6 {
                                effect.write(word);
                                updated.insert(word);
                            }
                        }
                    }
                }
                let parallel = !normal || !self.invariant_views.is_empty();
                if parallel {
                    for (_, source) in outputs {
                        if let Output::Word(source) = *source {
                            effect.read(source);
                        }
                    }
                }
                for &(destination, ref source) in outputs {
                    if !parallel && let Output::Word(source) = *source {
                        effect.read(source);
                    }
                    effect.write(destination);
                    if let Output::Word(source) = *source
                        && !updated.contains(&source)
                    {
                        effect.copy_lane(destination, source);
                    }
                    // In the sequential publication form, a later Word reads the
                    // refreshed home. Do not claim an incoming-value copy for it.
                    if !parallel {
                        updated.insert(destination);
                    }
                }
                if normal
                    && self
                        .compiler_inputs
                        .var_os("MECH_PHASE_OWNER_TRANSFER")
                        .is_some()
                {
                    for (_, source) in self.owner_transfers(owners) {
                        effect.clear(source);
                    }
                }
                for word in owners.retire_bypass(self.header, site, output_owners) {
                    effect.read(word);
                    effect.clear(word);
                }
                (site, effect)
            };
        std::iter::once(effects(self.exit, &self.outputs, &self.output_owners, true))
            .chain(
                self.private
                    .iter()
                    .flat_map(|p| &p.handoffs)
                    .map(|exit| effects(exit.site, &exit.outputs, &exit.owners, false)),
            )
            .collect()
    }
    pub fn checked_traversal_key(&self) -> Option<FuncId> {
        (self.relative_error_origins && !self.refuse_general_vector).then_some(self.function)
    }
    pub fn summary(&self, owners: &OwnerFlow) -> serde_json::Value {
        let mut summary = self.summary.clone();
        if self
            .compiler_inputs
            .var_os("MECH_PHASE_OWNER_TRANSFER")
            .is_some()
            || self
                .compiler_inputs
                .var_os("MECH_PHASE_OWNER_MOVE_CENSUS")
                .is_some()
        {
            summary["exit_owner_transfers"] = serde_json::json!(self.owner_transfers(owners));
        }
        if !self.invariant_views.is_empty() {
            summary["invariant_input_views"] = serde_json::json!(self.invariant_views);
        }
        summary
    }
    fn owner_transfers(&self, owners: &OwnerFlow) -> Vec<(usize, usize)> {
        select_exit_owner_transfers(
            &self.outputs,
            &self.output_owners,
            &self.arrays,
            self.result_words,
            &owners.retire_bypass(self.header, self.exit, &self.output_owners),
        )
    }
    pub fn destinations(&self) -> Vec<usize> {
        std::iter::once(self.exit)
            .chain(
                self.private
                    .iter()
                    .flat_map(|p| p.handoffs.iter().map(|e| e.site)),
            )
            .collect()
    }
    pub fn packet_words(&self) -> (usize, usize) {
        self.packet_words
    }

    fn guard_vector_geometry(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        vector: &VectorAlternative,
        declined: Block,
        vector_guards: &mut Option<&mut Vec<vector_guard_facts::Guard>>,
    ) {
        // Keep length tests separate from unit-dimension proofs. A short
        // view must still execute the general body from the original start.
        for &(array, minimum) in &vector.guarded_lengths {
            let length = words.read(b, self.arrays[array].0 + 1);
            let enough = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, length, minimum as i64);
            let next = b.create_block();
            b.ins().brif(enough, next, &[], declined, &[]);
            b.switch_to_block(next);
        }
        for &(array, grows) in &vector.contract.guards {
            let base = self.arrays[array].0;
            let rows = words.read(b, base + 3);
            let columns = words.read(b, base + 4);
            let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
            let flat = if grows {
                row
            } else {
                let column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
                b.ins().bor(row, column)
            };
            let next = b.create_block();
            let branch = b.ins().brif(flat, next, &[], declined, &[]);
            if let Some(guards) = vector_guards {
                guards.push(vector_guard_facts::Guard {
                    header: self.header,
                    array,
                    branch,
                });
            }
            b.switch_to_block(next);
        }
    }

    fn growth_admission(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        no_growth: &NoGrowthAlternative,
    ) -> (Value, Value) {
        let base = self.arrays[no_growth.array].0;
        let length = words.read(b, base + 1);
        let capacity = words.read(b, base + 2);
        let remaining = words.read(b, no_growth.countdown_slot);
        let valid = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
        let available = b.ins().isub(capacity, length);
        let fits = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, remaining, available);
        let mut enough = b.ins().band(valid, fits);
        if let Some(spans) = no_growth.append_spans {
            use cranelift_codegen::cursor::{Cursor, FuncCursor};

            let [output, cache, literals] = [spans.output[0], spans.cache[0], spans.literals]
                .map(|word| words.read(b, self.inputs[word]));
            let cache_length = words.read(b, self.inputs[spans.cache[1]]);
            let block = b.current_block().expect("phase guard has a current block");
            let mut cursor = FuncCursor::new(b.func).at_bottom(block);
            let separated =
                spans.guard(&mut cursor, [output, cache, literals], capacity, cache_length);
            enough = b.ins().band(enough, separated);
        }
        (remaining, enough)
    }

    fn composed_admission(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        composed: &function::Composed,
        remaining: Value,
        consider_record_count: bool,
    ) -> Value {
        let admission = composed.admission;
        let cursor = words.read(b, self.inputs[admission.cursor_word]);
        let cache_length = words.read(b, self.arrays[admission.cache].0 + 1);
        let cost_length = words.read(b, self.arrays[admission.costs].0 + 1);
        let nonnegative = b
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, cursor, remaining);
        let within = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, cursor, cache_length);
        // Dense codes are an immutable object table. The old
        // record threshold amortizes filling a private cost cache.
        // Keep the actual cursor, length and cost admission checks.
        let work = consider_record_count.then(|| {
            let records = b.ins().isub(cursor, remaining);
            b.ins().icmp_imm(
                IntCC::UnsignedGreaterThanOrEqual,
                records,
                admission.minimum_records as i64,
            )
        });
        let readable = b.ins().icmp_imm(
            IntCC::UnsignedGreaterThanOrEqual,
            cost_length,
            admission.minimum_costs as i64,
        );
        let geometry = b.ins().band(nonnegative, within);
        let ready = work.map_or(readable, |work| b.ins().band(work, readable));
        b.ins().band(geometry, ready)
    }

    pub(super) fn resumes_source(&self) -> bool {
        self.private.as_ref().is_some_and(|phase| !phase.handoffs.is_empty())
    }

    pub(super) fn history_worker(&self) -> Option<super::checked_entry::HistoryWorker> {
        Some(super::checked_entry::HistoryWorker {
            port: self.history_port?.0,
            layout: self.history_port?.1,
            fill: self.vector.as_ref()?.function,
        })
    }

    pub(super) fn fixed_replay(&self) -> Option<([Option<FuncId>; 2], u8)> {
        // Match the emission order and the call identities. A vector
        // callback cannot replace the fallback selected by its guard.
        let bodies = match &self.vector {
            Some(vector) => [Some(vector.function), Some(self.function)],
            None => [Some(self.function), None],
        };
        Some((bodies, u8::try_from(self.fixed_transform_scalars?).ok()?))
    }

    pub fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        storage: &Arrays,
        packets: &phase_storage::Slots,
        owners: &OwnerFlow,
        layout: &Layout,
        destination: Block,
        source_blocks: &[Option<Block>],
        error: Block,
        root_entry: bool,
        checked_outline: bool,
        outline: Option<&mut super::checked_entry::resources::OutlinePackets>,
        mut phase_effects: Option<PhaseEffects<'_>>,
        seeded: Option<&seeded_histograms::Route>,
        mut vector_guards: Option<&mut Vec<vector_guard_facts::Guard>>,
    ) -> Result<(), NativeCompileError> {
        let next_call = std::cell::Cell::new(0);
        let outline = std::cell::RefCell::new(outline);
        let mark_call = |b: &mut FunctionBuilder<'_>, call, target| {
            if checked_outline {
                let ordinal = next_call.get();
                let marker = super::checked_entry::production_marks::outline_call(self.header, ordinal)
                    .ok_or_else(|| super::checked_entry::invalid("outlined production call identity is too large"))?;
                b.func.set_srcloc(call, marker);
                if let Some(outline) = outline.borrow_mut().as_mut() {
                    outline.calls.insert(marker.bits(), target);
                }
                next_call.set(ordinal + 1);
            }
            Ok::<_, NativeCompileError>(())
        };
        let observe = observer(module, b, self.observe)?;
        let fallback = b.create_block();
        if self.refuse_general_vector
            && let Some(vector) = &self.vector
        {
            // A geometry refusal enters the same checked continuation as an
            // owner refusal. The view words are available before inspecting
            // owners or preparing the phase packets.
            self.guard_vector_geometry(b, words, vector, fallback, &mut vector_guards);
        }
        for &(base, writable) in &self.arrays {
            if !writable {
                continue;
            }
            let owner = words.read(b, base + 5);
            let inspect = b.create_block();
            let next = b.create_block();
            b.ins().brif(owner, inspect, &[], fallback, &[]);
            b.switch_to_block(inspect);
            let count = b.ins().load(types::I64, MemFlags::new(), owner, 0);
            let unique = b.ins().icmp_imm(IntCC::Equal, count, 1);
            let branch = b.ins().brif(unique, next, &[], fallback, &[]);
            if let Some(effects) = &mut phase_effects {
                let cranelift_codegen::ir::ValueDef::Result(load, 0) = b.func.dfg.value_def(count)
                else { unreachable!("phase owner count has a load") };
                effects.owners.push(super::checked_entry::production_owner_access::OwnerAccess::unique(
                    b.func, effects.owners.len(), effects.site.1, owner, load, branch,
                )?);
            }
            b.switch_to_block(next);
        }
        for &array in &self.fixed_arrays {
            let base = self.arrays[array].0;
            let length = words.read(b, base + 1);
            let capacity = words.read(b, base + 2);
            let mut fits = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
            // A fixed writable extent shares the capacity refusal edge.
            for span in self
                .entry_spans
                .iter()
                .filter(|span| span.begin_word.is_none() && span.length_word == base + 1)
            {
                let end = words.read(b, span.end_word);
                let within = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, length);
                fits = b.ins().band(fits, within);
            }
            let next = b.create_block();
            b.ins().brif(fits, next, &[], fallback, &[]);
            b.switch_to_block(next);
        }
        // Refusal resumes the original root CFG before any phase action.
        // Length floors survive successful appends; pointers are never cached.
        for &(array, minimum, grows) in &self.entry_bounds {
            let base = self.arrays[array].0;
            let length = words.read(b, base + 1);
            let rows = words.read(b, base + 3);
            let columns = words.read(b, base + 4);
            let enough =
                b.ins()
                    .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, length, minimum as i64);
            let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
            let flat = if grows {
                row
            } else {
                let column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
                b.ins().bor(row, column)
            };
            let valid = b.ins().band(enough, flat);
            let next = b.create_block();
            b.ins().brif(valid, next, &[], fallback, &[]);
            b.switch_to_block(next);
        }
        let mut halfwords = self.entry_halfwords.split_first();
        for span in &self.entry_spans {
            let Some(begin) = span.begin_word else {
                continue;
            };
            let begin = words.read(b, begin);
            let end = words.read(b, span.end_word);
            let length = words.read(b, span.length_word);
            let ordered = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, begin, end);
            let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, length);
            let mut valid = b.ins().band(ordered, fits);
            if span.minimum_length != 0 {
                let enough = b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThanOrEqual,
                    length,
                    span.minimum_length as i64,
                );
                valid = b.ins().band(valid, enough);
            }
            if let Some((&first, rest)) = halfwords.take() {
                // Check the carried words on the same refusal edge as the span.
                let combined = rest.iter().fold(words.read(b, first), |bits, &word| {
                    let value = words.read(b, word);
                    b.ins().bor(bits, value)
                });
                let narrow = b.ins().icmp_imm(
                    IntCC::UnsignedLessThanOrEqual,
                    combined,
                    i64::from(u16::MAX),
                );
                valid = b.ins().band(valid, narrow);
            }
            let next = b.create_block();
            b.ins().brif(valid, next, &[], fallback, &[]);
            b.switch_to_block(next);
        }
        if halfwords.is_some() {
            return Err(backend("halfword admission lacks a scalar span guard"));
        }
        if let Some(observe) = observe.filter(|_| self.vector.is_none()) {
            let header = b.ins().iconst(types::I64, self.header as i64);
            let yes = b.ins().iconst(types::I64, 1);
            b.ins().call(observe, &[storage.heap, header, yes]);
        }
        let dense = self.no_growth.as_ref().and_then(|growth| {
            (root_entry
                && growth.function.is_none()
                && self
                    .compiler_inputs
                    .var_os("MECH_COMPACT_GUARD_DENSE_BEFORE_PACKET")
                    .is_some())
            .then(|| {
                (
                    growth,
                    growth
                        .composed
                        .as_ref()
                        .expect("selected dense composition"),
                )
            })
        });
        if let Some((growth, composed)) = dense {
            let (remaining, enough) = self.growth_admission(b, words, growth);
            let ready = self.composed_admission(b, words, composed, remaining, false);
            let admitted = b.ins().band(enough, ready);
            let packet = b.create_block();
            b.ins().brif(admitted, packet, &[], fallback, &[]);
            b.switch_to_block(packet);
        }
        let (input_words, output_words) = self.packet_words();
        let input = packets.input_for_call(input_words, output_words)?;
        for (at, &slot) in self.inputs.iter().enumerate() {
            let value = words.read(b, slot);
            b.ins().stack_store(value, input, offset(at)?);
        }
        if !self
            .private
            .as_ref()
            .is_some_and(PrivatePhase::compact_packet)
        {
            let writable = self.arrays.iter().filter(|a| a.1).count();
            for (at, &(base, _)) in self.arrays.iter().filter(|a| a.1).enumerate() {
                let owner = words.read(b, base + 5);
                b.ins()
                    .stack_store(owner, input, offset(self.inputs.len() + at)?);
            }
            for (at, &array) in self.fixed_arrays.iter().enumerate() {
                let capacity = words.read(b, self.arrays[array].0 + 2);
                b.ins()
                    .stack_store(capacity, input, offset(self.inputs.len() + writable + at)?);
            }
        }
        let prior = self
            .output_owners
            .iter()
            .filter(|&&slot| owners.live_at_entry(self.header, slot))
            .map(|&slot| words.read(b, slot))
            .collect::<Vec<_>>();
        let input = b.ins().stack_addr(types::I64, input, 0);
        let out = packets.output_address(b, input_words, output_words)?;
        let phase_timer = if root_entry
            && self
                .compiler_inputs
                .var_os("MECH_COMPACT_PROFILE_PHASE_CALLS")
                .is_some()
        {
            let mut signature = module.make_signature();
            signature.params.extend([AbiParam::new(types::I64); 2]);
            let callback = module
                .declare_function(
                    "mech_compact_profile_phase_call",
                    Linkage::Import,
                    &signature,
                )
                .map_err(backend)?;
            let callback = module.declare_func_in_func(callback, b.func);
            let header = b.ins().iconst(types::I64, self.header as i64);
            let enter = b.ins().iconst(types::I64, 0);
            b.ins().call(callback, &[header, enter]);
            Some((callback, header))
        } else {
            None
        };
        let replay = self
            .fixed_transform_scalars
            .filter(|_| root_entry && observe.is_none() && phase_timer.is_none());
        let call_fixed = |module: &mut M, b: &mut FunctionBuilder<'_>, target| {
            let function = module.declare_func_in_func(target, b.func);
            let call = if root_entry && observe.is_none() && phase_timer.is_none()
                && self.history_worker().is_some_and(|worker| worker.fill == target)
            {
                let mut signature = module.make_signature();
                signature.params.extend([AbiParam::new(types::I64); 4]);
                signature.returns.extend([AbiParam::new(types::I64); 2]);
                let helper = module.declare_function(
                    "mech_compact_sliding_history_fill", Linkage::Import, &signature,
                ).map_err(backend)?;
                let helper = module.declare_func_in_func(helper, b.func);
                let address = b.ins().func_addr(types::I64, function);
                let call = b.ins().call(helper, &[storage.heap, input, out, address]);
                mark_call(b, call, target)?;
                call
            } else if let Some(scalars) = replay {
                let mut signature = module.make_signature();
                signature.params.extend([AbiParam::new(types::I64); 5]);
                signature.returns.extend([AbiParam::new(types::I64); 2]);
                let replay = module
                    .declare_function("mech_compact_fixed_transform", Linkage::Import, &signature)
                    .map_err(backend)?;
                let replay = module.declare_func_in_func(replay, b.func);
                let address = b.ins().func_addr(types::I64, function);
                let scalars = b.ins().iconst(types::I64, scalars as i64);
                let call = b.ins().call(replay, &[storage.heap, input, out, address, scalars]);
                mark_call(b, call, target)?;
                call
            } else {
                let call = b.ins().call(function, &[storage.heap, input, out]);
                mark_call(b, call, target)?;
                call
            };
            let result = b.inst_results(call);
            Ok::<_, NativeCompileError>((result[0], result[1]))
        };
        let (status, at) = if let Some((_, composed)) = dense {
            let function = module.declare_func_in_func(composed.function, b.func);
            let call = b.ins().call(function, &[storage.heap, input, out]);
            mark_call(b, call, composed.function)?;
            let result = b.inst_results(call);
            (result[0], result[1])
        } else if let Some(no_growth) = &self.no_growth {
            let (remaining, enough) = self.growth_admission(b, words, no_growth);
            let fast = b.create_block();
            let general = b.create_block();
            let returned = b.create_block();
            b.append_block_param(returned, types::I64);
            b.append_block_param(returned, types::I64);
            b.ins().brif(enough, fast, &[], general, &[]);
            let mut routes: Vec<_> = no_growth
                .function
                .map(|function| (fast, function))
                .into_iter()
                .collect();
            if no_growth.refuse_growth {
                // Only the private call packet has been written. The
                // original typed views and their owners are still current.
                // Resume the ordinary checked phase before any visits.
                b.switch_to_block(general);
                b.ins().jump(fallback, &[]);
            } else {
                routes.push((general, self.function));
            }
            if root_entry && let Some(composed) = &no_growth.composed {
                b.switch_to_block(fast);
                let ready = self.composed_admission(
                    b,
                    words,
                    composed,
                    remaining,
                    no_growth.function.is_some(),
                );
                let prepare = b.create_block();
                let sparse = b.create_block();
                b.ins().brif(ready, prepare, &[], sparse, &[]);
                if no_growth.function.is_some() {
                    routes[0].0 = sparse;
                } else {
                    // Only the caller's private packet was initialized.
                    // Refuse before a phase visit or owner transfer.
                    b.switch_to_block(sparse);
                    b.ins().jump(fallback, &[]);
                }
                routes.push((prepare, composed.function));
            } else if no_growth.function.is_none() {
                b.switch_to_block(fast);
                b.ins().jump(fallback, &[]);
            }
            for (block, target) in routes {
                b.switch_to_block(block);
                let function = module.declare_func_in_func(target, b.func);
                let call = b.ins().call(function, &[storage.heap, input, out]);
                mark_call(b, call, target)?;
                let result = b.inst_results(call);
                let args = [result[0].into(), result[1].into()];
                b.ins().jump(returned, &args);
            }
            b.switch_to_block(returned);
            let result = b.block_params(returned);
            (result[0], result[1])
        } else if let Some(vector) = &self.vector {
            let general = b.create_block();
            let returned = b.create_block();
            b.append_block_param(returned, types::I64);
            b.append_block_param(returned, types::I64);
            // The local general body uses the populated call packet.
            if !self.refuse_general_vector {
                self.guard_vector_geometry(b, words, vector, general, &mut vector_guards);
            }
            if let Some(observe) = observe {
                let header = b.ins().iconst(types::I64, self.header as i64);
                let yes = b.ins().iconst(types::I64, 2);
                b.ins().call(observe, &[storage.heap, header, yes]);
            }
            let (status, at) = call_fixed(module, b, vector.function)?;
            b.ins().jump(returned, &[status.into(), at.into()]);
            b.switch_to_block(general);
            if let Some(observe) = observe {
                let header = b.ins().iconst(types::I64, self.header as i64);
                let yes = b.ins().iconst(types::I64, 1);
                b.ins().call(observe, &[storage.heap, header, yes]);
            }
            let (status, at) = call_fixed(module, b, self.function)?;
            b.ins().jump(returned, &[status.into(), at.into()]);
            b.switch_to_block(returned);
            let result = b.block_params(returned);
            (result[0], result[1])
        } else {
            if let Some(route) = seeded {
                let function = module.declare_func_in_func(route.target, b.func);
                let raw = route.seed.raw_view;
                let seed = route.seed.seed_view;
                let raw_ptr = words.read(b, raw);
                let raw_len = words.read(b, raw + 1);
                let begin = words.read(b, route.seed.begin);
                let seed_ptr = words.read(b, seed);
                let seed_len = words.read(b, seed + 1);
                let call = b.ins().call(
                    function,
                    &[
                        storage.heap,
                        input,
                        out,
                        raw_ptr,
                        raw_len,
                        begin,
                        seed_ptr,
                        seed_len,
                    ],
                );
                mark_call(b, call, route.target)?;
                let result = b.inst_results(call);
                (result[0], result[1])
            } else {
                call_fixed(module, b, self.function)?
            }
        };
        if let Some((callback, header)) = phase_timer {
            let returned = b.ins().iconst(types::I64, 1);
            b.ins().call(callback, &[header, returned]);
        }
        if let Some(private) = &self.private
            && !private.handoffs.is_empty()
        {
            let dispatch = b.create_block();
            let normal = b.create_block();
            let cold = b
                .ins()
                .icmp_imm(IntCC::Equal, status, PRIVATE_HANDOFF as i64);
            b.ins().brif(cold, dispatch, &[], normal, &[]);
            b.switch_to_block(dispatch);
            for exit in &private.handoffs {
                let selected = b.create_block();
                let next = b.create_block();
                let matches = b.ins().icmp_imm(IntCC::Equal, at, exit.site as i64);
                b.ins().brif(matches, selected, &[], next, &[]);
                b.switch_to_block(selected);
                if let Some(observer) = observe {
                    let site = b.ins().iconst(types::I64, exit.site as i64);
                    let selected = b.ins().iconst(types::I64, 1);
                    b.ins().call(observer, &[storage.heap, site, selected]);
                }
                // Every source is captured before any overlapping root home is
                // replaced. The same fixed backing remains owned by the caller.
                let values = exit
                    .outputs
                    .iter()
                    .map(|(_, from)| match *from {
                        Output::Stack(at) => packets.read_output(b, at),
                        Output::Word(at) => Ok(words.read(b, at)),
                    })
                    .collect::<Result<Vec<_>, NativeCompileError>>()?;
                let old = exit
                    .owners
                    .iter()
                    .filter(|&&slot| owners.live_at_entry(self.header, slot))
                    .map(|&slot| words.read(b, slot))
                    .collect::<Vec<_>>();
                for ((to, _), value) in exit.outputs.iter().zip(values) {
                    words.write(b, *to, value);
                }
                for &slot in &exit.owners {
                    let owner = words.read(b, slot);
                    phase_retain(storage, b, owner, phase_effects.as_mut())?;
                }
                phase_retire(storage, b, words, error, old,
                    &owners.retire_bypass(self.header, exit.site, &exit.owners), phase_effects.as_mut())?;
                b.ins().jump(
                    source_blocks[exit.site]
                        .ok_or_else(|| backend("private cold continuation is absent"))?,
                    &[],
                );
                b.switch_to_block(next);
            }
            // A callee can return only an exhaustively listed checked export.
            // Preserve a distinct error if the private ABI is ever corrupted.
            b.ins().return_(&[status, at]);
            b.switch_to_block(normal);
        }
        let failed = b.create_block();
        let success = b.create_block();
        b.set_cold_block(failed);
        b.ins().brif(status, failed, &[], success, &[]);
        b.switch_to_block(failed);
        // The two diagnostic layers use distinct internal bounds statuses.
        // Crossing this adapter preserves the raw source entry's vocabulary.
        let bounds = b
            .ins()
            .icmp_imm(IntCC::Equal, status, numeric_minimal::BOUNDS as i64);
        let raw_bounds = b.ins().iconst(types::I64, super::arrays::BOUNDS as i64);
        let status = b.ins().select(bounds, raw_bounds, status);
        // Shared bodies use a phase-relative failure location. Restore the
        // caller's exact site here, after the status branch.
        let at = if self.relative_error_origins {
            b.ins().iadd_imm(at, self.header as i64)
        } else {
            at
        };
        b.ins().return_(&[status, at]);
        b.switch_to_block(success);
        // The synchronous callee transfers each current owner back to this
        // same carrier slot. It already settles replacements on real growth.
        for (ordinal, (array, &(base, _))) in self
            .arrays
            .iter()
            .enumerate()
            .filter(|(_, a)| a.1)
            .enumerate()
        {
            // The checked numeric proof excludes rebinding these arrays and
            // records every growing operation. Without append, the callee's
            // only mutations are element stores: its complete current view
            // remains the input view. Contents are never assumed unchanged.
            if self.invariant_views.contains(&array) {
                continue;
            }
            for lane in 0..6 {
                let value = packets.read_output(b, 1 + self.result_words + ordinal * 6 + lane)?;
                words.write(b, base + lane, value);
            }
        }
        if self.invariant_views.is_empty() {
            for (slot, source) in &self.outputs {
                let value = match *source {
                    Output::Stack(at) => packets.read_output(b, at)?,
                    Output::Word(at) => words.read(b, at),
                };
                words.write(b, *slot, value);
            }
        } else {
            // Result publication is parallel transport. Capture all sources
            // before any target can overwrite an invariant source home.
            let values = self
                .outputs
                .iter()
                .map(|(_, source)| match *source {
                    Output::Stack(at) => packets.read_output(b, at),
                    Output::Word(at) => Ok(words.read(b, at)),
                })
                .collect::<Result<Vec<_>, NativeCompileError>>()?;
            for ((slot, _), value) in self.outputs.iter().zip(values) {
                words.write(b, *slot, value);
            }
        }
        // Count only the exact one-result/one-prior settlement class. No
        // ownership operation changes in this diagnostic. The disabled emitter
        // must reproduce its parent Object exactly before measurements.
        if self
            .compiler_inputs
            .var_os("MECH_PHASE_OWNER_CENSUS")
            .is_some()
            && let ([slot], [old]) = (self.output_owners.as_slice(), prior.as_slice())
        {
            let mut signature = module.make_signature();
            signature.params = vec![AbiParam::new(types::I64); 3];
            signature.returns = vec![AbiParam::new(types::I64)];
            let id = module
                .declare_function(
                    "mech_compact_same_owner_observe",
                    Linkage::Import,
                    &signature,
                )
                .map_err(backend)?;
            let observer = module.declare_func_in_func(id, b.func);
            let owner = words.read(b, *slot);
            let equal = b.ins().icmp(IntCC::Equal, owner, *old);
            let present = b.ins().icmp_imm(IntCC::NotEqual, owner, 0);
            let equal = b.ins().uextend(types::I64, equal);
            let present = b.ins().uextend(types::I64, present);
            let present = b.ins().ishl_imm(present, 1);
            let category = b.ins().bor(equal, present);
            let header = b.ins().iconst(types::I64, self.header as i64);
            b.ins().call(observer, &[storage.heap, header, category]);
        }
        let exit_transfers = self.owner_transfers(owners);
        if self
            .compiler_inputs
            .var_os("MECH_PHASE_OWNER_MOVE_CENSUS")
            .is_some()
        {
            let mut signature = module.make_signature();
            signature.params = vec![AbiParam::new(types::I64); 3];
            signature.returns = vec![AbiParam::new(types::I64)];
            let id = module
                .declare_function(
                    "mech_compact_owner_move_observe",
                    Linkage::Import,
                    &signature,
                )
                .map_err(backend)?;
            let observer = module.declare_func_in_func(id, b.func);
            for &(destination, source) in &exit_transfers {
                let result = words.read(b, destination);
                let held = words.read(b, source);
                let equal = b.ins().icmp(IntCC::Equal, result, held);
                let present = b.ins().icmp_imm(IntCC::NotEqual, result, 0);
                let equal = b.ins().uextend(types::I64, equal);
                let present = b.ins().uextend(types::I64, present);
                let present = b.ins().ishl_imm(present, 1);
                let category = b.ins().bor(equal, present);
                let header = b.ins().iconst(types::I64, self.header as i64);
                b.ins().call(observer, &[storage.heap, header, category]);
            }
        }
        let transfer = self
            .compiler_inputs
            .var_os("MECH_PHASE_OWNER_TRANSFER")
            .is_some();
        for &slot in &self.output_owners {
            if transfer
                && let Some(&(_, source)) = exit_transfers
                    .iter()
                    .find(|&&(destination, _)| destination == slot)
            {
                // Every fallible source action and every result read succeeded.
                // The returned lane is exactly this current loan owner, and
                // the existing exit liveness retires its old home. Move one
                // token; shared backing still owns every other alias token.
                let zero = b.ins().iconst(types::I64, 0);
                words.write(b, source, zero);
            } else {
                let owner = words.read(b, slot);
                phase_retain(storage, b, owner, phase_effects.as_mut())?;
            }
        }
        phase_retire(storage, b, words, error, prior,
            &owners.retire_bypass(self.header, self.exit, &self.output_owners), phase_effects.as_mut())?;
        b.ins().jump(destination, &[]);
        b.switch_to_block(fallback);
        if let Some(observe) = observe {
            let header = b.ins().iconst(types::I64, self.header as i64);
            let no = b.ins().iconst(types::I64, 0);
            b.ins().call(observe, &[storage.heap, header, no]);
        }
        let _ = layout;
        Ok(())
    }
}
// A capacity-only candidate and a general/vector pair are mutually
// exclusive. Only the latter can have a general numeric growth edge.
#[derive(Default)]
struct PhaseFamily {
    general: Option<function::General>,
    capacity_only: Option<(FuncId, NoGrowth, function::Prepared)>,
}

impl PhaseFamily {
    fn admit_dense<M: ResourceModule>(
        &mut self,
        module: &mut M,
        recorded: RecordedModule,
        candidate: (FuncId, NoGrowth, function::Prepared),
    ) -> Result<bool, NativeCompileError> {
        let (_, contract, prepared) = &candidate;
        if !prepared.has_dense_composition()
            || !prepared
                .entry_bounds()
                .iter()
                .any(|&(array, _, row)| array == contract.array && row)
        {
            return Ok(false);
        }
        recorded.replay(module)?;
        self.capacity_only = Some(candidate);
        Ok(true)
    }

    fn finish_parallel<M: ResourceModule>(
        &mut self,
        module: &mut M,
        pool: &Pool,
        compare_ir: bool,
        prepare_vector: impl FnOnce(
            &mut RecordedModule,
        ) -> Result<function::Prepared, NativeCompileError>,
    ) -> Result<(function::Compiled, function::Compiled), NativeCompileError> {
        let mut general = self
            .general
            .take()
            .expect("a compared phase needs its general body")
            .start(pool, compare_ir)?;
        let mut recorded = pool.record(module)?;
        let vector =
            prepare_vector(&mut recorded).and_then(|ready| general.start_vector(ready, pool));
        // Finish the earlier report and replay every later event before
        // inspecting the saved vector result.
        let (general, definition) = general.finish(module)?;
        recorded.replay(module)?;
        Ok((general, vector?.finish(module, &definition)?))
    }
}

pub(super) fn define<M: ResourceModule>(
    module: &mut M,
    compiler_inputs: &CompilationInputs,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
    prepared: &PreparedNativeProgram,
    layout: &Layout,
    literals: &LiteralViews,
    observe: bool,
    phase_body_sharing: PhaseBodySharing,
    pool: Option<&super::compile_jobs::Pool>,
    certified_production: bool,
    history_packets: &BTreeMap<u32, (usize, crate::native_artifact::compact_runtime::HistoryLayout)>,
) -> Result<Vec<Phase>, NativeCompileError> {
    // Body sharing chooses earlier call targets as each definition is published.
    // Keep that choice in serial order; independent bodies can use the pool.
    // The inliner captures legalized IR on the coordinator. With a named
    // inlining scope, other function families can still compile in workers.
    let inlining = compiler_inputs
        .var_os("MECH_COMPACT_INLINE_SINGLE_CALLS")
        .is_some();
    let inline_symbols = compiler_inputs.var("MECH_COMPACT_INLINE_SYMBOLS").ok();
    let mut shared_bodies = PhaseBodies::new(phase_body_sharing);
    let share_phase_bodies = shared_bodies.is_some();
    let pool = pool.filter(|_| !share_phase_bodies && (!inlining || inline_symbols.is_some()));
    let compare_vector_ir = !observe && compiler_inputs.reuse_equivalent_vector_ir();
    let skip_refused_general_ssa = !observe
        && !compare_vector_ir
        && compiler_inputs
            .var_os("MECH_COMPACT_SKIP_REFUSED_GENERAL_SSA")
            .is_some()
        && function::refused_general_ssa_unobserved(compiler_inputs);
    let facts = prepared.plan().facts();
    let closed = &prepared.metadata().closed_tails;
    let mut result = vec![];
    let mut dense_tables = cfg_cleanup::composed_reads::DenseTables::default();
    let mut refuse_general = compiler_inputs
        .var("MECH_COMPACT_REFUSE_GENERAL_VECTORS")
        .ok()
        .map(|headers| {
            headers
                .split(',')
                .map(|header| header.parse::<usize>().map_err(backend))
                .collect::<Result<BTreeSet<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    if certified_production {
        // The production recipe can be reused across programs. Its numeric
        // routes attach to actual numeric regions, even when an unrelated
        // source block has the same ordinal in a reduced program.
        let numeric: BTreeSet<_> = closed.regions.iter()
            .filter(|region| region.numeric.is_some())
            .map(|region| region.tail.header() as usize)
            .collect();
        let absent: Vec<_> = refuse_general.difference(&numeric).copied().collect();
        if !absent.is_empty() {
            eprintln!("compact-stage: configured vector routes without numeric region {absent:?}");
            refuse_general.retain(|header| numeric.contains(header));
        }
    }
    if observe && !refuse_general.is_empty() {
        return Err(backend(
            "geometry refusal requires the unobserved compact entry",
        ));
    }
    let fixed_packets = compiler_inputs.var_os("MECH_COMPACT_FIXED_PHASE_PACKET");
    let selected_outputs = compiler_inputs.var_os("MECH_COMPACT_SELECT_PHASE_OUTPUT_WORDS");
    let mut candidates = Vec::new();
    for (id, region) in closed.regions.iter().enumerate() {
        let Some(proof) = region.numeric.as_ref() else {
            continue;
        };
        let private = if compiler_inputs
            .var_os("MECH_PRIVATE_NESTED_PHASES")
            .is_some()
        {
            let compact_packet = fixed_packets.as_deref().is_some_and(|scope| {
                scope != "refused" || refuse_general.contains(&(region.tail.header() as usize))
            });
            PrivatePhase::derive(prepared, region, layout, compact_packet)?
        } else {
            None
        };
        let complete_readonly_frame = !proof.writes()
            && proof.exits.is_empty()
            && proof.result.frame().is_some()
            && !proof.arrays.iter().any(|a| a.appends);
        let computation = complete_readonly_frame
            || proof.phase.as_ref().map_or_else(
                || {
                    !proof.arrays.iter().any(|a| a.appends)
                        && proof
                            .actions
                            .iter()
                            .any(|(_, a)| matches!(a, Operation::Write { .. }))
                },
                |phase| phase.loops.len() > 1 && !phase.checked_children,
            );
        if ((proof.exits.is_empty() && computation) || private.is_some())
            && (proof.result.direct_array().is_some() || proof.result.frame().is_some())
            && !proof
                .actions
                .iter()
                .any(|(_, a)| matches!(a, Operation::AppendLeBytes { .. }))
        {
            candidates.push((id, private));
        }
    }
    if certified_production
        && !observe
        && module.isa().name() == "aarch64"
        && compiler_inputs.var_os("MECH_PHASE_VECTOR_FAST").is_some()
    {
        private::prefer_complete_writers(&closed.regions, &mut candidates, &refuse_general);
    }
    candidates.sort_by_key(|(id, _)| {
        (
            std::cmp::Reverse(closed.regions[*id].numeric.as_ref().unwrap().sites.len()),
            closed.regions[*id].tail.header(),
        )
    });
    let mut covered = BTreeSet::new();
    for (id, private) in candidates {
        let region = &closed.regions[id];
        let header = region.tail.header() as usize;
        let pool = pool.filter(|_| {
            !inlining
                || !inline_symbols.as_deref().is_some_and(|symbols| {
                    let family = format!("mech_compact_numeric_{header}");
                    symbols.split(',').any(|symbol| {
                        symbol
                            .strip_prefix(&family)
                            .is_some_and(|suffix| suffix.is_empty() || suffix.starts_with('_'))
                    })
                })
        });
        let proof = region.numeric.as_ref().unwrap();
        if proof.sites.iter().any(|site| covered.contains(site))
            || (region.cold_resume().is_some() && private.is_none())
        {
            continue;
        }
        let carrier = region.tail.carrier().get();
        let carrier_words = proof
            .frames
            .iter()
            .find(|f| f.value == carrier)
            .ok_or_else(|| backend("compact numeric phase lost its current carrier"))?;
        let mut bindings = BTreeMap::new();
        for (path, word) in &carrier_words.scalar_paths {
            let (offset, ty) = layout.ty(carrier).at_path(path)?;
            if ty.words != 1 {
                return Err(backend("compact numeric scalar carrier width differs"));
            }
            bindings.insert(*word, layout.slot(carrier) + offset);
        }
        let mut arrays = vec![];
        for (array, definition) in proof.arrays.iter().enumerate() {
            let (base, ty) = layout.array_field(definition, carrier)?;
            if ty.words != 6 || ty.element()?.packed_bytes != Some(definition.width.into()) {
                return Err(backend("compact numeric array physical element differs"));
            }
            for (lane, from) in [0, 1, 3, 4].into_iter().enumerate() {
                bindings.insert(proof.view(array) + lane, base + from);
            }
            if let Some(capacity) = proof.capacity(array) {
                bindings.insert(capacity, base + 2);
            }
            arrays.push((base, definition.writable));
        }
        let entry = numeric_minimal::input_words(proof, carrier)?;
        let fixed_arrays = proof
            .arrays
            .iter()
            .enumerate()
            .filter_map(|(a, d)| (d.writable && proof.capacity(a).is_none()).then_some(a))
            .collect::<Vec<_>>();
        let inputs = entry
            .iter()
            .map(|word| {
                bindings
                    .get(word)
                    .copied()
                    .ok_or_else(|| backend("compact numeric input lacks a current typed binding"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let compact_packet = private.as_ref().is_some_and(PrivatePhase::compact_packet);
        let result_words = numeric_minimal::output_words(proof, compact_packet)?.len();
        // Only the admitted same-Plan proof constructs this contract. Unknown
        // operations/rebinding already decline that proof. All append/bulk
        // append arrays keep the original refresh, even on zero-trip visits.
        let invariant_views = if compiler_inputs
            .var_os("MECH_PHASE_INVARIANT_VIEWS")
            .is_some()
        {
            proof
                .arrays
                .iter()
                .enumerate()
                .filter_map(|(array, definition)| {
                    (definition.writable && !definition.appends).then_some(array)
                })
                .collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
        let target = region.tail.returned().get();
        let mut outputs = vec![];
        if let Some(array) = proof.result.direct_array() {
            if layout.ty(target).words != 6 {
                return Err(backend("compact numeric direct result width differs"));
            }
            array_outputs(
                &mut outputs,
                layout.slot(target),
                array,
                &arrays,
                result_words,
                &invariant_views,
            );
        } else {
            let frame = proof
                .frames
                .iter()
                .find(|f| f.value == target)
                .ok_or_else(|| backend("compact numeric result frame is absent"))?;
            let target_fields = layout.ty(target).leaves();
            if target_fields.len() != frame.arrays.len() {
                return Err(backend("compact numeric result leaves differ"));
            }
            let mut scalars = frame.scalar_paths.iter();
            let mut at = 1;
            for ((offset, ty), array) in target_fields.iter().zip(&frame.arrays) {
                if let Some(array) = array {
                    if ty.words != 6 {
                        return Err(backend("native result array width differs"));
                    }
                    array_outputs(
                        &mut outputs,
                        layout.slot(target) + offset,
                        *array,
                        &arrays,
                        result_words,
                        &invariant_views,
                    );
                    if !compact_packet {
                        at += 4 + usize::from(proof.capacity(*array).is_some());
                    }
                } else {
                    let (path, _) = scalars
                        .next()
                        .ok_or_else(|| backend("native result lacks scalar path"))?;
                    let (scalar_offset, scalar_ty) = layout.ty(target).at_path(path)?;
                    if scalar_offset != *offset || scalar_ty.words != 1 {
                        return Err(backend("native scalar result path differs"));
                    }
                    outputs.push((layout.slot(target) + offset, Output::Stack(at)));
                    at += 1;
                }
            }
            if scalars.next().is_some() {
                return Err(backend("native result has extra scalar paths"));
            }
        }

        let output_owners = layout
            .ty(target)
            .owners
            .iter()
            .map(|&lane| layout.slot(target) + lane)
            .collect();
        let writable = arrays.iter().filter(|a| a.1).count();
        let (input_words, output_words) = if compact_packet {
            (inputs.len(), 1 + result_words)
        } else {
            (
                inputs.len() + writable + fixed_arrays.len(),
                1 + result_words + writable * 6,
            )
        };
        let fixed_count = fixed_arrays.len();
        let output_words = output_words.max(private.as_ref().map_or(0, PrivatePhase::packet_words));
        // Each synchronous alternative returns to this same reader. Retain
        // the existing packet offsets while selecting only the normal-return
        // words the reader can consume. Failure and handoff have separate layouts.
        let selected_output = selected_outputs
            .as_deref()
            .is_some_and(|scope| scope != "non-private" || private.is_none())
            .then(|| {
                let mut selected = outputs
                    .iter()
                    .filter_map(|(_, source)| match *source {
                        Output::Stack(at) => Some(at),
                        Output::Word(_) => None,
                    })
                    .collect::<BTreeSet<_>>();
                for (ordinal, (array, _)) in arrays
                    .iter()
                    .enumerate()
                    .filter(|(_, view)| view.1)
                    .enumerate()
                {
                    if !invariant_views.contains(&array) {
                        let first = 1 + result_words + ordinal * 6;
                        selected.extend(first..first + 6);
                    }
                }
                selected
            });
        let relative_error_origins = share_phase_bodies
            && !observe
            && private
                .as_ref()
                .is_none_or(|phase| phase.handoffs.is_empty());
        let mut bodies = shared_bodies.as_mut().filter(|_| relative_error_origins);
        // A refused general geometry uses the checked source continuation.
        // Once a vector contract is available this declaration has no callers.
        // Keep body-sharing definitions intact because another phase can use
        // their published identity. Diagnostics may also request the old body.
        let omit_general = refuse_general.contains(&header)
            && !share_phase_bodies
            && compiler_inputs
                .var_os("MECH_COMPACT_KEEP_REFUSED_PHASE_CODE")
                .is_none();
        let vector_fast = compiler_inputs.var_os("MECH_PHASE_VECTOR_FAST").is_some();
        let literal_views = || -> BTreeMap<_, _> {
            arrays
                .iter()
                .enumerate()
                .filter_map(|(array, &(base, writable))| {
                    if writable || proof.arrays[array].appends {
                        return None;
                    }
                    literals.literal(base).map(|literal| (array, literal))
                })
                .collect()
        };
        // The numeric growth helper changes backing and performs owner
        // traffic outside the current phase proof. A certified append can
        // use the phase only behind a whole-traversal capacity guard. A
        // failed guard resumes the checked source before the first visit.
        let checked_growth = certified_production && proof.actions.iter().any(|(_, op)| op.grows());
        let refuse_growth = checked_growth || !observe
            && !share_phase_bodies
            && compiler_inputs
                .var_os("MECH_COMPACT_PROFILE_PHASE_CALLS")
                .is_none()
            && compiler_inputs
                .var_os("MECH_COMPACT_REFUSE_PHASE_GROWTH")
                .is_some();
        let unobserved_growth = refuse_growth
            && prepared.metadata().parallel.regions.is_empty()
            && function::refused_general_ssa_unobserved(compiler_inputs);
        let dense_only = unobserved_growth
            && compiler_inputs
                .var_os("MECH_COMPACT_DENSE_NO_GROWTH_ONLY")
                .is_some();
        let mut family = PhaseFamily::default();
        if unobserved_growth
            && !omit_general
            && private.is_none()
            && compiler_inputs
                .var_os("MECH_WHOLE_PHASE_CAPACITY")
                .is_some()
            && compiler_inputs
                .var_os("MECH_COMPACT_PREPARE_DENSE_FIRST")
                .is_some()
            && let Some(pool) = pool
            && let Some(contract) = NoGrowth::derive(prepared, &facts, region)
        {
            let literals = literal_views();
            if !literals.is_empty() {
                // Keep speculative declarations, definitions and memoized data
                // IDs together. An unadmitted body leaves the compiler state intact.
                let mut recorded = pool.record(module)?;
                let mut tables = dense_tables.clone();
                let general =
                    function::declare_refused_general(compiler_inputs, &mut recorded, header)?;
                let fast = function::prepare(
                    &mut recorded,
                    compiler_inputs,
                    selected_profiles,
                    route_work,
                    prepared,
                    id,
                    observe,
                    input_words,
                    output_words,
                    fixed_count,
                    selected_output.as_ref(),
                    false,
                    None,
                    None,
                    Some(&contract),
                    &literals,
                    &mut tables,
                    None,
                    "_no_growth",
                );
                if let Ok(fast) = fast
                    && family.admit_dense(module, recorded, (general, contract, fast))?
                {
                    dense_tables = tables;
                }
            }
        }
        if checked_growth && family.capacity_only.is_none() {
            let Some(contract) = NoGrowth::derive(prepared, &facts, region) else {
                continue;
            };
            if private.is_some() || omit_general {
                continue;
            }
            let declaration = function::declare_refused_general(compiler_inputs, module, header)?;
            let fast = function::prepare(
                module, compiler_inputs, selected_profiles, route_work, prepared, id, observe,
                input_words, output_words, fixed_count, selected_output.as_ref(), false,
                None, None, Some(&contract), &literal_views(), &mut dense_tables,
                bodies.as_deref_mut(), "_no_growth",
            )?;
            if !fast.entry_bounds().iter().any(|&(array, _, row)| array == contract.array && row) {
                // Without row geometry even the no-growth variant is ineligible.
                continue;
            }
            family.capacity_only = Some((declaration, contract, fast));
        }
        let source_admission = if skip_refused_general_ssa && omit_general && vector_fast {
            private
                .as_ref()
                .and_then(|private| {
                    function::refused_general_bounds(CodePlan::Program(prepared), region, private)
                })
                .and_then(|bounds| {
                    VectorContract::additional(proof, &bounds).map(|mut contract| {
                        contract.extend_bounds = !observe
                            && compiler_inputs
                                .var_os("MECH_REUSE_ADMITTED_INDEX_RANGES")
                                .is_some();
                        contract.extend_spans = !observe
                            && compiler_inputs
                                .var_os("MECH_REUSE_ADMITTED_INPUT_SPANS")
                                .is_some();
                        (bounds, contract)
                    })
                })
        } else {
            None
        };
        // A refused geometry can use the checked source continuation
        // directly. Admit a conservative current-view vector contract without
        // known length floors and take those floors from the one body we emit.
        let vector_only = if source_admission.is_none()
            && skip_refused_general_ssa
            && omit_general
            && vector_fast
            && private.is_none()
            && compiler_inputs
                .var_os("MECH_COMPACT_PREPARE_REFUSED_VECTOR_ONLY")
                .is_some()
        {
            VectorContract::additional(proof, &[]).map(|contract| (Vec::new(), contract))
        } else {
            None
        };
        let use_vector_bounds = vector_only.is_some()
            || source_admission
                .as_ref()
                .is_some_and(|(_, contract)| contract.extend_bounds);
        let (general_declaration, mut entry_bounds, vector_contract) =
            if let Some((general, _, fast)) = &family.capacity_only {
                (*general, fast.entry_bounds().to_vec(), None)
            } else if let Some((bounds, contract)) = source_admission.or(vector_only) {
                let declaration =
                    function::declare_refused_general(compiler_inputs, module, header)?;
                (declaration, bounds, Some(contract))
            } else {
                let ready = function::prepare_general(
                    module,
                    compiler_inputs,
                    selected_profiles,
                    route_work,
                    prepared,
                    id,
                    observe,
                    input_words,
                    output_words,
                    fixed_count,
                    selected_output.as_ref(),
                    false,
                    None,
                    private.as_ref(),
                    None,
                    &BTreeMap::new(),
                    &mut dense_tables,
                    bodies.as_deref_mut(),
                    "",
                    pool.is_some() || omit_general,
                )?;
                let declaration = ready.function();
                let bounds = ready.entry_bounds().to_vec();
                let contract = if vector_fast {
                    VectorContract::additional(proof, &bounds).map(|mut contract| {
                        // Alternate worker entry points can bypass the local
                        // dispatch. Shared bodies may serve other callers.
                        if !observe && !omit_general && !share_phase_bodies
                            && !history_packets.contains_key(&region.tail.header())
                            && compiler_inputs.var("MECH_REUSE_ADMITTED_INDEX_RANGES")
                                .is_ok_and(|mode| mode == "fixed-views")
                        {
                            contract.fixed_views(prepared, proof);
                        }
                        contract
                    })
                } else {
                    None
                };
                family.general = Some(ready);
                (declaration, bounds, contract)
            };
        let pack_input = compact_packet
            && refuse_general.contains(&header)
            && compiler_inputs
                .var_os("MECH_COMPACT_PACK_PHASE_INPUTS")
                .is_some();
        let (general, fast) = if family.capacity_only.is_some() {
            (None, None)
        } else if omit_general && let Some(contract) = vector_contract.as_ref() {
            let skipped_general_ssa = family.general.is_none();
            // The source proof or the verified general IR supplied the same
            // bounds. No general code or cleanup result is needed here.
            drop(family.general.take());
            let fast = function::prepare(
                module,
                compiler_inputs,
                selected_profiles,
                route_work,
                prepared,
                id,
                observe,
                input_words,
                output_words,
                fixed_count,
                selected_output.as_ref(),
                pack_input,
                Some(contract),
                private.as_ref(),
                None,
                &BTreeMap::new(),
                &mut dense_tables,
                None,
                "_vector",
            )?;
            if use_vector_bounds {
                entry_bounds = fast.entry_bounds().to_vec();
            } else if skipped_general_ssa && fast.entry_bounds() != entry_bounds.as_slice() {
                return Err(backend(
                    "refused phase source bounds differ from its vector body",
                ));
            }
            let fast = if let Some(pool) = pool {
                fast.start(pool)?.finish(module)?
            } else {
                fast.define(module, None)?
            };
            (None, Some(fast))
        } else if let (Some(pool), Some(contract)) = (pool, vector_contract.as_ref()) {
            let (general, fast) = family.finish_parallel(
                module,
                pool,
                compare_vector_ir && !pack_input,
                |recorded| {
                    function::prepare(
                        recorded,
                        compiler_inputs,
                        selected_profiles,
                        route_work,
                        prepared,
                        id,
                        observe,
                        input_words,
                        output_words,
                        fixed_count,
                        selected_output.as_ref(),
                        pack_input,
                        Some(contract),
                        private.as_ref(),
                        None,
                        &BTreeMap::new(),
                        &mut dense_tables,
                        bodies.as_deref_mut(),
                        "_vector",
                    )
                },
            )?;
            (Some(general), Some(fast))
        } else {
            let general = family
                .general
                .take()
                .expect("a retained phase needs its general body")
                .define(module, bodies.as_deref_mut())?;
            let fast = if let Some(contract) = vector_contract.as_ref() {
                Some(function::define(
                    module,
                    compiler_inputs,
                    selected_profiles,
                    route_work,
                    prepared,
                    id,
                    observe,
                    input_words,
                    output_words,
                    fixed_count,
                    selected_output.as_ref(),
                    pack_input,
                    Some(contract),
                    private.as_ref(),
                    None,
                    &BTreeMap::new(),
                    &mut dense_tables,
                    bodies.as_deref_mut(),
                    "_vector",
                )?)
            } else {
                None
            };
            (Some(general), fast)
        };
        let function = general
            .as_ref()
            .map_or(general_declaration, |body| body.function);
        let mut summary = general.as_ref().map_or_else(
            || {
                serde_json::json!({
                    "header": header, "exit": region.tail.exit(),
                    "symbol": format!("mech_compact_numeric_{header}"),
                    "phase_entry_bounds": entry_bounds,
                    "code_bytes": 0, "stack_bytes": 0,
                    "compilation": if family.capacity_only.is_some() {
                        "omitted: insufficient capacity resumes checked source"
                    } else {
                        "omitted: geometry uses checked continuation"
                    },
                    "input_words": input_words, "output_words": output_words,
                    "fixed_writable_capacities": fixed_count,
                    "fixed_length_entry_gate": fixed_count != 0,
                    "unique_writable_owner_gate": true,
                })
            },
            |body| body.summary.clone(),
        );
        let mut vector = None;
        let mut packed_input = None;
        let mut entry_spans = Vec::new();
        let mut entry_halfwords = Vec::new();
        let mut histogram = general.as_ref().and_then(|body| body.histogram);
        if let Some(fast) = fast {
            let contract = vector_contract.unwrap();
            let used = general.as_ref().is_none_or(|body| fast.code != body.code);
            let mut info = fast.summary;
            info["guard_arrays"] = serde_json::json!(contract.guards);
            if !fast.guarded_lengths.is_empty() {
                info["guarded_lengths"] = serde_json::json!(fast.guarded_lengths);
            }
            info["selected_by_guard"] = serde_json::json!(used);
            summary["vector_variant"] = info;
            if used {
                histogram = fast.histogram.or(histogram);
                for mut span in fast.entry_spans {
                    let slot = |at| {
                        inputs
                            .get(at)
                            .copied()
                            .ok_or_else(|| backend("span guard lacks input word"))
                    };
                    span.begin_word = span.begin_word.map(slot).transpose()?;
                    span.end_word = slot(span.end_word)?;
                    span.length_word = slot(span.length_word)?;
                    if span.begin_word.is_none()
                        && (span.minimum_length != 0
                            || !fixed_arrays
                                .iter()
                                .any(|&array| arrays[array].0 + 1 == span.length_word))
                    {
                        return Err(backend("entry extent needs a fixed writable length"));
                    }
                    entry_spans.push(span);
                }
                entry_halfwords = fast
                    .entry_halfwords
                    .into_iter()
                    .map(|at| {
                        inputs
                            .get(at)
                            .copied()
                            .ok_or_else(|| backend("halfword guard lacks input word"))
                    })
                    .collect::<Result<_, _>>()?;
                packed_input = fast.packed_input;
                vector = Some(VectorAlternative {
                    function: fast.function,
                    guarded_lengths: fast.guarded_lengths,
                    contract,
                });
            }
        }
        if let Some(private) = &private {
            summary["private_fixed_nested"] = serde_json::json!({
                "ordinary_funding_guard_unchanged":true,
                "unique_fixed_writable_gate":true,
                "loops":proof.phase.as_ref().unwrap().loops.iter().map(|l|l.header).collect::<Vec<_>>(),
                "cold_exports":private.handoffs.iter().map(|e|serde_json::json!({"site":e.site,"scalar_words":e.exports.len(),"owner_outputs":e.owners.len()})).collect::<Vec<_>>()
            });
            if compact_packet {
                summary["private_compact_packet"] = serde_json::json!(true);
            }
        }
        let refuse_general_vector = vector.is_some() && refuse_general.remove(&header);
        if refuse_general_vector {
            summary["general_geometry_uses_checked_continuation"] = serde_json::json!(true);
        }
        let planned = family
            .capacity_only
            .take()
            .map(|(_, contract, ready)| (contract, Some(ready)))
            .or_else(|| {
                if compiler_inputs
                    .var_os("MECH_WHOLE_PHASE_CAPACITY")
                    .is_some()
                    && vector.is_none()
                    && private.is_none()
                    && let Some(contract) = NoGrowth::derive(prepared, &facts, region)
                    && entry_bounds
                        .iter()
                        .any(|&(array, _, row)| array == contract.array && row)
                {
                    Some((contract, None))
                } else {
                    None
                }
            });
        let no_growth = if let Some((contract, ready)) = planned {
            let fast = if let Some(ready) = ready {
                ready
            } else {
                function::prepare(
                    module,
                    compiler_inputs,
                    selected_profiles,
                    route_work,
                    prepared,
                    id,
                    observe,
                    input_words,
                    output_words,
                    fixed_count,
                    selected_output.as_ref(),
                    false,
                    None,
                    None,
                    Some(&contract),
                    &literal_views(),
                    &mut dense_tables,
                    bodies.as_deref_mut(),
                    "_no_growth",
                )?
            };
            if fast.entry_bounds() != entry_bounds {
                return Err(backend("no-growth variant entry bounds differ"));
            }
            let dense_only = dense_only && fast.has_dense_composition();
            let (function, composed) = if dense_only {
                summary["no_growth_variant"] = serde_json::json!({
                    "symbol": format!("mech_compact_numeric_{header}_no_growth"),
                    "phase_entry_bounds": entry_bounds,
                    "code_bytes": 0,
                    "stack_bytes": 0,
                    "compilation": "omitted: refusals resume the checked continuation",
                });
                (None, fast.into_composition())
            } else {
                let fast = fast.define(module, bodies)?;
                summary["no_growth_variant"] = fast.summary;
                (Some(fast.function), fast.composed)
            };
            if let Some(composed) = &composed {
                summary["composed_variant"] = composed.summary.clone();
            }
            if refuse_growth {
                summary["general_growth_uses_checked_continuation"] = serde_json::json!(true);
            }
            let append_spans = contract.append_spans.get();
            if let Some(spans) = append_spans {
                let base = arrays[contract.array].0;
                if spans.output.map(|at| inputs.get(at).copied()) != [Some(base), Some(base + 2)]
                    || spans.cache.into_iter().chain([spans.literals]).any(|at| at >= inputs.len())
                {
                    return Err(backend("append guard lost its original packet views"));
                }
            }
            Some(NoGrowthAlternative {
                refuse_growth,
                function,
                array: contract.array,
                composed,
                countdown_slot: *bindings
                    .get(&contract.countdown)
                    .ok_or_else(|| backend("no-growth countdown lacks current binding"))?,
                append_spans,
            })
        } else {
            None
        };
        let seeded = general.and_then(|body| body.seeded);
        let (inputs, input_words) = if let Some(words) = packed_input {
            // Only the selected vector body can read this layout. Geometry
            // refusal still branches to the source continuation before the call.
            if !refuse_general_vector {
                return Err(backend("packed phase inputs require one selected body"));
            }
            let compact = words.iter().map(|&word| inputs[word]).collect::<Vec<_>>();
            histogram = None;
            summary["private_packed_input_words"] = serde_json::json!(compact.len());
            (compact, words.len())
        } else {
            (inputs, input_words)
        };
        // The same-plan proof accounts for all scalar captures and aliased
        // views. Select only a single fixed writable U32 body with its direct
        // result, no other effects, and the exact runtime replay packet.
        let fixed_transform_scalars = (|| {
            use crate::native_artifact::program::prepare::numeric_plan::ExitKind;
            let enabled = compiler_inputs.var("MECH_COMPACT_FIXED_TRANSFORMS").ok()?;
            if !cfg!(all(target_os = "macos", target_arch = "aarch64"))
                || !enabled.split(',').any(|item| item.parse() == Ok(header))
                || compact_packet
                || no_growth.is_some()
                || seeded.is_some()
                || fixed_arrays.as_slice() != [0]
                || !invariant_views.contains(&0)
                || proof.result.direct_array() != Some(0)
                || !proof.scalar_captures.is_empty()
                || !proof.scalar_outputs.is_empty()
                || !proof.prepaid_sites.is_empty()
                || proof
                    .actions
                    .iter()
                    .any(|(_, action)| matches!(action, Operation::Fallback) || action.grows())
                || proof
                    .exits
                    .iter()
                    .any(|exit| exit.kind == ExitKind::Unsupported)
                || private
                    .as_ref()
                    .is_some_and(|phase| !phase.handoffs.is_empty())
                || outputs
                    .iter()
                    .any(|(_, source)| matches!(source, Output::Stack(_)))
            {
                return None;
            }
            let [array] = proof.arrays.as_slice() else {
                return None;
            };
            let [(base, true)] = arrays.as_slice() else {
                return None;
            };
            let [scalars @ .., data, len, rows, cols] = inputs.as_slice() else {
                return None;
            };
            (array.width == 4
                && array.witness != usize::MAX
                && !array.appends
                && scalars.len() <= 4
                && [*data, *len, *rows, *cols] == [*base, base + 1, base + 3, base + 4]
                && input_words == inputs.len() + 2)
                .then_some(scalars.len())
        })();
        if let Some(scalars) = fixed_transform_scalars {
            summary["fixed_transform_scalar_words"] = serde_json::json!(scalars);
        }
        let history_port = (|| {
            use crate::native_artifact::program::prepare::readonly_numeric::ArrayStorage;
            let (input, layout_proof) = *history_packets.get(&region.tail.header())?;
            let workers = match compiler_inputs.var("MECH_COMPACT_HISTORY_WORKERS") {
                Ok(value) => value.parse().ok()?,
                Err(_) => 3,
            };
            let port = (input, layout_proof.schedule(workers)?);
            if observe || module.isa().name() != "aarch64"
                || !cfg!(target_os = "macos")
                || compact_packet || input_words != 18
                || no_growth.is_some() || fixed_transform_scalars.is_some()
                || vector.is_none()
                || fixed_arrays.as_slice() != [0, 1]
                || ![0, 1].iter().all(|array| invariant_views.contains(array))
                || proof.arrays.len() != 3
                || proof.actions.iter().any(|(_, action)| action.grows())
                || private.as_ref().is_some_and(|phase| !phase.handoffs.is_empty())
                || outputs.iter().any(|(_, from)| matches!(from, Output::Stack(_)))
            {
                return None;
            }
            let [(heads, true), (links, true), (raw, false)] = arrays.as_slice() else {
                return None;
            };
            for ((index, array), width) in proof.arrays.iter().enumerate().zip([2, 2, 1]) {
                if array.width != width || !matches!(array.storage, ArrayStorage::Carrier { field, .. } if field == index) {
                    return None;
                }
            }
            let scalar = |field| {
                let (offset, ty) = layout.ty(carrier).at_path(&[field]).ok()?;
                (ty.words == 1).then_some(layout.slot(carrier) + offset)
            };
            let view: Vec<_> = [heads, links, raw].into_iter()
                .flat_map(|&base| [base, base + 1, base + 3, base + 4]).collect();
            let [start, stop, rest @ ..] = inputs.as_slice() else { return None };
            (*start == scalar(3)? && *stop == scalar(4)? && rest == view.as_slice())
                .then_some(port)
        })();
        if let Some(port) = history_port {
            summary["sliding_history_loan"] = serde_json::json!(port.0);
            summary["history_layout"] = serde_json::json!(port.1);
        }
        result.push(Phase {
            compiler_inputs: compiler_inputs.clone(),
            header,
            exit: region.tail.exit() as usize,
            function,
            vector,
            refuse_general_vector,
            no_growth,
            inputs,
            arrays,
            fixed_arrays,
            entry_bounds,
            entry_spans,
            entry_halfwords,
            invariant_views,
            outputs,
            output_owners,
            result_words,
            packet_words: (input_words, output_words),
            summary,
            observe,
            private,
            relative_error_origins,
            histogram,
            seeded,
            fixed_transform_scalars,
            history_port,
        });
        covered.extend(proof.sites.iter().copied());
    }
    if !refuse_general.is_empty() {
        return Err(backend(format!(
            "geometry refusal needs a selected vector phase for {refuse_general:?}"
        )));
    }
    Ok(result)
}

// Only an exact current six-word view/packet identity grants a move. Existing
// retirement proves the source owner home is dead on this successful exit.
// Each source token is used once, even when multiple results alias its buffer.
fn select_exit_owner_transfers(
    outputs: &[(usize, Output)],
    output_owners: &[usize],
    arrays: &[(usize, bool)],
    result_words: usize,
    retiring: &[usize],
) -> Vec<(usize, usize)> {
    let mut selected = Vec::new();
    let mut used = BTreeSet::new();
    for &destination in output_owners {
        let Some((_, from)) = outputs.iter().find(|&&(to, _)| to == destination) else {
            continue;
        };
        let source = match *from {
            Output::Word(at) => arrays.iter().any(|&(base, _)| at == base + 5).then_some(at),
            Output::Stack(at) => {
                arrays
                    .iter()
                    .filter(|a| a.1)
                    .enumerate()
                    .find_map(|(ordinal, &(base, _))| {
                        (at == 1 + result_words + ordinal * 6 + 5).then_some(base + 5)
                    })
            }
        };
        if let Some(source) = source
            && source != destination
            && retiring.contains(&source)
            && !outputs.iter().any(|&(to, _)| to == source)
            && used.insert(source)
        {
            selected.push((destination, source));
        }
    }
    selected
}
#[cfg(test)]
mod exit_owner_tests {
    use super::*;
    #[test]
    fn private_exit_moves_current_packet_owner_after_growth() {
        assert_eq!(
            select_exit_owner_transfers(
                &[(25, Output::Stack(14))],
                &[25],
                &[(0, false), (10, true)],
                8,
                &[15]
            ),
            [(25, 15)]
        );
    }
    #[test]
    fn shared_readonly_exit_moves_only_one_dead_source_token() {
        assert_eq!(
            select_exit_owner_transfers(
                &[(25, Output::Word(5)), (35, Output::Word(5))],
                &[25, 35],
                &[(0, false)],
                0,
                &[5]
            ),
            [(25, 5)]
        );
    }
    #[test]
    fn live_overwritten_or_nonowner_sources_cannot_move() {
        assert!(
            select_exit_owner_transfers(&[(25, Output::Word(5))], &[25], &[(0, false)], 0, &[])
                .is_empty()
        );
        assert!(
            select_exit_owner_transfers(
                &[(25, Output::Word(5)), (5, Output::Word(5))],
                &[25],
                &[(0, false)],
                0,
                &[5]
            )
            .is_empty()
        );
        assert!(
            select_exit_owner_transfers(&[(25, Output::Word(4))], &[25], &[(0, false)], 0, &[4])
                .is_empty()
        );
        assert!(
            select_exit_owner_transfers(&[(25, Output::Stack(2))], &[25], &[(0, true)], 0, &[5])
                .is_empty()
        );
    }
}

fn array_outputs(
    outputs: &mut Vec<(usize, Output)>,
    destination: usize,
    array: usize,
    arrays: &[(usize, bool)],
    result_words: usize,
    invariant_views: &BTreeSet<usize>,
) {
    let (base, writable) = arrays[array];
    let ordinal = arrays[..array].iter().filter(|a| a.1).count();
    for lane in 0..6 {
        let source = if writable && !invariant_views.contains(&array) {
            Output::Stack(1 + result_words + ordinal * 6 + lane)
        } else {
            Output::Word(base + lane)
        };
        outputs.push((destination + lane, source));
    }
}
pub(super) fn observer<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    enabled: bool,
) -> Result<Option<FuncRef>, NativeCompileError> {
    if !enabled {
        return Ok(None);
    }
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 3];
    signature.returns = vec![AbiParam::new(types::I64)];
    let id = module
        .declare_function("mech_compact_phase_observe", Linkage::Import, &signature)
        .map_err(backend)?;
    Ok(Some(module.declare_func_in_func(id, b.func)))
}


pub(super) struct PhaseEffects<'a> {
    pub site: (u32, Option<u32>),
    pub owners: &'a mut Vec<super::checked_entry::production_owner_access::OwnerAccess<Value>>,
    pub retirements: &'a mut Vec<super::checked_entry::production_retirement::Retirement<Value>>,
}

fn phase_retain(
    storage: &Arrays, b: &mut FunctionBuilder<'_>, owner: Value, effects: Option<&mut PhaseEffects<'_>>,
) -> Result<(), NativeCompileError> {
    if let Some(effects) = effects {
        storage.retain_checked(b, owner, effects.site.1, effects.owners)?;
    } else {
        storage.retain(b, owner);
    }
    Ok(())
}

fn phase_retire(
    storage: &Arrays, b: &mut FunctionBuilder<'_>, words: &Words, error: Block,
    prior: Vec<Value>, slots: &[usize], effects: Option<&mut PhaseEffects<'_>>,
) -> Result<(), NativeCompileError> {
    if let Some(effects) = effects {
        for owner in prior {
            storage.release_checked(b, owner, error, effects.site, effects.retirements)?;
        }
        storage.retire_checked(b, words, slots, error, Some(effects.site), effects.retirements)
    } else {
        for owner in prior {
            storage.release(b, owner, error);
        }
        storage.retire(b, words, slots, error);
        Ok(())
    }
}
