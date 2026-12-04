//! A closed two-field result can share the resident ordered matrix-vector
//! traversal. The ordinary entry handles every case outside these proofs.
use super::{
    Arrays, Kernel, Layout, Operation, PreparedNativeProgram, ProductSource, ProductStep, Recipe,
    Source, View, Words, arrays,
};
use crate::native_artifact::{
    NativeCompileError,
    compact_runtime::INVALID,
    compiler::{guard, offset},
    program::{
        codegen::{numeric_binary, numeric_product_epilogues::shared_matvec},
        compact::flow::Flow,
        prepare::{numeric_binary::Kind, numeric_product_packs::Candidate},
    },
};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::Module;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar,
    NativeScalarAggregateAction as Aggregate, NativeScalarOp,
};
use serde_json::{Value as Json, json};
use std::{collections::{BTreeMap, BTreeSet}, mem::size_of};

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

    fn pairs_biased_results(&self) -> bool {
        // The shared backing is qualified for results with two fused bias
        // epilogues. Plain products keep their own output allocation path.
        self.fields.iter().all(|field| field.bias.is_some())
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> Json {
        let mut info = json!({"matrix":self.matrix.get(), "forward_field":self.forward,
            "fields":self.fields.iter().map(|field| json!({"product":field.product,
                "bias":field.bias.map(|bias|bias.site),"output_offset":field.packet_offset})).collect::<Vec<_>>(),
            "schedule":"one matrix traversal, ordered forward and transposed products, two private output banks"});
        if self.pairs_biased_results() {
            info["output_backing"] = json!("one aligned allocation with independent output owners");
        }
        info
    }

    /// An eligible call returns directly. No input is written. The ordinary
    /// block starts with the original packet and untouched source SSA homes.
    pub(in crate::native_artifact::program::compact) fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        output: Value,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        let mode =
            arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
        let query = module.declare_func_in_func(mode, b.func);
        let call = b.ins().call(query, &[arrays.heap]);
        let bounded = b.inst_results(call)[0];
        let inspect = b.create_block();
        b.ins().brif(bounded, ordinary, &[], inspect, &[]);
        b.switch_to_block(inspect);

        let mut views = BTreeMap::new();
        let ports = std::iter::once(self.matrix)
            .chain(self.fields.iter().map(|f| f.factor))
            .chain(
                self.fields
                    .iter()
                    .filter_map(|f| f.bias.map(|bias| bias.value)),
            );
        for port in ports {
            if let std::collections::btree_map::Entry::Vacant(entry) = views.entry(port.get()) {
                let view = View::read(b, words, layout, port, rejected)?;
                let borrowed = b.ins().icmp_imm(IntCC::Equal, view.owner, 0);
                guard(b, borrowed, rejected, INVALID);
                entry.insert(view);
            }
        }
        let matrix = &views[&self.matrix.get()];
        let rows = matrix.rows;
        let columns = matrix.columns;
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
        for (i, field) in self.fields.iter().enumerate() {
            let rhs = &views[&field.factor.get()];
            for (a, c) in [(rhs.rows, lengths[1 - i]), (rhs.columns, one)] {
                let same = b.ins().icmp(IntCC::Equal, a, c);
                guard(b, same, rejected, INVALID);
            }
            field.factory.check_shape(b, [lengths[i], one], rejected);
            if let Some(bias) = field.bias {
                let v = &views[&bias.value.get()];
                for (a, c) in [(v.rows, lengths[i]), (v.columns, one)] {
                    let same = b.ins().icmp(IntCC::Equal, a, c);
                    guard(b, same, rejected, INVALID);
                }
                let representable =
                    b.ins()
                        .icmp_imm(IntCC::UnsignedLessThanOrEqual, lengths[i], u32::MAX as i64);
                guard(b, representable, rejected, INVALID);
                bias.factory.check_shape(b, [lengths[i], one], rejected);
            }
        }

        let mut second_denied = None;
        let results = if self.pairs_biased_results() {
            for field in &self.fields {
                let element = layout.ty(field.result.get()).element()?;
                if element.packed_bytes != Some(8) || element.packed_align != 8 {
                    return Err(crate::native_artifact::compiler::backend(
                        "shared product lost its F64 result layout",
                    ));
                }
            }
            let sites = std::array::from_fn(|index| self.fields[index].product);
            let pair = arrays.allocate_f64_output_pair(module, b, lengths, sites, rejected)?;
            Vec::from(pair.map(Vec::from))
        } else {
            let failure = b.create_block();
            second_denied = Some(failure);
            b.append_block_param(failure, types::I64);
            b.set_cold_block(failure);
            // Each result is a complete private F64 column, written in pairs
            // where its geometry permits. Align the final backing to a full SIMD
            // vector. This uses the system allocator for escaped buffers rather
            // than putting them in the invocation's temporary numeric slab.
            let result_alignment = size_of::<[f64; 2]>();
            let mut results = Vec::with_capacity(2);
            for (i, f) in self.fields.iter().enumerate() {
                arrays.source(f.product);
                let element = layout.ty(f.result.get()).element()?;
                let error = if i == 0 { rejected } else { failure };
                let mut result =
                    arrays.allocate_aligned(b, lengths[i], element, result_alignment, false, error)?;
                result[1] = lengths[i];
                result[3] = lengths[i];
                result[4] = one;
                results.push(result);
            }
            results
        };
        let factors = [self.forward, reverse].map(|i| views[&self.fields[i].factor.get()].data);
        let destinations = [self.forward, reverse].map(|i| results[i][0]);
        shared_matvec::ordered_pair(b, matrix.data, factors, destinations, rows, columns, true);
        for (i, f) in self.fields.iter().enumerate() {
            arrays.source(f.product);
            arrays.work(b, arrays::work_events::CELLS, |_| lengths[i]);
            if let Some(bias) = f.bias {
                let source = views[&bias.value.get()].data;
                let result = results[i][0];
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
                arrays.source(bias.site);
                arrays.work(b, arrays::work_events::CELLS, |_| lengths[i]);
            }
        }
        for (field, view) in self.fields.iter().zip(&results) {
            arrays.retain(b, view[5]);
            for (lane, value) in view.iter().enumerate() {
                b.ins().store(
                    MemFlags::new(),
                    *value,
                    output,
                    offset(field.packet_offset + lane)?,
                );
            }
        }
        b.ins().return_(&[zero, zero]);

        if let Some(second_denied) = second_denied {
            // The second reservation can fail after the first system bank is
            // registered but before any arithmetic or observable publication.
            // Bounded arenas never enter this path and keep their reservation cursor.
            b.switch_to_block(second_denied);
            let impossible = b.create_block();
            b.append_block_param(impossible, types::I64);
            arrays.free_private(b, results[0][5], impossible);
            b.ins().jump(ordinary, &[]);
            b.switch_to_block(impossible);
            let status = b.block_params(impossible)[0];
            let site = b.ins().iconst(types::I64, self.fields[0].product as i64);
            b.ins().return_(&[status, site]);
        }
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }
}
