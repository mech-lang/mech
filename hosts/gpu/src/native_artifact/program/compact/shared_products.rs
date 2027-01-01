//! A closed two-field result can share the resident ordered matrix-vector
//! traversal. The ordinary entry handles every case outside these proofs.
use super::super::caller_output;
use super::{
    Kernel, Layout, Operation, PreparedNativeProgram, ProductSource, ProductStep, Recipe, Source,
    View, Words, arrays,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::compilation_inputs::CompilationInputs,
    compact_runtime::{BorrowedF64Input, INVALID},
    compiler::{backend, compiled_stack_bytes, guard, offset},
    program::{
        codegen::{numeric_binary, numeric_product_epilogues::shared_matvec},
        compact::{
            flow::Flow,
            layout::{ARRAY_WORDS, LayoutKind},
        },
        prepare::{numeric_binary::Kind, numeric_product_packs::Candidate},
    },
};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, Signature, StackSlotData, StackSlotKind, Value, condcodes::IntCC,
    types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeProgramArtifactPlan,
    NativeScalarAggregateAction as Aggregate, NativeScalarOp,
};
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) const REPLAY: &str =
    "mech_compact_shared_product_replay";
const TERMINAL_PAIR: &str = "mech_compact_terminal_f64_pair_lifetime_v1";
const BORROWED_F64_ENTRY: &str = "mech_compact_borrowed_f64_inputs_v1";
const BORROWED_DYNAMIC: &str = "mech_compact_borrowed_f64_inputs_dynamic";

#[derive(Clone, Copy)]
struct FixedMatrix {
    shape: [u64; 2],
    mismatch: Block,
}

pub(in crate::native_artifact::program::compact) fn define_terminal_pair_lifetime<M: Module>(
    module: &mut M,
) -> Result<(), NativeCompileError> {
    let capability = module
        .declare_data(TERMINAL_PAIR, Linkage::Export, false, false)
        .map_err(backend)?;
    let mut version = cranelift_module::DataDescription::new();
    version.define(vec![1].into_boxed_slice());
    module.define_data(capability, &version).map_err(backend)
}

#[derive(Clone, Copy)]
struct InputPacket<'a> {
    offsets: &'a BTreeMap<usize, usize>,
    borrowed_f64_count: Option<usize>,
}

impl InputPacket<'_> {
    fn read_borrowed(
        b: &mut FunctionBuilder<'_>,
        packet: Value,
        index: usize,
    ) -> Result<[Value; ARRAY_WORDS], NativeCompileError> {
        let at = index * BorrowedF64Input::WORDS;
        let mut lanes = [packet; BorrowedF64Input::WORDS];
        for (lane, value) in lanes.iter_mut().enumerate() {
            *value = b
                .ins()
                .load(types::I64, MemFlags::new(), packet, offset(at + lane)?);
        }
        let [data, len, rows, columns] = lanes;
        let borrowed = b.ins().iconst(types::I64, 0);
        Ok([data, len, len, rows, columns, borrowed])
    }

    fn for_replay(
        &self,
        b: &mut FunctionBuilder<'_>,
        packet: Value,
    ) -> Result<Value, NativeCompileError> {
        let Some(count) = self.borrowed_f64_count else {
            return Ok(packet);
        };
        let size = offset(count * ARRAY_WORDS)? as u32;
        let slot =
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, size, 3));
        for index in 0..count {
            for (lane, value) in Self::read_borrowed(b, packet, index)?
                .into_iter()
                .enumerate()
            {
                b.ins()
                    .stack_store(value, slot, offset(index * ARRAY_WORDS + lane)?);
            }
        }
        Ok(b.ins().stack_addr(types::I64, slot, 0))
    }
}

enum ViewSource<'a> {
    Packet {
        value: Value,
        layout: InputPacket<'a>,
    },
    Bound(&'a Words),
}

struct InputViews<'a> {
    source: ViewSource<'a>,
    layout: &'a Layout,
}

enum OutputStorage {
    Owned {
        heap: Value,
        packet: Value,
    },
    Caller {
        data: Value,
        capacity: Value,
        input: Value,
        input_words: usize,
    },
}

impl InputViews<'_> {
    fn is_borrowed_f64(&self) -> bool {
        matches!(
            self.source,
            ViewSource::Packet {
                layout: InputPacket {
                    borrowed_f64_count: Some(_),
                    ..
                },
                ..
            }
        )
    }

    fn read(
        &self,
        b: &mut FunctionBuilder<'_>,
        port: Source,
    ) -> Result<[Value; 6], NativeCompileError> {
        let (packet, layout) = match self.source {
            ViewSource::Packet { value, layout } => (value, layout),
            ViewSource::Bound(words) => {
                return arrays::read(words, b, self.layout, port)
                    .try_into()
                    .map_err(|_| backend("shared product input requires a typed array view"));
            }
        };
        let value = port.get();
        let start = self.layout.slot(value);
        let at = *layout
            .offsets
            .get(&start)
            .ok_or_else(|| backend("shared products require a borrowed input view"))?;
        if self.layout.ty(value).words != 6 {
            return Err(backend("shared product input requires a typed array view"));
        }
        if layout.borrowed_f64_count.is_some() {
            return InputPacket::read_borrowed(b, packet, at / ARRAY_WORDS);
        }
        // Every port uses consecutive ABI lanes in the ordinary input packet.
        let mut lanes = [packet; 6];
        for (lane, value) in lanes.iter_mut().enumerate() {
            *value = b
                .ins()
                .load(types::I64, MemFlags::new(), packet, offset(at + lane)?);
        }
        Ok(lanes)
    }
}

#[derive(Clone, Copy)]
struct Bias {
    value: Source,
    before_product: bool,
    site: usize,
    factory: Operation,
}
struct Field {
    factor: Source,
    result: Source,
    product: usize,
    factory: Operation,
    bias: Option<Bias>,
    packet_offset: usize,
}

pub(in crate::native_artifact::program::compact) struct Plan {
    matrix: Source,
    fields: [Field; 2],
    forward: usize,
    transpose: Operation,
}

fn retained_port(
    aliases: &BTreeMap<u32, Source>,
    actions: &[Recipe],
    pack: &Candidate,
    at: usize,
) -> Option<(Source, Field)> {
    let field = &pack.fields[at];
    if !field.scalars.is_empty()
        || field
            .steps
            .iter()
            .any(|step| matches!(step, ProductStep::ScalarOperand { .. }))
    {
        return None;
    }
    let port = |index: usize| aliases.get(&field.external.get(index)?.get()).copied();
    let [matrix, factor] = field.physical_roots()?;
    let product = field.product_index()?;
    let node = field.nodes.get(product)?;
    let Recipe::Numeric {
        operation: factory, ..
    } = actions.get(node.site as usize)?
    else {
        return None;
    };
    if factory.kernel != Kernel::Product {
        return None;
    }
    let bias = match &field.nodes[product + 1..] {
        [] => None,
        [node] => {
            let op = NativeScalarOp::F64Add;
            if node.kind != Kind::Elementwise(op) {
                return None;
            }
            let Recipe::Numeric { operation, .. } = actions.get(node.site as usize)? else {
                return None;
            };
            if operation.kernel != Kernel::Elementwise(op) {
                return None;
            }
            let (index, before_product) = match node.inputs {
                [ProductSource::External(i), ProductSource::Node(p)] if p == product => (i, true),
                [ProductSource::Node(p), ProductSource::External(i)] if p == product => (i, false),
                _ => return None,
            };
            Some(Bias {
                value: port(index)?,
                before_product,
                site: node.site as usize,
                factory: *operation,
            })
        }
        _ => return None,
    };
    Some((
        port(matrix)?,
        Field {
            factor: port(factor)?,
            result: field.output,
            product: node.site as usize,
            factory: *factory,
            bias,
            packet_offset: 0,
        },
    ))
}

/// The caller has admitted a nonempty matrix. Either of its extents fits
/// inside the admitted cell count, so the corresponding column byte size
/// is representable without another checked rows-by-columns multiply.
fn read_column(
    b: &mut FunctionBuilder<'_>,
    inputs: &InputViews<'_>,
    port: Source,
    length: Value,
    error: Block,
    borrowed_difference: &mut Option<Value>,
) -> Result<View, NativeCompileError> {
    let [data, len, capacity, rows, columns, owner] = inputs.read(b, port)?;
    if let Some(difference) = borrowed_difference {
        // Every descriptor is readable by the typed packet ABI. The shape
        // checks are pure and any refusal replays source order before writing.
        let count_difference = b.ins().bxor(len, length);
        let row_difference = b.ins().bxor(rows, length);
        let column_difference = b.ins().bxor_imm(columns, 1);
        let axes = b.ins().bor(row_difference, column_difference);
        let shape = b.ins().bor(count_difference, axes);
        *difference = b.ins().bor(*difference, shape);
        return Ok(View {
            data,
            len,
            capacity,
            rows,
            columns,
            owner,
        });
    }
    let same_length = b.ins().icmp(IntCC::Equal, len, length);
    let same_rows = b.ins().icmp(IntCC::Equal, rows, length);
    let one_column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
    let initialized = b
        .ins()
        .icmp(IntCC::UnsignedGreaterThanOrEqual, capacity, length);
    let borrowed = b.ins().icmp_imm(IntCC::Equal, owner, 0);
    let shape = b.ins().band(same_length, same_rows);
    let size = b.ins().band(one_column, initialized);
    let valid = b.ins().band(shape, size);
    let valid = b.ins().band(valid, borrowed);
    guard(b, valid, error, INVALID);

    let low = b.ins().band_imm(data, 7);
    let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
    let nonnull = b.ins().icmp_imm(IntCC::NotEqual, data, 0);
    let bytes = b.ins().imul_imm(length, 8);
    let (_, overflow) = b.ins().uadd_overflow(data, bytes);
    let in_range = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    let address = b.ins().band(aligned, nonnull);
    let address = b.ins().band(address, in_range);
    guard(b, address, error, INVALID);
    Ok(View {
        data,
        len,
        capacity,
        rows,
        columns,
        owner,
    })
}

impl Plan {
    pub(in crate::native_artifact::program::compact) fn derive(
        prepared: &PreparedNativeProgram,
        layout: &Layout,
        flow: &Flow,
        actions: &[Recipe],
    ) -> Option<Self> {
        let plan = prepared.plan();
        let [published] = flow.outputs.as_slice() else {
            return None;
        };
        let mut aliases = plan
            .inputs()
            .iter()
            .map(|port| (port.value().get(), port.value()))
            .collect::<BTreeMap<_, _>>();
        let mut site = flow.entry;
        let mut visited = BTreeSet::new();
        let mut found = None;
        loop {
            if !visited.insert(site) {
                return None;
            }
            let block = plan.blocks().get(site)?;
            if block.iteration().is_some() {
                return None;
            }
            if let Some(pack) = prepared.metadata().numeric_binary.pack(site) {
                if found.is_some() || pack.parent.is_some() {
                    return None;
                }
                let [forward, reverse] = pack.shared_product_pair()?;
                let [(m0, mut a), (m1, mut b)] = [
                    retained_port(&aliases, actions, pack, 0)?,
                    retained_port(&aliases, actions, pack, 1)?,
                ];
                if m0 != m1 {
                    return None;
                }
                let transpose_node = pack.fields.get(reverse)?.nodes.first()?;
                let Recipe::Numeric {
                    operation: transpose,
                    ..
                } = actions.get(transpose_node.site as usize)?
                else {
                    return None;
                };
                if transpose.kernel != Kernel::Transpose {
                    return None;
                }
                let [order_a, order_b] = pack.field_order.as_slice() else {
                    return None;
                };
                let fields = layout.ty(pack.output.get()).fields().ok()?;
                let [dest_a, dest_b] = fields else {
                    return None;
                };
                if fields
                    .iter()
                    .any(|slot| slot.ty.words != 6 || slot.ty.owners != [5])
                {
                    return None;
                }
                (a.packet_offset, b.packet_offset) = match (*order_a, *order_b) {
                    (0, 1) => (dest_a.offset, dest_b.offset),
                    (1, 0) => (dest_b.offset, dest_a.offset),
                    _ => return None,
                };
                found = Some((
                    Self {
                        matrix: m0,
                        fields: [a, b],
                        forward,
                        transpose: *transpose,
                    },
                    pack.output,
                ));
                // The resident proof covers every single-entry block through the constructor.
                aliases.insert(pack.output.get(), pack.output);
                site = pack.resume as usize;
                continue;
            }
            match (&actions[site], block.action()) {
                (Recipe::Aggregate(Aggregate::Copy { source, output }), _) => {
                    let root = *aliases.get(&source.get())?;
                    if plan.values()[source.get() as usize].definition()
                        != plan.values()[output.get() as usize].definition()
                    {
                        return None;
                    }
                    if aliases.insert(output.get(), root).is_some() {
                        return None;
                    }
                }
                (Recipe::None, Action::Scalar(Scalar::None)) => {}
                _ => return None,
            }
            if flow.complete[site] {
                let (result, packed) = found?;
                return (aliases.get(published) == Some(&packed)).then_some(result);
            }
            let [next] = flow.successors[site].as_slice() else {
                return None;
            };
            // A branch with an identical target may still perform a source check.
            if !matches!(
                block.terminator(),
                mech_engine::native_artifact::NativeIterationTerminator::Scalar(
                    mech_engine::native_artifact::NativeMatchTerminator::Jump(_)
                )
            ) {
                return None;
            }
            site = *next;
        }
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> Json {
        json!({"matrix":self.matrix.get(), "forward_field":self.forward,
            "fields":self.fields.iter().map(|field| json!({"product":field.product,
                "bias":field.bias.map(|bias|bias.site),"output_offset":field.packet_offset})).collect::<Vec<_>>(),
            "schedule":"one matrix traversal, ordered forward and transposed products, two private output banks",
            "output_backing":"one aligned backing with independent output owners and automatic inline placement when eligible",
            "terminal_pair_lifetime":TERMINAL_PAIR})
    }

    /// An eligible call returns directly. No input is written. The ordinary
    /// block starts with the original packet and untouched source SSA homes.
    pub(in crate::native_artifact::program::compact) fn define<M: Module>(
        &self,
        module: &mut M,
        layout: &Layout,
        input_offsets: &BTreeMap<usize, usize>,
        symbol: &str,
        signature: &Signature,
        replay: FuncId,
    ) -> Result<Json, NativeCompileError> {
        self.define_entry(
            module,
            layout,
            InputPacket {
                offsets: input_offsets,
                borrowed_f64_count: None,
            },
            symbol,
            signature,
            replay,
            None,
        )
        .map(|(_, info)| info)
    }

    /// A typed slice loan provides its initialized length and a valid F64
    /// span. This entry accepts only that ABI and still checks logical shape.
    pub(in crate::native_artifact::program::compact) fn define_borrowed_f64<M: Module>(
        &self,
        module: &mut M,
        layout: &Layout,
        flow: &Flow,
        input_offsets: &BTreeMap<usize, usize>,
        signature: &Signature,
        replay: FuncId,
        compiler: &CompilationInputs,
        source: &NativeProgramArtifactPlan,
    ) -> Result<Option<Json>, NativeCompileError> {
        if !flow.inputs.iter().all(|&id| {
            layout.ty(id).element().is_ok_and(|element| {
                matches!(
                    element.kind,
                    LayoutKind::Scalar {
                        bytes: 8,
                        float: true,
                        ..
                    }
                )
            })
        }) {
            return Ok(None);
        }
        let count = flow.inputs.len();
        let input = InputPacket {
            offsets: input_offsets,
            borrowed_f64_count: Some(count),
        };
        let shape = self.matrix_shape(compiler, source);
        let exact = if let Some(shape) = shape {
            let (dynamic, _) = self.define_entry(
                module,
                layout,
                input,
                BORROWED_DYNAMIC,
                signature,
                replay,
                None,
            )?;
            Some((shape, dynamic))
        } else {
            None
        };
        let (_, entry) = self.define_entry(
            module,
            layout,
            input,
            BORROWED_F64_ENTRY,
            signature,
            replay,
            exact,
        )?;
        let mut entry = entry["ordinary_entry"].clone();
        if let Some(shape) = shape {
            entry["guarded_matrix_shape"] = json!(shape);
            if let Some((packs, height)) = shared_matvec::paired_bands(shape) {
                entry["shared_product_band"] = json!({"rows":height,"columns":packs*2});
            }
            let cells = shape[0] + shape[1];
            if cells <= (isize::MAX / 8) as u64
                && flow
                    .inputs
                    .iter()
                    .all(|&id| self.input_ports().any(|port| port.get() == id))
            {
                entry["direct_results"] =
                    self.define_caller_output(module, layout, input, signature, shape)?;
            }
        }
        Ok(Some(entry))
    }

    /// Use the borrowed F64 packet ABI and publish only the finished payloads.
    /// Shape and destination refusal leave the entire caller output untouched.
    fn define_caller_output<M: Module>(
        &self,
        module: &mut M,
        layout: &Layout,
        input_layout: InputPacket<'_>,
        signature: &Signature,
        shape: [u64; 2],
    ) -> Result<Json, NativeCompileError> {
        let symbol = caller_output::SYMBOL;
        let signature = caller_output::signature(signature);
        let entry = module
            .declare_function(symbol, Linkage::Export, &signature)
            .map_err(backend)?;
        let mut context = module.make_context();
        context.func.signature = signature;
        let mut builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let start = b.create_block();
            b.append_block_params_for_function_params(start);
            b.switch_to_block(start);
            let [packet, data, capacity] = <[Value; 3]>::try_from(b.block_params(start))
                .map_err(|_| backend("invalid shared product destination signature"))?;
            let input_words = input_layout
                .borrowed_f64_count
                .expect("caller output uses typed input loans")
                * BorrowedF64Input::WORDS;
            let inputs = InputViews {
                source: ViewSource::Packet {
                    value: packet,
                    layout: input_layout,
                },
                layout,
            };
            let storage = OutputStorage::Caller {
                data,
                capacity,
                input: packet,
                input_words,
            };
            let rejected = b.create_block();
            let status = b.append_block_param(rejected, types::I64);
            b.set_cold_block(rejected);
            let fixed = FixedMatrix {
                shape,
                mismatch: rejected,
            };
            self.emit(module, &mut b, &inputs, storage, rejected, Some(fixed))?;
            // Refusal precedes any write. The caller can use the ordinary entry.
            b.switch_to_block(rejected);
            let origin = b.ins().iconst(types::I64, 0);
            b.ins().return_(&[status, origin]);
            b.seal_all_blocks();
            b.finalize();
        }
        module
            .define_function(entry, &mut context)
            .map_err(backend)?;
        let compiled = context
            .compiled_code()
            .ok_or_else(|| backend("shared product destination entry lacks native code"))?;
        let first = usize::from(self.fields[0].packet_offset > self.fields[1].packet_offset);
        let lengths = if first == self.forward {
            shape
        } else {
            [shape[1], shape[0]]
        };
        Ok(json!({
            "symbol": symbol,
            "cells": shape[0] + shape[1],
            "shapes": lengths.map(|n| [n, 1]),
            "input_layout": "borrowed_f64_inputs",
            "code_bytes": compiled.code_info().total_size,
            "stack_bytes": compiled_stack_bytes(&compiled.buffer)?,
        }))
    }

    fn define_entry<M: Module>(
        &self,
        module: &mut M,
        layout: &Layout,
        input_layout: InputPacket<'_>,
        symbol: &str,
        signature: &Signature,
        replay: FuncId,
        geometry: Option<([u64; 2], FuncId)>,
    ) -> Result<(FuncId, Json), NativeCompileError> {
        let linkage = if symbol == BORROWED_DYNAMIC {
            Linkage::Local
        } else {
            Linkage::Export
        };
        let entry = module
            .declare_function(symbol, linkage, signature)
            .map_err(backend)?;
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        let mut builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let start = b.create_block();
            b.append_block_params_for_function_params(start);
            b.switch_to_block(start);
            let [heap, packet, output] = b.block_params(start) else {
                return Err(backend("invalid shared product entry signature"));
            };
            let [heap, packet, output] = [*heap, *packet, *output];
            let inputs = InputViews {
                source: ViewSource::Packet {
                    value: packet,
                    layout: input_layout,
                },
                layout,
            };
            let rejected = b.create_block();
            b.append_block_param(rejected, types::I64);
            b.set_cold_block(rejected);
            let fixed = geometry.map(|(shape, _)| {
                let mismatch = b.create_block();
                b.append_block_param(mismatch, types::I64);
                b.set_cold_block(mismatch);
                FixedMatrix { shape, mismatch }
            });
            let storage = OutputStorage::Owned {
                heap,
                packet: output,
            };
            self.emit(module, &mut b, &inputs, storage, rejected, fixed)?;
            if let Some((fixed, (_, dynamic))) = fixed.zip(geometry) {
                // The original typed entry admits other geometries. Any
                // shape miss happens before reserving a visible result.
                b.switch_to_block(fixed.mismatch);
                let dynamic = module.declare_func_in_func(dynamic, b.func);
                let call = b.ins().call(dynamic, &[heap, packet, output]);
                let results = b.inst_results(call).to_vec();
                b.ins().return_(&results);
            }
            // No successful allocation has been published on this path.
            // Reenter the original native body with unchanged arguments.
            b.switch_to_block(rejected);
            let packet = input_layout.for_replay(&mut b, packet)?;
            let replay = module.declare_func_in_func(replay, b.func);
            let call = b.ins().call(replay, &[heap, packet, output]);
            let results = b.inst_results(call).to_vec();
            b.ins().return_(&results);
            b.seal_all_blocks();
            b.finalize();
        }
        module
            .define_function(entry, &mut context)
            .map_err(backend)?;
        let compiled = context
            .compiled_code()
            .ok_or_else(|| backend("shared product entry lacks native code"))?;
        let mut info = self.summary();
        info["ordinary_entry"] = json!({
            "symbol": symbol,
            "code_bytes": compiled.code_info().total_size,
            "stack_bytes": compiled_stack_bytes(&compiled.buffer)?,
        });
        Ok((entry, info))
    }

    /// Four independent columns already share the admitted matrix extents.
    /// Direct packet binding also avoids setting up their ordinary replay.
    pub(in crate::native_artifact::program::compact) fn reuses_column_extent(&self) -> bool {
        self.fields
            .iter()
            .flat_map(|field| {
                std::iter::once(field.factor).chain(field.bias.map(|bias| bias.value))
            })
            .filter(|&port| port != self.matrix)
            .map(|port| port.get())
            .collect::<BTreeSet<_>>()
            .len()
            == 4
    }

    pub(in crate::native_artifact::program::compact) fn matrix_shape(
        &self,
        compiler: &CompilationInputs,
        source: &NativeProgramArtifactPlan,
    ) -> Option<[u64; 2]> {
        source
            .inputs()
            .iter()
            .find(|port| port.value().get() == self.matrix.get())
            .and_then(|port| compiler.matrix_shape(port.name()))
            .filter(|&[rows, columns]| {
                rows != 0
                    && columns != 0
                    && rows
                        .checked_mul(columns)
                        .is_some_and(|count| count <= (isize::MAX / 8) as u64)
            })
    }

    pub(in crate::native_artifact::program::compact) fn emit_inline<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        heap: Value,
        output: Value,
        geometry: Option<[u64; 2]>,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        let inputs = InputViews {
            source: ViewSource::Bound(words),
            layout,
        };
        let storage = OutputStorage::Owned {
            heap,
            packet: output,
        };
        let fixed = geometry.map(|shape| FixedMatrix {
            shape,
            mismatch: rejected,
        });
        self.emit(module, b, &inputs, storage, rejected, fixed)?;
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }

    fn input_ports(&self) -> impl Iterator<Item = Source> + '_ {
        std::iter::once(self.matrix)
            .chain(self.fields.iter().map(|field| field.factor))
            .chain(
                self.fields
                    .iter()
                    .filter_map(|field| field.bias.map(|bias| bias.value)),
            )
    }

    fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        inputs: &InputViews<'_>,
        storage: OutputStorage,
        rejected: Block,
        fixed: Option<FixedMatrix>,
    ) -> Result<(), NativeCompileError> {
        // Inspecting borrowed descriptors has no side effects. The terminal
        // reservation rejects a caller-funded workspace before it reserves
        // any storage, then the ordinary path reports the precise failure.
        // Four distinct column operands can reuse the matrix extent. Keep
        // the existing admission for smaller and aliased operand sets.
        let reuse_column_extent = inputs.is_borrowed_f64() || self.reuses_column_extent();
        let mut views = BTreeMap::new();
        for port in self.input_ports() {
            if reuse_column_extent && port != self.matrix {
                continue;
            }
            if let std::collections::btree_map::Entry::Vacant(entry) = views.entry(port.get()) {
                let lanes = inputs.read(b, port)?;
                let view = if inputs.is_borrowed_f64() {
                    let [data, len, capacity, rows, columns, owner] = lanes;
                    let (rows, columns) = if let Some(FixedMatrix {
                        shape: [r, c],
                        mismatch,
                    }) = fixed
                    {
                        let wrong_count = b.ins().bxor_imm(len, (r * c) as i64);
                        let wrong_rows = b.ins().bxor_imm(rows, r as i64);
                        let wrong_columns = b.ins().bxor_imm(columns, c as i64);
                        let wrong_shape = b.ins().bor(wrong_rows, wrong_columns);
                        let wrong = b.ins().bor(wrong_count, wrong_shape);
                        let valid = b.ins().icmp_imm(IntCC::Equal, wrong, 0);
                        guard(b, valid, mismatch, INVALID);
                        (
                            b.ins().iconst(types::I64, r as i64),
                            b.ins().iconst(types::I64, c as i64),
                        )
                    } else {
                        let (cells, overflow) = b.ins().umul_overflow(rows, columns);
                        let representable = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                        let same = b.ins().icmp(IntCC::Equal, len, cells);
                        let shape = b.ins().band(representable, same);
                        guard(b, shape, rejected, INVALID);
                        (rows, columns)
                    };
                    View {
                        data,
                        len,
                        capacity,
                        rows,
                        columns,
                        owner,
                    }
                } else {
                    let view = View::from_lanes(b, lanes, rejected);
                    let borrowed = b.ins().icmp_imm(IntCC::Equal, view.owner, 0);
                    guard(b, borrowed, rejected, INVALID);
                    view
                };
                entry.insert(view);
            }
        }
        let matrix = &views[&self.matrix.get()];
        let matrix_data = matrix.data;
        // Bound descriptors have already passed the ordinary span and
        // ownership checks. A shape hint can select a schedule here as well
        // as in the borrowed packet. Guard it before reserving either result.
        let (rows, columns) = if let Some(FixedMatrix {
            shape: [r, c],
            mismatch,
        }) = fixed
            && !inputs.is_borrowed_f64()
        {
            let height = b.ins().icmp_imm(IntCC::Equal, matrix.rows, r as i64);
            let width = b.ins().icmp_imm(IntCC::Equal, matrix.columns, c as i64);
            let matches = b.ins().band(height, width);
            guard(b, matches, mismatch, INVALID);
            (
                b.ins().iconst(types::I64, r as i64),
                b.ins().iconst(types::I64, c as i64),
            )
        } else {
            (matrix.rows, matrix.columns)
        };
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        for length in [rows, columns] {
            let positive = b.ins().icmp_imm(IntCC::NotEqual, length, 0);
            guard(b, positive, rejected, INVALID);
        }
        self.transpose.check_shape(b, [columns, rows], rejected);
        let reverse = 1 - self.forward;
        let mut lengths = [rows; 2];
        lengths[reverse] = columns;
        let mut borrowed_difference = inputs.is_borrowed_f64().then_some(zero);
        for (i, field) in self.fields.iter().enumerate() {
            if reuse_column_extent {
                let column = read_column(
                    b,
                    inputs,
                    field.factor,
                    lengths[1 - i],
                    rejected,
                    &mut borrowed_difference,
                )?;
                views.insert(field.factor.get(), column);
            } else {
                let rhs = &views[&field.factor.get()];
                for (a, c) in [(rhs.rows, lengths[1 - i]), (rhs.columns, one)] {
                    let same = b.ins().icmp(IntCC::Equal, a, c);
                    guard(b, same, rejected, INVALID);
                }
            }
            field.factory.check_shape(b, [lengths[i], one], rejected);
            if let Some(bias) = field.bias {
                if reuse_column_extent {
                    let column = read_column(
                        b,
                        inputs,
                        bias.value,
                        lengths[i],
                        rejected,
                        &mut borrowed_difference,
                    )?;
                    views.insert(bias.value.get(), column);
                } else {
                    let v = &views[&bias.value.get()];
                    for (a, c) in [(v.rows, lengths[i]), (v.columns, one)] {
                        let same = b.ins().icmp(IntCC::Equal, a, c);
                        guard(b, same, rejected, INVALID);
                    }
                }
                let representable =
                    b.ins()
                        .icmp_imm(IntCC::UnsignedLessThanOrEqual, lengths[i], u32::MAX as i64);
                if let Some(difference) = &mut borrowed_difference {
                    let invalid = b.ins().bxor_imm(representable, 1);
                    let invalid = b.ins().uextend(types::I64, invalid);
                    *difference = b.ins().bor(*difference, invalid);
                } else {
                    guard(b, representable, rejected, INVALID);
                }
                bias.factory.check_shape(b, [lengths[i], one], rejected);
            }
        }
        if let Some(difference) = borrowed_difference {
            let valid = b.ins().icmp_imm(IntCC::Equal, difference, 0);
            guard(b, valid, rejected, INVALID);
        }

        for field in &self.fields {
            let element = inputs.layout.ty(field.result.get()).element()?;
            if element.packed_bytes != Some(8) || element.packed_align != 8 {
                return Err(crate::native_artifact::compiler::backend(
                    "shared product lost its F64 result layout",
                ));
            }
        }
        // Both independent, terminal result columns are allocated together.
        // Their ownership and admission depend on the product plan; bias
        // epilogues do not change either result's lifetime.
        let factors = [self.forward, reverse].map(|i| views[&self.fields[i].factor.get()].data);
        if cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().name() == "aarch64"
        {
            // Shape admission establishes each first cell before reservation.
            for source in [matrix_data, factors[0], factors[1]] {
                b.ins().prefetch_read(source);
            }
        }
        let (data, owned) = match storage {
            OutputStorage::Owned { heap, packet } => {
                let results = arrays::allocate_f64_output_pair(module, b, lengths, heap, rejected)?;
                ([results[0][0], results[1][0]], Some((packet, results)))
            }
            OutputStorage::Caller {
                data,
                capacity,
                input,
                input_words,
            } => {
                let [height, width] = fixed.expect("caller output has guarded geometry").shape;
                let (end, mut valid) =
                    caller_output::extent_guard(b, data, capacity, height + width);
                for view in views.values() {
                    // Typed slice admission already covers the source size and address.
                    let bytes = b.ins().ishl_imm(view.len, 3);
                    let limit = b.ins().iadd(view.data, bytes);
                    let separate = caller_output::disjoint(b, data, end, view.data, limit);
                    valid = b.ins().band(valid, separate);
                }
                let separate = caller_output::packet_disjoint(b, data, end, input, input_words);
                let valid = b.ins().band(valid, separate);
                guard(b, valid, rejected, INVALID);

                // The compact ABI packs results in published packet order.
                let [a, b_field] = &self.fields;
                let first = usize::from(a.packet_offset > b_field.packet_offset);
                let first_length = if first == self.forward { height } else { width };
                let second = b.ins().iadd_imm(data, (first_length * 8) as i64);
                let mut ordered = [second; 2];
                ordered[first] = data;
                (ordered, None)
            }
        };
        let destinations = [self.forward, reverse].map(|i| data[i]);
        if let Some(schedule) = fixed.and_then(|m| shared_matvec::paired_bands(m.shape)) {
            shared_matvec::ordered_bands(
                b,
                matrix_data,
                factors,
                destinations,
                rows,
                columns,
                schedule,
            );
        } else {
            shared_matvec::ordered_pair(b, matrix_data, factors, destinations, rows, columns, true);
        }
        for (i, f) in self.fields.iter().enumerate() {
            if let Some(bias) = f.bias {
                let source = views[&bias.value.get()].data;
                let result = data[i];
                let [a, c] = if bias.before_product {
                    [source, result]
                } else {
                    [result, source]
                };
                let done = b.create_block();
                numeric_binary::flat(
                    b,
                    NativeScalarOp::F64Add,
                    a,
                    c,
                    zero,
                    zero,
                    result,
                    lengths[i],
                    false,
                    false,
                    None,
                    done,
                );
                b.switch_to_block(done);
            }
        }
        if let Some((output, results)) = owned {
            for (field, view) in self.fields.iter().zip(&results) {
                for (lane, value) in view.iter().enumerate() {
                    b.ins().store(
                        MemFlags::new(),
                        *value,
                        output,
                        offset(field.packet_offset + lane)?,
                    );
                }
            }
        }
        b.ins().return_(&[zero, zero]);
        Ok(())
    }
}
