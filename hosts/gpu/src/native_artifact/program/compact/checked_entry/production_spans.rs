//! Bind a proved logical append span to the current selected row operands.

#[path = "production_span_owners.rs"]
mod owners;
pub(in crate::native_artifact::program::compact) use owners::SpanOwners;
pub(super) use owners::bind_retirement;

use super::{
    invalid,
    production_entry::RowVersion,
    production_marks,
    production_operands::{CopySpan, Operand},
    production_values::Words,
    resources::production::Helper,
};
use crate::native_artifact::program::compact::release_stubs::{BoundWritable, FrameRelays};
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
struct WritableSpan<W> {
    marker: u32,
    call: ir::Inst,
    consume: bool,
    alignment: u8,
    uniqueness: Option<ir::Inst>,
    words: W,
}

impl<W> WritableSpan<W> {
    fn map<T>(self, pass: impl FnOnce(W) -> Option<T>) -> Option<WritableSpan<T>> {
        Some(WritableSpan {
            marker: self.marker,
            call: self.call,
            consume: self.consume,
            alignment: self.alignment,
            uniqueness: self.uniqueness,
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
        let [data, length, capacity, rows, columns, owner] = row;
        let alignment = u8::try_from(alignment)
            .ok()
            .filter(|alignment| alignment.is_power_of_two())
            .ok_or_else(|| invalid("writable span lacks its native alignment"))?;
        self.writable = Some(WritableSpan {
            marker: marker.bits(),
            call,
            consume,
            alignment,
            uniqueness,
            words: [data, length, capacity, rows, columns, owner, minimum],
        });
        Ok(self)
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
                .map(|writable| {
                    writable
                        .map(|words| Words::before_compaction(function, words))
                        .ok_or_else(|| invalid("writable span lost its current source row"))
                })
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
        let writable = self.writable
            .map(|writable| {
                writable.map(|words| words.after_compaction(f))
                    .ok_or_else(|| invalid("writable span lost a word during value compaction"))
            })
            .transpose()?;
        let observations = core::array::from_fn(|lane| context.observe_operand(self.copy, lane, args[lane]));
        let writable = writable.map(|writable| {
            writable.observe(context, self.width)
                .ok_or_else(|| invalid("lowered writable span changes its source row, capacity or owner mode"))
        }).transpose()?;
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
    pub(super) owners: Option<SpanOwners<[usize; 2]>>,
}

impl ObservedSpan {
    pub(super) fn writable_marker(&self) -> Option<u32> {
        self.writable.as_ref().map(|writable| writable.marker)
    }

    pub(super) fn uniqueness(&self, context: &Context) -> Result<Option<u32>, NativeCompileError> {
        let Some(writable) = &self.writable else { return Ok(None) };
        writable.verify_uniqueness(context)
            .ok_or_else(|| invalid("selected writable span changed its current uniqueness read"))
    }

    pub fn observe_writable_relay(
        &mut self,
        context: &mut Context,
        relays: &FrameRelays,
    ) -> Option<()> {
        if let Some(writable) = &mut self.writable
            && relays.uses_writable(&context.func, writable.call)
        {
            writable.observe_relay(context)?;
        }
        Some(())
    }

    pub(super) fn bind_writable(
        &self,
        context: &Context,
        call: ir::Inst,
        relay: Option<&BoundWritable>,
    ) -> Option<(Helper, u8, bool)> {
        self.writable.as_ref()?.bind(context, call, self.width, relay.map(|relay| relay.heap))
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

struct ObservedWritable {
    helper: Helper,
    lanes: [Option<(WordUse, usize)>; 7],
    uniqueness_owner: Option<usize>,
}

impl<W> WritableSpan<W> {
    fn uses(
        &self,
        f: &ir::Function,
        width: u8,
        frame_heap: Option<ir::Value>,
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
        if operand(heap) != Some(Operand::Parameter(0)) {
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
        let stride_bytes = i64::from(width);
        let consume = i64::from(self.consume);
        let mut words = [None; 7];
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
        if self.alignment != width || !literal(*layout, stride_bytes * 2 + consume) {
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
    fn observe(self, context: &mut Context, width: u8) -> Option<WritableSpan<ObservedWritable>> {
        let (helper, uses) = self.uses(&context.func, width, None)?;
        let mut words = [None; 7];
        for (word, (expected, at)) in self.words.into_iter().zip(uses).enumerate() {
            if let Some((inst, operand)) = at {
                let f = &context.func;
                let actual = *f.dfg.inst_args(inst).get(operand)?;
                if f.dfg.try_resolve_aliases(actual)? != f.dfg.try_resolve_aliases(expected)? {
                    return None;
                }
                let observed = context.observe_operand(inst, operand, expected);
                words[word] = Some(((inst, operand), observed));
            }
        }
        let uniqueness_owner = self.uniqueness.map(|load| context.observe_operand(load, 0, self.words[5]));
        self.map(|_| Some(ObservedWritable { helper, lanes: words, uniqueness_owner }))
    }
}

impl WritableSpan<ObservedWritable> {
    fn observe_relay(&mut self, context: &mut Context) -> Option<()> {
        if self.words.helper != Helper::WritableScalarBacking {
            return None;
        }
        for ((inst, lane), observed) in self.words.lanes.iter_mut().flatten() {
            let physical = lane.checked_sub(1)?;
            let actual = *context.func.dfg.inst_args(*inst).get(physical)?;
            let expected = context.observed_value(*observed)?;
            if *inst != self.call || context.func.dfg.try_resolve_aliases(actual)? != expected {
                return None;
            }
            *lane = physical;
            *observed = context.observe_operand(*inst, physical, expected);
        }
        Some(())
    }

    fn verify_uniqueness(&self, context: &Context) -> Option<Option<u32>> {
        use super::resources::production_owner_operands::publication_guard;
        use ir::{MemFlags, Opcode};

        let Some(load) = self.uniqueness else { return Some(None) };
        let f = &context.func;
        let expected = context.observed_value(self.words.uniqueness_owner?)?;
        let Some(block) = f.layout.inst_block(load) else {
            return (Operand::selected(f, expected) == Some(Operand::Constant(0))).then_some(None);
        };
        let marker = production_marks::span_uniqueness(ir::SourceLoc::new(self.marker))?;
        let InstructionData::Load { opcode: Opcode::Load, flags, arg, offset } = f.dfg.insts[load]
        else { return None };
        if !self.consume || f.srcloc(load) != marker || flags != MemFlags::new()
            || offset != 0.into() || f.dfg.ctrl_typevar(load) != types::I64
            || f.dfg.try_resolve_aliases(arg)? != expected
        {
            return None;
        }
        publication_guard(f, &context.cfg, block, expected, true)?;
        Some(Some(marker.bits()))
    }

    fn bind(
        &self,
        context: &Context,
        call: ir::Inst,
        width: u8,
        frame_heap: Option<ir::Value>,
    ) -> Option<(Helper, u8, bool)> {
        if call != self.call {
            return None;
        }
        let f = &context.func;
        let (helper, uses) = self.uses(f, width, frame_heap)?;
        if helper != self.words.helper {
            return None;
        }
        for (observed, at) in self.words.lanes.into_iter().zip(uses) {
            match (observed, at) {
                (None, None) => (),
                (Some((expected, observation)), Some((inst, operand)))
                    if expected == (inst, operand)
                        && context.observed_value(observation)?
                            == f.dfg.try_resolve_aliases(*f.dfg.inst_args(inst).get(operand)?)? => (),
                _ => return None,
            }
        }
        Some((helper, width, self.consume))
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
            alignment: 1,
            consume: true,
            uniqueness: None,
            words: [data, length, capacity, rows, columns, owner, minimum],
        }.observe(&mut context, 1).unwrap();

        context.func.dfg.replace(call).call(relay, &args);
        selected.observe_relay(&mut context).unwrap();
        assert_eq!(
            selected.bind(&context, call, 1, Some(heap)),
            Some((Helper::WritableScalarBacking, 1, true)),
        );
        assert!(selected.bind(&context, call, 1, Some(owner)).is_none());

        for lane in 0..5 {
            context.func.dfg.inst_args_mut(call)[lane] = rows;
            assert!(selected.bind(&context, call, 1, Some(heap)).is_none());
            context.func.dfg.inst_args_mut(call)[lane] = args[lane];
        }
        let ValueDef::Result(layout_value, 0) = context.func.dfg.value_def(layout) else {
            unreachable!()
        };
        context.func.dfg.replace(layout_value).iconst(types::I64, 2);
        assert!(selected.bind(&context, call, 1, Some(heap)).is_none());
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
                alignment: 1,
                consume: true,
                uniqueness: None,
                words,
            }.observe(&mut context, 1);
            assert_eq!(selected.is_some(), mutation == 0);
            if let Some(selected) = selected {
                assert_eq!(selected.bind(&context, call, 1, None), Some((Helper::Writable, 1, true)));
                context.func.dfg.inst_args_mut(call)[3] = length;
                assert!(selected.bind(&context, call, 1, None).is_none());
            }
        }
    }
}
