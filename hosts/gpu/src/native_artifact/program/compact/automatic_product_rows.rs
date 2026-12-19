//! Reuse one producer row band before advancing to its next consumer rows.
use super::super::storage::{ProductEpilogue, Step};
use super::{Op, Placement, Plan, Ready, Shape, frame, load};
use crate::native_artifact::{
    NativeCompileError,
    codegen::compilation_inputs::CompilationInputs,
    program::{
        codegen::{
            numeric_product::{self, packed_rows, PRODUCT_TILE_ROWS},
            numeric_product_epilogues::CompactProductCell,
        },
        prepare::numeric_product_epilogues::Source,
    },
};
use cranelift_codegen::ir::{
    Block, BlockArg, ConstantData, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeProgramArtifactPlan;
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};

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

/// Checked compilation-time geometry for the compact two-row schedule.
pub(super) struct ExactLayout {
    input_shapes: BTreeMap<u32, [u64; 2]>,
    products: [[u64; 2]; 2],
    output: [u64; 2],
    interleave_rows: bool,
    grouped: Option<numeric_product::PackedConsumer>,
}

impl ExactLayout {
    fn height(&self) -> u64 {
        self.grouped.map_or(2, |tile| 2 * tile.pairs as u64)
    }

    pub(super) fn summary(&self) -> Json {
        json!({
            "inputs": self.input_shapes,
            "products": self.products,
            "scratch_bytes": self.products[0][0] * self.height() * 8,
        })
    }

    pub(super) fn prepare(
        &self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        input: Value,
        mismatch: Block,
    ) -> Result<Ready, NativeCompileError> {
        let zero = b.ins().iconst(types::I64, 0);
        let mut count_difference = zero;
        let mut axes_difference = None;
        let mut arguments = Vec::with_capacity(plan.inputs.len());
        for port in &plan.inputs {
            let at = port.packet_offset;
            arguments.push(load(b, input, at)?);
            if let Some(&[rows, columns]) = self.input_shapes.get(&port.value) {
                let count = load(b, input, at + 1)?;
                let difference = b.ins().bxor_imm(count, (rows * columns) as i64);
                count_difference = b.ins().bor(count_difference, difference);

                // The borrowed packet stores the two shape words together.
                // Its pointer is word-aligned, so use a legal unaligned vector load.
                let axes = b.ins().load(
                    types::I64X2, MemFlags::new(), input, super::offset(at + 3)?,
                );
                let bytes: Vec<_> = rows.to_le_bytes().into_iter().chain(columns.to_le_bytes()).collect();
                let constant = b.func.dfg.constants.insert(ConstantData::from(bytes));
                let expected = b.ins().vconst(types::I64X2, constant);
                let difference = b.ins().bxor(axes, expected);
                axes_difference = Some(axes_difference.map_or(difference, |previous| {
                    b.ins().bor(previous, difference)
                }));
            }
        }
        // Reduce the raw differences together so the branch consumes a
        // single vector truth value.
        let difference = axes_difference.map_or(count_difference, |axes| {
            let count = b.ins().splat(types::I64X2, count_difference);
            let checks = b.ins().bor(axes, count);
            b.ins().vany_true(checks)
        });
        let admitted = b.create_block();
        b.ins().brif(difference, mismatch, &[], admitted, &[]);
        b.switch_to_block(admitted);
        let [r, c] = self.output;
        Ok(Ready {
            arguments,
            ranges: Vec::new(),
            counts: Vec::new(),
            result: Shape {
                rows: b.ins().iconst(types::I64, r as i64),
                columns: b.ins().iconst(types::I64, c as i64),
                count: b.ins().iconst(types::I64, (r * c) as i64),
            },
            streamed_column: None,
        })
    }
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

    pub(super) fn specialize(
        self,
        plan: &Plan,
        source: &NativeProgramArtifactPlan,
        compiler: &CompilationInputs,
        stack_limit: usize,
    ) -> Option<ExactLayout> {
        let cell_count = |[rows, columns]: [u64; 2]| {
            rows.checked_mul(columns).filter(|&count| count <= (isize::MAX / 8) as u64)
        };
        let input_shapes = plan.inputs.iter().filter(|port| port.matrix).map(|port| {
            let input = source.inputs().iter().find(|input| input.value().get() == port.value)?;
            let shape = compiler.matrix_shape(input.name())?;
            cell_count(shape)?;
            if port.fixed_shape.is_some_and(|expected| expected != shape) {
                return None;
            }
            Some((port.value, shape))
        }).collect::<Option<BTreeMap<_, _>>>()?;
        let mut shapes = input_shapes.clone();
        let mut products = Vec::with_capacity(2);
        for step in &plan.steps {
            let [left, right] = step.operands.map(|value| shapes.get(&value).copied());
            let shape = match (step.op, left, right) {
                (Op::Product, Some([rows, inner]), Some([shared, width])) if inner == shared => {
                    if rows == 0 || rows % 2 != 0 || inner == 0
                        || !(12..=numeric_product::MAX_PAIRED_COLUMNS as u64).contains(&width)
                        || width % 2 != 0
                    {
                        return None;
                    }
                    products.push([width, inner]);
                    [rows, width]
                }
                (Op::Broadcast(_), Some(a), Some(c)) if a == c => a,
                (Op::Broadcast(_), Some(a), None) | (Op::Broadcast(_), None, Some(a)) => a,
                _ => return None,
            };
            if !step.operation.admits_shape(shape)
                || (matches!(step.op, Op::Broadcast(_)) && shape.into_iter().any(|axis| axis > u32::MAX as u64))
                || (matches!(step.placement, Placement::Scratch(_)) && cell_count(shape)? * 8 > stack_limit as u64)
            {
                return None;
            }
            cell_count(shape)?;
            shapes.insert(step.output, shape);
        }
        let products: [[u64; 2]; 2] = products.try_into().ok()?;
        let [[_, terms], [columns, inner]] = products;
        let output = *shapes.get(&plan.result)?;
        // Interleaved values from different rows can share only scalar
        // producer side inputs. The lane load needs a representable stride.
        let interleave_rows = self.producer.epilogue.ops.iter().all(|(_, inputs)| {
            inputs.iter().all(|&input| !matches!(input, Source::External(at) if plan.inputs[at].matrix))
        }) && terms <= inner + 6 && i32::try_from(terms * 8).is_ok();
        let grouped = interleave_rows.then(|| {
            numeric_product::PackedConsumer::derive(output[0], columns, inner, stack_limit)
        }).flatten();
        Some(ExactLayout {
            input_shapes,
            products,
            output,
            interleave_rows,
            grouped,
        })
    }

    pub(super) fn emit_exact(
        self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        exact: &ExactLayout,
        pointers: &[Value],
        output: Value,
    ) -> Result<(), NativeCompileError> {
        let leaves = plan.inputs.iter().zip(pointers)
            .map(|(port, &value)| (value, !port.matrix))
            .collect::<Vec<_>>();
        let pointers = plan.inputs.iter().zip(pointers)
            .map(|(port, &value)| (port.value, value))
            .collect::<BTreeMap<_, _>>();
        let [source, coefficients] = self.producer.product.operands.map(|value| pointers[&value]);
        let right = pointers[&self.consumer.product.operands[1]];
        let [[width, terms], [columns, inner]] = exact.products;
        let height = exact.height();
        let scratch = frame(b, (width * height * 8) as usize)?;
        let producer_matrix = self.producer.matrix_leaves(&leaves);
        let consumer_matrix = self.consumer.matrix_leaves(&leaves);
        let row_pair = b.create_block();
        let written = b.create_block();
        let done = b.create_block();
        let pairs = b.ins().iconst(types::I64, (exact.output[0] / height) as i64);
        let mut initial = vec![pairs.into(), source.into(), output.into()];
        initial.extend(producer_matrix.iter().chain(&consumer_matrix).map(|&at| BlockArg::from(leaves[at].0)));
        for _ in &initial {
            b.append_block_param(row_pair, types::I64);
        }
        b.ins().jump(row_pair, &initial);
        b.switch_to_block(row_pair);
        let params = b.block_params(row_pair).to_vec();
        let [remaining, left, destination] = [params[0], params[1], params[2]];
        let (producer_bases, consumer_bases) = params[3..].split_at(producer_matrix.len());
        let mut producer_inputs = leaves.clone();
        for (&at, &base) in producer_matrix.iter().zip(producer_bases) {
            producer_inputs[at].0 = base;
        }
        let producer = CompactProductCell {
            ops: &self.producer.epilogue.ops, inputs: &producer_inputs, transposed_left: false,
        };
        let mut bias = leaves;
        for (&at, &base) in consumer_matrix.iter().zip(consumer_bases) {
            bias[at].0 = base;
        }
        let consumer = CompactProductCell {
            ops: &self.consumer.epilogue.ops, inputs: &bias, transposed_left: false,
        };
        if let Some(group) = exact.grouped {
            // Complete adjacent row pairs in disjoint private slices. One
            // consumer then uses each loaded coefficient across all pairs.
            let next = b.create_block();
            let produced = b.create_block();
            let consume = b.create_block();
            let row = b.append_block_param(next, types::I64);
            let offset = b.append_block_param(next, types::I64);
            let count = b.append_block_param(next, types::I64);
            let n = b.ins().iconst(types::I64, group.pairs as i64);
            b.ins().jump(next, &[left, scratch, n].map(Into::into));
            b.switch_to_block(next);
            numeric_product::emit_interleaved_row_pair(
                b, row, coefficients, offset, width as i64, terms as i64,
                &producer, false, produced,
            );
            b.switch_to_block(produced);
            let row = b.ins().iadd_imm(row, (terms * 16) as i64);
            let offset = b.ins().iadd_imm(offset, (width * 16) as i64);
            let count = b.ins().iadd_imm(count, -1);
            b.ins().brif(count, next, &[row, offset, count].map(Into::into), consume, &[]);
            b.switch_to_block(consume);
            group.emit(
                b, scratch, right, destination, columns as i64, inner as i64, &consumer, written,
            );
        } else if exact.interleave_rows {
            let produced = b.create_block();
            numeric_product::emit_interleaved_row_pair(
                b, left, coefficients, scratch, width as i64, terms as i64,
                &producer, false, produced,
            );
            b.switch_to_block(produced);
            numeric_product::emit_interleaved_row_pair(
                b, scratch, right, destination, columns as i64, inner as i64,
                &consumer, true, written,
            );
        } else {
            let replay = b.create_block();
            b.set_cold_block(replay);
            use numeric_product::PairOperands::{Indexed, IndexedWithReplay, SourceOrder};
            b.func.aarch64_indexed_product_loads = true;
            // A swapped multiplication can change the payload only of a NaN.
            // A producer NaN propagates through its arithmetic epilogue and the
            // consumer's complete ordered sum. Check that sum before publishing
            // this pair. Replay both products into their same private storage.
            for (producer_operands, consumer_operands) in [
                (Indexed, IndexedWithReplay(replay)),
                (SourceOrder, SourceOrder),
            ] {
                let produced = b.create_block();
                numeric_product::emit_peeled_full_width_pair(
                    b, left, coefficients, scratch, width as i64, terms as i64, &producer,
                    producer_operands, produced,
                );
                b.switch_to_block(produced);
                numeric_product::emit_peeled_full_width_pair(
                    b, scratch, right, destination, columns as i64, inner as i64, &consumer,
                    consumer_operands, written,
                );
                if matches!(producer_operands, Indexed) {
                    b.switch_to_block(replay);
                }
            }
        }
        b.switch_to_block(written);
        // Every group spans whole admitted rows. Keep its bases available to
        // each constant-displacement load/store instead of rebuilding them.
        let remaining = b.ins().iadd_imm(remaining, -1);
        let left = b.ins().iadd_imm(left, (terms * height * 8) as i64);
        let destination = b.ins().iadd_imm(destination, (columns * height * 8) as i64);
        let mut next = vec![remaining.into(), left.into(), destination.into()];
        next.extend(producer_bases.iter().map(|&base| BlockArg::from(b.ins().iadd_imm(base, (width * height * 8) as i64))));
        next.extend(consumer_bases.iter().map(|&base| BlockArg::from(b.ins().iadd_imm(base, (columns * height * 8) as i64))));
        b.ins().brif(remaining, row_pair, &next, done, &[]);
        b.switch_to_block(done);
        Ok(())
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
        [producer_columns, producer_inner, columns, inner]: [Value; 4],
        output: Value,
        rows: Value,
        bytes: usize,
        pointers: &BTreeMap<u32, Value>,
        allow_packed: bool,
    ) -> Result<(), NativeCompileError> {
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

    fn matrix_leaves(self, leaves: &[(Value, bool)]) -> BTreeSet<usize> {
        self.epilogue.ops.iter().flat_map(|(_, operands)| operands).filter_map(|source| {
            match *source {
                Source::External(at) if !leaves[at].1 => Some(at),
                _ => None,
            }
        }).collect()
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
