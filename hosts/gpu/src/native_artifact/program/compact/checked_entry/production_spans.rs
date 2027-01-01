//! Bind a proved logical append span to the current selected row operands.

#[path = "production_span_owners.rs"]
mod owners;
pub(in crate::native_artifact::program::compact) use owners::{CapturedOwners, OwnerObservations, SpanOwners};
pub(super) use owners::OwnerTransfer;
pub(super) use owners::{bind_retirement, check_count};

use super::{
    invalid,
    production_entry::RowVersion,
    production_marks,
    production_operands::{CopySpan, Operand},
    production_values::Words,
    resources::production::Helper,
};
use crate::native_artifact::program::compact::{
    checked_traversals::OutlineProjection,
    array_growth::{RegisterBacking, SharedAcquisition},
    release_stubs::{BoundWritable, FrameRelays},
};
use crate::native_artifact::{
    NativeCompileError,
    program::{compact::recipes::Recipe, compact_invocation::production_work::Expr},
};
use cranelift_codegen::{
    Context,
    ir::{self, InstructionData, types},
};
use mech_engine::native_artifact::{NativeCollectionPrimitive, NativeMatchValue};
use std::collections::BTreeMap;

#[derive(Clone, Copy, serde::Serialize)]
pub(super) struct SourceSpan {
    pub site: u32,
    pub scope: Option<u32>,
    pub previous: RowVersion,
    pub payload: RowVersion,
    pub start: NativeMatchValue,
    pub count: NativeMatchValue,
    pub result: RowVersion,
    pub width: u8,
    pub maximum_bytes: Expr,
    pub maximum_prefix_bytes: Expr,
}

impl SourceSpan {
    pub(super) fn verify_recipe(&self, actions: &[Recipe]) -> Result<(), NativeCompileError> {
        let expected = [
            self.previous.value,
            self.payload.value,
            self.start,
            self.count,
        ];
        if production_marks::span_copy(self.site).is_none()
            || production_marks::span_writable(self.site).is_none()
            || !matches!(self.width, 1 | 2 | 4 | 8)
            || !matches!(actions.get(self.site as usize), Some(Recipe::Buffer {
                operation: NativeCollectionPrimitive::SequenceAppendSublist, operands, output,
            }) if operands.as_ref() == expected && *output == self.result.value)
        {
            return Err(invalid(
                "prepared append lost the certified source or span operands",
            ));
        }
        Ok(())
    }
}

pub(in crate::native_artifact::program::compact) struct SpanAnchor {
    marker: u32,
    copy: ir::Inst,
    width: u8,
    operands: [ir::Value; 6],
    writable: Option<WritableSpan<[ir::Value; 7]>>,
    owners: Option<SpanOwners<[ir::Value; 2]>>,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct WritableSpan<W> {
    pub(super) marker: u32,
    call: ir::Inst,
    width: u8,
    consume: bool,
    alignment: u8,
    uniqueness: Option<ir::Inst>,
    shared: Option<RegisterBacking>,
    words: W,
}

impl<W> WritableSpan<W> {
    fn map<T>(self, pass: impl FnOnce(W) -> Option<T>) -> Option<WritableSpan<T>> {
        Some(WritableSpan {
            marker: self.marker,
            call: self.call,
            width: self.width,
            consume: self.consume,
            alignment: self.alignment,
            uniqueness: self.uniqueness,
            shared: self.shared,
            words: pass(self.words)?,
        })
    }
}

impl SpanAnchor {
    pub fn capture(
        marker: ir::SourceLoc,
        copy: ir::Inst,
        width: usize,
        operands: [ir::Value; 6],
    ) -> Result<Self, NativeCompileError> {
        let width = u8::try_from(width)
            .ok()
            .filter(|width| matches!(width, 1 | 2 | 4 | 8))
            .ok_or_else(|| invalid("append span has unsupported byte width"))?;
        Ok(Self {
            marker: marker.bits(),
            copy,
            width,
            operands,
            writable: None,
            owners: None,
        })
    }

    pub fn with_writable(
        mut self,
        marker: ir::SourceLoc,
        call: ir::Inst,
        row: [ir::Value; 6],
        minimum: ir::Value,
        consume: bool,
        alignment: usize,
        uniqueness: Option<ir::Inst>,
    ) -> Result<Self, NativeCompileError> {
        self.writable = Some(WritableSpan::capture(
            marker, call, row, minimum, self.width, consume, alignment, uniqueness,
        )?);
        Ok(self)
    }

    pub fn share_writable(&mut self, acquisitions: &BTreeMap<ir::Inst, SharedAcquisition>) {
        if let Some(writable) = &mut self.writable {
            writable.share(acquisitions);
        }
    }

    pub fn bind_owners(
        spans: &mut [Self],
        owners: SpanOwners<[ir::Value; 2]>,
    ) -> Result<(), NativeCompileError> {
        let location = production_marks::span_copy(owners.site)
            .ok_or_else(|| invalid("append owner transfer has no source span identity"))?;
        let span = spans.iter_mut().find(|span| span.marker == location.bits())
            .ok_or_else(|| invalid("append owner transfer has no matching source span"))?;
        if span.owners.replace(owners).is_some() {
            return Err(invalid("append span has duplicate owner transfers"));
        }
        Ok(())
    }

    pub fn before_compaction(
        self,
        function: &ir::Function,
    ) -> Result<CompactedSpan, NativeCompileError> {
        let operands = Words::before_compaction(function, self.operands)
            .ok_or_else(|| invalid("append span uses an unsupported source word definition"))?;
        Ok(CompactedSpan {
            marker: self.marker,
            copy: self.copy,
            width: self.width,
            operands,
            writable: self
                .writable
                .map(|writable| writable.before_compaction(function))
                .transpose()?,
            owners: self.owners.map(|owners| owners.before_compaction(function)
                .ok_or_else(|| invalid("append transfer lost the two current owner words"))).transpose()?,
        })
    }
}

pub(in crate::native_artifact::program::compact) struct CompactedSpan {
    marker: u32,
    copy: ir::Inst,
    width: u8,
    operands: Words<6>,
    writable: Option<WritableSpan<Words<7>>>,
    owners: Option<SpanOwners<Words<2>>>,
}

impl CompactedSpan {
    pub fn observe(self, context: &mut Context) -> Result<ObservedSpan, NativeCompileError> {
        let f = &context.func;
        let words = self.operands.after_compaction(f)
            .ok_or_else(|| invalid("value compaction lost a certified append span operand"))?;
        let (args, operands) = verify_copy(f, self.copy, words, self.width)
            .ok_or_else(|| invalid("lowered append span changes its current address, offset or count"))?;
        let observations = core::array::from_fn(|lane| context.observe_operand(self.copy, lane, args[lane]));
        let writable = self.writable.map(|writable| writable.observe_compacted(context)).transpose()?;
        Ok(ObservedSpan {
            marker: self.marker,
            copy: self.copy,
            width: self.width,
            operands,
            observations,
            writable,
            owners: self.owners.map(|owners| owners.observe(context)
                .ok_or_else(|| invalid("append transfer lost its compacted owner words"))).transpose()?,
        })
    }
}

fn verify_copy(
    f: &ir::Function,
    copy: ir::Inst,
    words: [ir::Value; 6],
    width: u8,
) -> Option<([ir::Value; 3], [Operand; 3])> {
    let mut roots = BTreeMap::new();
    let operands = words.map(|word| {
        let word = f.dfg.try_resolve_aliases(word)?;
        let identity = match Operand::selected(f, word) {
            Some(known @ Operand::Constant(_)) => known,
            _ => Operand::CurrentWord(word),
        };
        roots.insert(word, identity.clone());
        Some(identity)
    });
    let [Some(destination), Some(offset), Some(source), Some(length), Some(start), Some(requested)] =
        operands
    else {
        return None;
    };
    let start = Operand::minimum(start, length.clone());
    let elements = Operand::minimum(requested, Operand::difference(length, start.clone()));
    let expected = CopySpan { destination, offset, source, start, elements, width }.operands()?;
    let args: [ir::Value; 3] = f.dfg.inst_args(copy).try_into().ok()?;
    let actual = args.map(|value| Operand::selected_with(f, value, &roots));
    if actual.iter().zip(&expected).all(|(actual, expected)| actual.as_ref() == Some(expected)) {
        Some((args, expected))
    } else {
        eprintln!("compact-stage: lowered append {copy} operands {actual:?}, certified {expected:?}");
        None
    }
}

pub(in crate::native_artifact::program::compact) struct ObservedSpan {
    pub marker: u32,
    pub width: u8,
    copy: ir::Inst,
    operands: [Operand; 3],
    observations: [usize; 3],
    writable: Option<WritableSpan<ObservedWritable>>,
    pub(super) owners: Option<SpanOwners<OwnerObservations>>,
}

pub(in crate::native_artifact::program::compact) struct CapturedCopy {
    marker: u32,
    width: u8,
    copy: ir::Inst,
    args: [ir::Value; 3],
    operands: [Operand; 3],
}

impl CapturedCopy {
    pub fn instruction(&self) -> ir::Inst {
        self.copy
    }

    pub fn transfer(&self, context: &mut Context, map: &OutlineProjection<'_>) -> Option<ObservedSpan> {
        let copy = (map.instruction)(self.copy)?;
        let [Some(destination), Some(input), Some(count)] = self.args.map(map.word) else { return None };
        let args = [destination, input, count];
        let f = &context.func;
        if f.srcloc(copy).bits() != self.marker || !same_arguments(f, f.dfg.inst_args(copy), &args) {
            return None;
        }
        let observations = core::array::from_fn(|lane| context.observe_operand(copy, lane, args[lane]));
        Some(ObservedSpan {
            marker: self.marker,
            width: self.width,
            copy,
            operands: self.operands.clone(),
            observations,
            writable: None,
            owners: None,
        })
    }
}

fn same_arguments(f: &ir::Function, actual: &[ir::Value], expected: &[ir::Value]) -> bool {
    actual.len() == expected.len() && actual.iter().zip(expected).all(|(&actual, &expected)| {
        f.dfg.try_resolve_aliases(expected).is_some_and(|word| f.dfg.try_resolve_aliases(actual) == Some(word))
    })
}

impl ObservedSpan {
    pub fn instruction(&self) -> ir::Inst {
        self.copy
    }

    pub fn capture_copy(&self, context: &Context) -> Option<CapturedCopy> {
        context.func.layout.inst_block(self.copy)?;
        Some(CapturedCopy {
            marker: self.marker,
            width: self.width,
            copy: self.copy,
            args: context.func.dfg.inst_args(self.copy).try_into().ok()?,
            operands: self.bind(context, self.copy)?,
        })
    }

    pub fn capture_writable(&self, context: &Context) -> Option<CapturedWritable> {
        self.writable.as_ref()?.capture_outline(context)
    }

    pub(in crate::native_artifact::program::compact) fn owner_transfer(&self) -> Option<&SpanOwners<OwnerObservations>> {
        self.owners.as_ref()
    }

    pub(super) fn writable(&self) -> Option<&WritableSpan<ObservedWritable>> {
        self.writable.as_ref()
    }

    pub fn observe_writable_relay(
        &mut self,
        context: &mut Context,
        relays: &FrameRelays,
    ) -> Option<()> {
        if let Some(writable) = &mut self.writable {
            writable.observe_frame_relay(context, relays)?;
        }
        Some(())
    }

    pub(super) fn bind(&self, context: &Context, call: ir::Inst) -> Option<[Operand; 3]> {
        if call != self.copy {
            return None;
        }
        let f = &context.func;
        let args = f.dfg.inst_args(call);
        if args.len() != self.observations.len() {
            return None;
        }
        self.observations
            .iter()
            .zip(args)
            .all(|(&index, &value)| {
                context.observed_value(index)
                    .is_some_and(|expected| f.dfg.try_resolve_aliases(value) == Some(expected))
            })
            .then(|| self.operands.clone())
    }
}

/// A row lane binds to a scalar helper operand or the reaching store in
/// the exact private input packet.
type WordUse = (ir::Inst, usize);

pub(in crate::native_artifact::program::compact) struct ObservedWritable {
    helper: Helper,
    lanes: [Option<ObservedLane>; 7],
    uniqueness_owner: Option<usize>,
    captured_heap: Option<usize>,
}

pub(in crate::native_artifact::program::compact) struct CapturedWritable {
    layout: WritableSpan<()>,
    helper: Helper,
    heap: ir::Value,
    lanes: [Option<(ObservedLane, ir::Value)>; 7],
    unique: Option<ir::Value>,
}

impl CapturedWritable {
    pub fn instruction(&self) -> ir::Inst {
        self.layout.call
    }

    pub fn transfer(
        &self,
        context: &mut Context,
        map: &OutlineProjection<'_>,
    ) -> Option<WritableSpan<ObservedWritable>> {
        let mut layout = self.layout;
        layout.call = (map.instruction)(layout.call)?;
        let heap = (map.word)(self.heap)?;
        let mut lanes = [None; 7];
        for (target, captured) in lanes.iter_mut().zip(self.lanes) {
            let Some((mut lane, word)) = captured else { continue };
            lane.instruction = (map.instruction)(lane.instruction)?;
            let word = (map.word)(word)?;
            lane.observed = context.observe_operand(lane.instruction, lane.operand, word);
            *target = Some(lane);
        }
        let mut uniqueness_owner = None;
        if let Some(original) = layout.uniqueness {
            let load = (map.instruction)(original)?;
            layout.uniqueness = Some(load);
            let owner = (map.word)(self.unique?)?;
            context.observe_pruning(load);
            uniqueness_owner = Some(context.observe_operand(load, 0, owner));
        }
        context.observe_pruning(layout.call);
        let captured_heap = Some(context.observe_operand(layout.call, 0, heap));
        let row = layout.map(|()| Some(ObservedWritable {
            helper: self.helper, lanes, uniqueness_owner, captured_heap,
        }))?;
        row.bind(context, row.call, None)?;
        Some(row)
    }
}

#[derive(Clone, Copy)]
struct ObservedLane {
    instruction: ir::Inst,
    operand: usize,
    observed: usize,
    literal: Option<i64>,
}

impl ObservedLane {
    fn matches(self, context: &Context, actual: ir::Value) -> bool {
        let f = &context.func;
        let actual = f.dfg.resolve_aliases(actual);
        context.observed_value(self.observed) == Some(actual)
            || self.literal.is_some_and(|literal| {
                Operand::selected(f, actual) == Some(Operand::Constant(literal))
            })
    }
}

impl<W> WritableSpan<W> {
    fn uses(
        &self,
        f: &ir::Function,
        frame_heap: Option<ir::Value>,
        captured_heap: Option<ir::Value>,
    ) -> Option<(Helper, [Option<WordUse>; 7])> {
        let args = f.dfg.inst_args(self.call);
        let (heap, args, first) = match frame_heap {
            Some(heap) => (heap, args, 0),
            None => {
                let (&heap, args) = args.split_first()?;
                (heap, args, 1)
            }
        };
        let operand = |value| Operand::selected(f, value);
        let heap_matches = match captured_heap {
            Some(expected) => f.dfg.try_resolve_aliases(heap) == Some(expected),
            None => operand(heap) == Some(Operand::Parameter(0)),
        };
        if !heap_matches {
            return None;
        }
        let literal = |value, expected| operand(value) == Some(Operand::Constant(expected));
        let view = |value| {
            let Operand::LocalAddress(slot, 0) = operand(value)? else {
                return None;
            };
            let spec = f.sized_stack_slots.get(slot)?;
            (spec.size >= 48 && spec.align_shift >= 3).then_some(slot)
        };
        let stride_bytes = i64::from(self.width);
        let consume = i64::from(self.consume);
        let mut words = [None; 7];
        if let Some(mode) = self.shared {
            if self.alignment != self.width || f.dfg.inst_results(self.call).len() != 3 {
                return None;
            }
            let layout_matches = match (mode, args) {
                (RegisterBacking::LayoutArgument, [_, _, _, _, _, layout]) => {
                    literal(*layout, stride_bytes * 2 + consume)
                }
                (RegisterBacking::Byte { consume }, [_, _, _, _, _]) => {
                    self.width == 1 && self.consume == consume
                }
                _ => false,
            };
            if !layout_matches {
                return None;
            }
            for (lane, argument) in [(0, 0), (1, 1), (2, 2), (5, 3), (6, 4)] {
                words[lane] = Some((self.call, first + argument));
            }
            return Some((Helper::WritableScalarBacking, words));
        }
        if frame_heap.is_none()
            && let [input, flag, _, stride, alignment, output] = args
            && literal(*flag, consume)
            && literal(*stride, stride_bytes)
            && literal(*alignment, i64::from(self.alignment))
        {
            let input = view(*input)?;
            let output = view(*output)?;
            if input == output {
                return None;
            }
            for (lane, store) in packet_writes(f, self.call, input)?.into_iter().enumerate() {
                words[lane] = Some((store, 0));
            }
            words[6] = Some((self.call, 3));
            return Some((Helper::Writable, words));
        }

        let [_, _, _, _, _, layout, output @ ..] = args else {
            return None;
        };
        if self.alignment != self.width || !literal(*layout, stride_bytes * 2 + consume) {
            return None;
        }
        for (lane, argument) in [(0, 0), (1, 1), (2, 2), (5, 3), (6, 4)] {
            words[lane] = Some((self.call, first + argument));
        }
        let helper = match output {
            [] => Helper::WritableScalarBacking,
            [output] if frame_heap.is_none() && view(*output).is_some() => Helper::WritableScalar,
            _ => return None,
        };
        Some((helper, words))
    }
}

impl WritableSpan<[ir::Value; 7]> {
    pub fn capture(
        marker: ir::SourceLoc,
        call: ir::Inst,
        [data, length, capacity, rows, columns, owner]: [ir::Value; 6],
        minimum: ir::Value,
        width: u8,
        consume: bool,
        alignment: usize,
        uniqueness: Option<ir::Inst>,
    ) -> Result<Self, NativeCompileError> {
        let alignment = u8::try_from(alignment).ok().filter(|alignment| alignment.is_power_of_two())
            .ok_or_else(|| invalid("writable row lacks its native alignment"))?;
        Ok(Self {
            marker: marker.bits(),
            call,
            width,
            consume,
            alignment,
            uniqueness,
            shared: None,
            words: [data, length, capacity, rows, columns, owner, minimum],
        })
    }

    pub fn share(&mut self, acquisitions: &BTreeMap<ir::Inst, SharedAcquisition>) {
        if let Some(acquisition) = acquisitions.get(&self.call) {
            self.call = acquisition.call;
            self.words[6] = acquisition.needed;
            self.shared = Some(acquisition.mode);
        }
    }

    pub fn before_compaction(
        self,
        function: &ir::Function,
    ) -> Result<WritableSpan<Words<7>>, NativeCompileError> {
        self.map(|words| Words::before_compaction(function, words))
            .ok_or_else(|| invalid("writable row lost its current source view"))
    }

    fn observe(self, context: &mut Context) -> Option<WritableSpan<ObservedWritable>> {
        let (helper, uses) = self.uses(&context.func, None, None)?;
        context.observe_pruning(self.call);
        let mut words = [None; 7];
        for (word, (expected, at)) in self.words.into_iter().zip(uses).enumerate() {
            if let Some((inst, operand)) = at {
                let f = &context.func;
                let actual = *f.dfg.inst_args(inst).get(operand)?;
                if f.dfg.try_resolve_aliases(actual)? != f.dfg.try_resolve_aliases(expected)? {
                    return None;
                }
                let literal = match Operand::selected_in(f, &context.cfg, expected, &BTreeMap::new()) {
                    Some(Operand::Constant(literal)) => Some(literal),
                    _ => None,
                };
                let observed = context.observe_operand(inst, operand, expected);
                words[word] = Some(ObservedLane { instruction: inst, operand, observed, literal });
            }
        }
        let uniqueness_owner = self.uniqueness.map(|load| {
            context.observe_pruning(load);
            context.observe_operand(load, 0, self.words[5])
        });
        self.map(|_| Some(ObservedWritable { helper, lanes: words, uniqueness_owner, captured_heap: None }))
    }
}

impl WritableSpan<Words<7>> {
    pub fn observe_compacted(
        self,
        context: &mut Context,
    ) -> Result<WritableSpan<ObservedWritable>, NativeCompileError> {
        self.map(|words| words.after_compaction(&context.func))
            .and_then(|row| row.observe(context))
            .ok_or_else(|| invalid("lowered writable changed its current row, capacity or owner mode"))
    }
}

impl WritableSpan<ObservedWritable> {
    pub fn instruction(&self) -> ir::Inst {
        self.call
    }

    pub fn capture_outline(&self, context: &Context) -> Option<CapturedWritable> {
        let f = &context.func;
        f.layout.inst_block(self.call)?;
        self.bind(context, self.call, None)?;
        let heap = *f.dfg.inst_args(self.call).first()?;
        let mut lanes = [None; 7];
        for (target, observed) in lanes.iter_mut().zip(self.words.lanes) {
            if let Some(lane) = observed {
                let &actual = f.dfg.inst_args(lane.instruction).get(lane.operand)?;
                *target = Some((lane, f.dfg.try_resolve_aliases(actual)?));
            }
        }
        let mut layout = WritableSpan {
            marker: self.marker, call: self.call, width: self.width, consume: self.consume,
            alignment: self.alignment, uniqueness: self.uniqueness, shared: self.shared, words: (),
        };
        let unique = if self.verify_uniqueness(context)?.is_some() {
            Some(context.observed_value(self.words.uniqueness_owner?)?)
        } else {
            layout.uniqueness = None;
            None
        };
        Some(CapturedWritable { layout, helper: self.words.helper, heap, lanes, unique })
    }

    pub(super) fn remains_in(&self, context: &Context) -> bool {
        context.func.layout.inst_block(self.call).is_some()
            || self.uniqueness.is_some_and(|inst| context.func.layout.inst_block(inst).is_some())
    }

    pub(super) fn describe(&self, context: &Context) -> String {
        let f = &context.func;
        format!("{} in {:?} with {:?}", self.call, f.layout.inst_block(self.call), self.shared)
    }

    pub(super) fn pruned(&self, context: &Context) -> bool {
        context.was_pruned_unreachable(self.call)
    }

    pub(super) fn shared_mode(&self) -> Option<RegisterBacking> {
        self.shared
    }

    pub(super) fn bind_writable(
        &self,
        context: &Context,
        call: ir::Inst,
        relay: Option<&BoundWritable>,
    ) -> Option<(Helper, u8, bool)> {
        self.bind(context, call, relay.map(|relay| relay.heap))
    }

    pub fn observe_frame_relay(&mut self, context: &mut Context, relays: &FrameRelays) -> Option<()> {
        if relays.uses_writable(&context.func, self.call) {
            self.observe_relay(context)?;
        }
        Some(())
    }

    fn observe_relay(&mut self, context: &mut Context) -> Option<()> {
        if self.words.helper != Helper::WritableScalarBacking {
            return None;
        }
        for lane in self.words.lanes.iter_mut().flatten() {
            let physical = lane.operand.checked_sub(1)?;
            let actual = *context.func.dfg.inst_args(lane.instruction).get(physical)?;
            if lane.instruction != self.call || !lane.matches(context, actual) {
                return None;
            }
            lane.operand = physical;
            lane.observed = context.observe_operand(lane.instruction, physical, actual);
        }
        Some(())
    }

    pub(super) fn verify_uniqueness(&self, context: &Context) -> Option<Option<u32>> {
        use super::resources::production_owner_operands::{guarded_by, same_owner};
        use ir::{MemFlags, Opcode};

        let Some(load) = self.uniqueness else { return Some(None) };
        let f = &context.func;
        let expected = context.observed_value(self.words.uniqueness_owner?)?;
        let Some(block) = f.layout.inst_block(load) else {
            return (context.was_pruned_unreachable(load)
                || Operand::selected(f, expected) == Some(Operand::Constant(0))).then_some(None);
        };
        let marker = production_marks::span_uniqueness(ir::SourceLoc::new(self.marker))?;
        let InstructionData::Load { opcode: Opcode::Load, flags, arg, offset } = f.dfg.insts[load]
        else { return None };
        if !self.consume || f.srcloc(load) != marker || flags != MemFlags::new()
            || offset != 0.into() || f.dfg.ctrl_typevar(load) != types::I64
            || !same_owner(f, expected, arg)
        {
            return None;
        }
        guarded_by(f, &context.cfg, block, true, |owner| same_owner(f, expected, owner))?;
        Some(Some(marker.bits()))
    }

    fn bind(
        &self,
        context: &Context,
        call: ir::Inst,
        frame_heap: Option<ir::Value>,
    ) -> Option<(Helper, u8, bool)> {
        if call != self.call {
            return None;
        }
        let f = &context.func;
        let captured_heap = match self.words.captured_heap {
            Some(index) => Some(context.observed_value(index)?),
            None => None,
        };
        let (helper, uses) = self.uses(f, frame_heap, captured_heap)?;
        if helper != self.words.helper {
            return None;
        }
        for (observed, at) in self.words.lanes.into_iter().zip(uses) {
            match (observed, at) {
                (None, None) => (),
                (Some(expected), Some((inst, operand))) => {
                    let actual = *f.dfg.inst_args(inst).get(operand)?;
                    if (expected.instruction, expected.operand) != (inst, operand)
                        || !expected.matches(context, actual)
                    {
                        if context.want_disasm {
                            eprintln!("compact-stage: writable {:#x} operand {operand} at {inst} uses {actual}, expected {:?} or literal {:?}",
                                self.marker, context.observed_value(expected.observed), expected.literal);
                        }
                        return None;
                    }
                }
                _ => return None,
            }
        }
        Some((helper, self.width, self.consume))
    }
}

fn packet_writes(f: &ir::Function, call: ir::Inst, packet: ir::StackSlot) -> Option<[ir::Inst; 6]> {
    let mut lanes = [None; 6];
    let mut previous = f.layout.prev_inst(call);
    while let Some(inst) = previous {
        let data = f.dfg.insts[inst];
        let (slot, offset, value) = match data {
            InstructionData::StackStore { stack_slot, offset, arg, .. } => {
                (stack_slot, i32::from(offset), arg)
            }
            InstructionData::Store { offset, args: [value, address], .. } => {
                let Operand::LocalAddress(slot, base) = Operand::selected(f, address)? else {
                    return None;
                };
                (slot, base.checked_add(offset.into())?, value)
            }
            _ if data.opcode().is_call() || data.opcode().can_store() => return None,
            _ => {
                previous = f.layout.prev_inst(inst);
                continue;
            }
        };
        if slot == packet {
            if offset < 0 || offset % 8 != 0 || f.dfg.value_type(value) != types::I64 {
                return None;
            }
            lanes.get_mut(offset as usize / 8)?.get_or_insert(inst);
            if lanes.iter().all(Option::is_some) {
                return Some(lanes.map(Option::unwrap));
            }
        }
        previous = f.layout.prev_inst(inst);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{
        ir::{
            AbiParam, ExtFuncData, ExternalName, InstBuilder, Signature, StackSlotData,
            StackSlotKind, ValueDef, types,
        },
        isa::CallConv,
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn selected_append_binds_both_addresses_current_length_and_element_width() {
        let marker = production_marks::span_copy(17).unwrap();
        for mutation in 0..6 {
            let mut function = ir::Function::new();
            function
                .signature
                .params
                .extend([AbiParam::new(types::I64); 6]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut function, &mut frontend);
            let entry = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let words: [_; 6] = b.block_params(entry).try_into().unwrap();
            let [destination, previous, source, length, start, requested] = words;
            let mut signature = Signature::new(CallConv::SystemV);
            signature.params.extend([AbiParam::new(types::I64); 3]);
            let signature = b.import_signature(signature);
            let callee = b.import_function(ExtFuncData {
                name: ExternalName::testcase("copy"),
                signature,
                colocated: false,
                patchable: false,
            });
            let start = b
                .ins()
                .umin(start, if mutation == 1 { previous } else { length });
            let remaining = b.ins().isub(length, start);
            let count = b.ins().umin(requested, remaining);
            let previous = b.ins().imul_imm(previous, 2);
            let destination = b
                .ins()
                .iadd(if mutation == 2 { source } else { destination }, previous);
            let offset = b.ins().imul_imm(start, 2);
            let payload = b
                .ins()
                .iadd(if mutation == 3 { previous } else { source }, offset);
            let count = if mutation == 4 { requested } else { count };
            let bytes = b.ins().imul_imm(count, if mutation == 5 { 4 } else { 2 });
            let call = b.ins().call(callee, &[destination, payload, bytes]);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let pending = SpanAnchor::capture(marker, call, 2, words)
                .unwrap()
                .before_compaction(&function)
                .unwrap();
            function.dfg.compact_values();
            let mut context = Context::for_function(function);
            let selected = pending.observe(&mut context);
            assert_eq!(selected.is_ok(), mutation == 0);
            if let Ok(selected) = selected {
                assert!(selected.bind(&context, call).is_some());
                let wrong = context.func.dfg.block_params(entry)[3];
                context.func.dfg.inst_args_mut(call)[2] = wrong;
                assert!(selected.bind(&context, call).is_none());
            }
        }
    }

    #[test]
    fn writable_relay_retains_the_exact_row_and_capacity_arguments() {
        let mut function = ir::Function::new();
        let word = AbiParam::new(types::I64);
        function.signature.params.extend([word; 8]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut function, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [heap, data, length, capacity, rows, columns, owner, minimum]: [_; 8] =
            b.block_params(entry).try_into().unwrap();
        let mut signature = Signature::new(CallConv::SystemV);
        signature.params.extend([word; 7]);
        let direct_signature = b.import_signature(signature.clone());
        signature.params.remove(0);
        let relay_signature = b.import_signature(signature);
        let direct = b.import_function(ExtFuncData {
            name: ExternalName::testcase("writable"),
            signature: direct_signature,
            colocated: false,
            patchable: false,
        });
        let relay = b.import_function(ExtFuncData {
            name: ExternalName::testcase("writable_relay"),
            signature: relay_signature,
            colocated: true,
            patchable: false,
        });
        let layout = b.ins().iconst(types::I64, 3);
        let args = [data, length, capacity, owner, minimum, layout];
        let call = b.ins().call(direct, &[heap, data, length, capacity, owner, minimum, layout]);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let mut context = Context::for_function(function);
        let mut selected = WritableSpan {
            marker: production_marks::span_writable(17).unwrap().bits(),
            call,
            width: 1,
            alignment: 1,
            consume: true,
            uniqueness: None,
            shared: None,
            words: [data, length, capacity, rows, columns, owner, minimum],
        }.observe(&mut context).unwrap();

        context.func.dfg.replace(call).call(relay, &args);
        selected.observe_relay(&mut context).unwrap();
        assert_eq!(
            selected.bind(&context, call, Some(heap)),
            Some((Helper::WritableScalarBacking, 1, true)),
        );
        assert!(selected.bind(&context, call, Some(owner)).is_none());

        for lane in 0..5 {
            context.func.dfg.inst_args_mut(call)[lane] = rows;
            assert!(selected.bind(&context, call, Some(heap)).is_none());
            context.func.dfg.inst_args_mut(call)[lane] = args[lane];
        }
        let ValueDef::Result(layout_value, 0) = context.func.dfg.value_def(layout) else {
            unreachable!()
        };
        context.func.dfg.replace(layout_value).iconst(types::I64, 2);
        assert!(selected.bind(&context, call, Some(heap)).is_none());
    }

    #[test]
    fn shared_backing_requires_exact_selected_row_and_request() {
        for consume in [false, true] {
            let mut context = Context::new();
            let word = AbiParam::new(types::I64);
            context.func.signature.params.extend([word; 9]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let [heap, data, length, capacity, rows, columns, owner, needed, expanded]: [_; 9] =
                b.block_params(entry).try_into().unwrap();
            let mut signature = Signature::new(CallConv::SystemV);
            signature.params.extend([word; 6]);
            signature.returns.extend([word; 3]);
            let signature = b.import_signature(signature);
            let helper = b.import_function(ExtFuncData {
                name: ExternalName::testcase("shared_backing"),
                signature,
                colocated: true,
                patchable: false,
            });
            let args = [heap, data, length, capacity, owner, needed];
            let call = b.ins().call(helper, &args);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let mark = production_marks::span_writable(19).unwrap();
            let donor = ir::Inst::from_u32(call.as_u32() + 10);
            let mut anchor = WritableSpan::capture(
                mark, donor, [data, length, capacity, rows, columns, owner],
                expanded, 1, consume, 1, None,
            ).unwrap();
            let mode = RegisterBacking::Byte { consume };
            anchor.share(&BTreeMap::from([(donor, SharedAcquisition { call, needed, mode })]));
            let mut selected = anchor.observe(&mut context).unwrap();
            assert_eq!(selected.shared_mode(), Some(mode));
            assert_eq!(selected.bind(&context, call, None), Some((Helper::WritableScalarBacking, 1, consume)));
            for (lane, original) in args.into_iter().enumerate() {
                context.func.dfg.inst_args_mut(call)[lane] = expanded;
                assert!(selected.bind(&context, call, None).is_none());
                context.func.dfg.inst_args_mut(call)[lane] = original;
            }
            selected.shared = Some(RegisterBacking::Byte { consume: !consume });
            assert!(selected.bind(&context, call, None).is_none());
        }
    }

    #[test]
    fn span_writable_accepts_only_the_current_packet_and_consume_mode() {
        for mutation in 0..5 {
            let mut function = ir::Function::new();
            function
                .signature
                .params
                .extend([AbiParam::new(types::I64); 8]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut function, &mut frontend);
            let entry = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let [heap, data, length, capacity, rows, columns, owner, minimum]: [_; 8] =
                b.block_params(entry).try_into().unwrap();
            let row = [data, length, capacity, rows, columns, owner];
            let slot = StackSlotData::new(StackSlotKind::ExplicitSlot, 48, 3);
            let input = b.create_sized_stack_slot(slot.clone());
            let output = b.create_sized_stack_slot(slot);
            for (lane, word) in row.into_iter().enumerate() {
                let wrong = (mutation == 1 && lane == 1) || (mutation == 2 && lane == 5);
                b.ins()
                    .stack_store(if wrong { minimum } else { word }, input, lane as i32 * 8);
            }
            let input_address = b.ins().stack_addr(types::I64, input, 0);
            let output_address =
                b.ins()
                    .stack_addr(types::I64, if mutation == 3 { input } else { output }, 0);
            let consume = b.ins().iconst(types::I64, i64::from(mutation != 4));
            let one = b.ins().iconst(types::I64, 1);
            let mut signature = Signature::new(CallConv::SystemV);
            signature.params.extend([AbiParam::new(types::I64); 7]);
            let signature = b.import_signature(signature);
            let callee = b.import_function(ExtFuncData {
                name: ExternalName::testcase("writable"),
                signature,
                colocated: false,
                patchable: false,
            });
            let call = b.ins().call(
                callee,
                &[
                    heap,
                    input_address,
                    consume,
                    minimum,
                    one,
                    one,
                    output_address,
                ],
            );
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let mut context = Context::for_function(function);
            let words = [data, length, capacity, rows, columns, owner, minimum];
            let selected = WritableSpan {
                marker: production_marks::span_writable(17).unwrap().bits(),
                call,
                width: 1,
                alignment: 1,
                consume: true,
                uniqueness: None,
                shared: None,
                words,
            }.observe(&mut context);
            assert_eq!(selected.is_some(), mutation == 0);
            if let Some(selected) = selected {
                assert_eq!(selected.bind(&context, call, None), Some((Helper::Writable, 1, true)));
                context.func.dfg.inst_args_mut(call)[3] = length;
                assert!(selected.bind(&context, call, None).is_none());
            }
        }
    }
}
