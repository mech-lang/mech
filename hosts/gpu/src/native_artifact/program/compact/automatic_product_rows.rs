//! Reuse one producer row band before advancing to its next consumer rows.
use super::super::storage::{ProductEpilogue, Step};
use super::{Placement, Plan, frame, load};
use crate::native_artifact::{
    NativeCompileError,
    program::{
        codegen::{
            numeric_product::{self, packed_rows, PRODUCT_TILE_ROWS},
            numeric_product_epilogues::CompactProductCell,
        },
        prepare::numeric_product_epilogues::Source,
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Product<'a> {
    product: &'a Step,
    epilogue: &'a ProductEpilogue,
}

#[derive(Clone, Copy)]
pub(super) struct Schedule<'a> {
    producer: Product<'a>,
    consumer: Product<'a>,
}

fn row_offset(b: &mut FunctionBuilder<'_>, row: Value, columns: Value) -> Value {
    let cells = b.ins().imul(row, columns);
    b.ins().imul_imm(cells, 8)
}

impl<'a> Schedule<'a> {
    pub(super) fn derive(plan: &'a Plan) -> Option<Self> {
        if plan
            .steps
            .iter()
            .any(|s| s.transposed_left || !s.transpose_checks.is_empty())
        {
            return None;
        }
        // Limit row tiling to a single private intermediate between two
        // ordered products, each completed by its proved pointwise epilogue.
        let mut epilogues = plan.epilogues.iter();
        let (&0, producer_epilogue) = epilogues.next()? else {
            return None;
        };
        let (&consumer_start, consumer_epilogue) = epilogues.next()?;
        if epilogues.next().is_some()
            || consumer_start != producer_epilogue.last + 1
            || consumer_epilogue.last + 1 != plan.steps.len()
            || plan.scratch_slots != 1
        {
            return None;
        }
        let producer = &plan.steps[0];
        let intermediate = &plan.steps[producer_epilogue.last];
        let consumer = &plan.steps[consumer_start];
        let result = &plan.steps[consumer_epilogue.last];
        let borrowed_matrix = |value| plan.inputs.iter().any(|p| p.matrix && p.value == value);
        if intermediate.placement != Placement::Scratch(0)
            || result.placement != Placement::Result
            || !producer.operands.into_iter().all(borrowed_matrix)
            || consumer.operands[0] != intermediate.output
            || !borrowed_matrix(consumer.operands[1])
            || plan
                .steps
                .iter()
                .flat_map(|step| step.operands)
                .filter(|&value| value == intermediate.output)
                .count()
                != 1
        {
            return None;
        }
        Some(Self {
            producer: Product {
                product: producer,
                epilogue: producer_epilogue,
            },
            consumer: Product {
                product: consumer,
                epilogue: consumer_epilogue,
            },
        })
    }

    pub(super) fn summary(self) -> Json {
        json!({
            "producer": self.producer.product.site,
            "consumer": self.consumer.product.site,
            "maximum_producer_rows": PRODUCT_TILE_ROWS,
            "capacity_rule": "the admitted intermediate extent bounds one producer row band",
        })
    }

    pub(super) fn emit(
        self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        packet: Value,
        output: Value,
        rows: Value,
        bytes: usize,
        pointers: &BTreeMap<u32, Value>,
        allow_packed: bool,
    ) -> Result<(), NativeCompileError> {
        let at = plan.inputs.len();
        let producer_columns = load(b, packet, at + 1)?;
        let producer_inner = load(b, packet, at + 2)?;
        let columns = load(b, packet, at + 4)?;
        let inner = load(b, packet, at + 5)?;
        let leaves = plan
            .inputs
            .iter()
            .map(|p| (pointers[&p.value], !p.matrix))
            .collect::<Vec<_>>();
        // The existing wrapper checks the full source extent before entering.
        // Each live row band fits the same admitted storage.
        let tile = frame(b, bytes.max(8))?;
        let right = pointers[&self.consumer.product.operands[1]];
        let [input, coefficients] = self.producer.product.operands.map(|v| pointers[&v]);
        let nonempty = b.create_block();
        let done = b.create_block();
        let scalar_producer = self.producer.epilogue.ops.iter()
            .flat_map(|(_, sources)| sources)
            .all(|source| match *source {
                Source::Node(_) => true,
                Source::External(at) => leaves[at].1,
            });
        if allow_packed && scalar_producer {
            let fast = b.create_block();
            let ordinary = b.create_block();
            let admitted = packed_rows::admits(b, rows, producer_columns, producer_inner, columns);
            // The tier retains its source capacity rules. The two live
            // packed bands fit its existing frame on this additional path.
            let terms = b.ins().iadd(producer_inner, producer_columns);
            let within_frame = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual, terms, (bytes / (8 * PRODUCT_TILE_ROWS)) as i64,
            );
            let eligible = b.ins().band(admitted, within_frame);
            b.ins().brif(eligible, fast, &[], ordinary, &[]);
            b.switch_to_block(fast);
            let producer_fits = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual, producer_columns, numeric_product::MAX_PAIRED_COLUMNS,
            );
            let consumer_fits = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual, columns, numeric_product::MAX_PAIRED_COLUMNS,
            );
            let use_full_pairs = b.ins().band(producer_fits, consumer_fits);
            let full_pairs = b.create_block();
            let packed = b.create_block();
            b.ins().brif(use_full_pairs, full_pairs, &[], packed, &[]);
            b.switch_to_block(full_pairs);
            let row_pair = b.create_block();
            b.append_block_param(row_pair, types::I64);
            let zero = b.ins().iconst(types::I64, 0);
            b.ins().jump(row_pair, &[zero.into()]);
            b.switch_to_block(row_pair);
            let row = b.block_params(row_pair)[0];
            let from = row_offset(b, row, producer_inner);
            let pair_input = b.ins().iadd(input, from);
            let produced = b.create_block();
            let producer = CompactProductCell {
                ops: &self.producer.epilogue.ops, inputs: &leaves, transposed_left: false,
            };
            numeric_product::emit_paired_full_width(
                b, pair_input, coefficients, tile, producer_columns, producer_inner,
                &producer, produced, packed,
            );
            b.switch_to_block(produced);
            let bias = self.consumer.rebased_leaves(b, row, columns, &leaves);
            let consumer = CompactProductCell {
                ops: &self.consumer.epilogue.ops, inputs: &bias, transposed_left: false,
            };
            let to = row_offset(b, row, columns);
            let destination = b.ins().iadd(output, to);
            let written = b.create_block();
            numeric_product::emit_paired_full_width(
                b, tile, right, destination, columns, inner, &consumer, written, packed,
            );
            b.switch_to_block(written);
            let next = b.ins().iadd_imm(row, 2);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, rows);
            b.ins().brif(more, row_pair, &[next.into()], done, &[]);
            b.switch_to_block(packed);

            let zero = b.ins().iconst(types::I64, 0);
            let packed_size = b.ins().imul_imm(producer_inner, (8 * PRODUCT_TILE_ROWS) as i64);
            let intermediate = b.ins().iadd(tile, packed_size);
            let band = b.create_block();
            b.append_block_param(band, types::I64);
            b.ins().jump(band, &[zero.into()]);
            b.switch_to_block(band);
            let row = b.block_params(band)[0];
            let from = row_offset(b, row, producer_inner);
            let input = b.ins().iadd(input, from);
            packed_rows::pack(b, input, producer_inner, tile);
            let producer = CompactProductCell {
                ops: &self.producer.epilogue.ops,
                inputs: &leaves,
                transposed_left: false,
            };
            let produced = packed_rows::emit_band(
                b, tile, coefficients, intermediate, producer_columns, producer_inner, zero, true,
                Some(&producer),
            );
            b.switch_to_block(produced);
            let to = row_offset(b, row, columns);
            let destination = b.ins().iadd(output, to);
            let inputs = self.consumer.rebased_leaves(b, row, columns, &leaves);
            let consumer = CompactProductCell {
                ops: &self.consumer.epilogue.ops,
                inputs: &inputs,
                transposed_left: false,
            };
            let written = packed_rows::emit_band(
                b, intermediate, right, destination, columns, inner, zero, false, Some(&consumer),
            );
            b.switch_to_block(written);
            let next = b.ins().iadd_imm(row, PRODUCT_TILE_ROWS as i64);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, rows);
            b.ins().brif(more, band, &[next.into()], done, &[]);
            b.switch_to_block(ordinary);
        }
        // No row traversal is needed when both matrices have empty rows.
        // Their row extent need not fit in an allocated buffer in that case.
        let has_rows = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
        let has_producer_columns = b.ins().icmp_imm(IntCC::NotEqual, producer_columns, 0);
        let has_result_columns = b.ins().icmp_imm(IntCC::NotEqual, columns, 0);
        let has_columns = b.ins().bor(has_producer_columns, has_result_columns);
        let active = b.ins().band(has_rows, has_columns);
        b.ins().brif(active, nonempty, &[], done, &[]);
        b.switch_to_block(nonempty);
        numeric_product::row_bands(b, rows, true, done, |b, row, width, zero| {
            let from = row_offset(b, row, producer_inner);
            let input = b.ins().iadd(input, from);
            let ready = self.producer.emit_band(
                b,
                input,
                coefficients,
                tile,
                row,
                producer_columns,
                producer_inner,
                width,
                zero,
                &leaves,
            );
            b.switch_to_block(ready);
            let to = row_offset(b, row, columns);
            let destination = b.ins().iadd(output, to);
            self.consumer.emit_band(
                b,
                tile,
                right,
                destination,
                row,
                columns,
                inner,
                width,
                zero,
                &leaves,
            )
        });
        b.switch_to_block(done);
        Ok(())
    }
}

impl Product<'_> {
    fn emit_band(
        self,
        b: &mut FunctionBuilder<'_>,
        left: Value,
        right: Value,
        output: Value,
        row: Value,
        columns: Value,
        inner: Value,
        width: usize,
        zero: Value,
        leaves: &[(Value, bool)],
    ) -> Block {
        let inputs = self.rebased_leaves(b, row, columns, leaves);
        let cell = CompactProductCell {
            ops: &self.epilogue.ops,
            inputs: &inputs,
            transposed_left: false,
        };
        numeric_product::emit_epilogue_row_band(
            b, left, right, output, columns, inner, width, zero, &cell,
        )
    }

    fn rebased_leaves(
        self, b: &mut FunctionBuilder<'_>, row: Value, columns: Value, leaves: &[(Value, bool)],
    ) -> Vec<(Value, bool)> {
        let mut inputs = leaves.to_vec();
        let mut rebased = vec![false; inputs.len()];
        let mut offset = None;
        for (_, operands) in &self.epilogue.ops {
            for &source in operands {
                if let Source::External(at) = source {
                    let (base, scalar) = &mut inputs[at];
                    if !*scalar && !rebased[at] {
                        let offset = *offset.get_or_insert_with(|| row_offset(b, row, columns));
                        *base = b.ins().iadd(*base, offset);
                        rebased[at] = true;
                    }
                }
            }
        }
        inputs
    }
}
