//! Symmetric ordered products for a source-proved X' ** X. Independent columns
//! occupy SIMD lanes. Each dot retains the shared kernel's +0 and term order.
use super::super::{
    numeric_binary::address,
    numeric_dot_core::{self, Stream},
    numeric_map_dots::paired_terms,
    numeric_product_epilogues::{CompactProductCell, not_nan},
    numeric_words::copy_f64_span,
};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, Value,
    condcodes::{FloatCC, IntCC},
    types,
};
use cranelift_frontend::FunctionBuilder;

struct Gram {
    input: Value,
    output: Value,
    columns: Value,
    inner: Value,
    stride: Value,
    ordinary: Block,
    diagonal_fill: Option<Value>,
    divisor: Option<[Value; 2]>,
}

impl Gram {
    fn normalize(&self, b: &mut FunctionBuilder<'_>, value: Value, vector: bool) -> Value {
        if let Some(divisor) = self.divisor {
            b.ins().fdiv(value, divisor[usize::from(vector)])
        } else {
            value
        }
    }

    fn store(&self, b: &mut FunctionBuilder<'_>, row: Value, column: Value, value: Value) {
        let base = b.ins().imul(row, self.columns);
        let index = b.ins().iadd(base, column);
        let dst = address(b, self.output, index);
        b.ins().store(MemFlags::new(), value, dst, 0);
    }

    fn sums(
        &self,
        b: &mut FunctionBuilder<'_>,
        row: Value,
        column: Value,
        rows: usize,
        vector: bool,
    ) -> Vec<Value> {
        let left = Stream {
            pointer: address(b, self.input, row),
            step: self.stride,
            vector: false,
        };
        let right = Stream {
            pointer: address(b, self.input, column),
            step: self.stride,
            vector,
        };
        let adjacent = b.ins().iconst(types::I64, 8);
        numeric_dot_core::emit_strided_rows(b, left, adjacent, rows, right, self.inner, vector)
    }

    fn diagonal(&self, b: &mut FunctionBuilder<'_>, row: Value, pair: bool) {
        let upper = self.sums(b, row, row, 1, pair)[0];
        let normalized = self.normalize(b, upper, pair);
        self.store(b, row, row, normalized);
        if pair {
            let next = b.ins().iadd_imm(row, 1);
            let mirrored = b.ins().extractlane(upper, 1);
            // Operand order can select a different NaN payload in the reflected
            // sum. The ordinary product overwrites the still-private result.
            not_nan(b, mirrored, false, self.ordinary);
            let reflected = if self.divisor.is_some() {
                b.ins().extractlane(normalized, 1)
            } else {
                mirrored
            };
            self.store(b, next, row, reflected);
            let last = self
                .diagonal_fill
                .unwrap_or_else(|| self.sums(b, next, next, 1, false)[0]);
            let last = self.normalize(b, last, false);
            self.store(b, next, next, last);
        }
    }

    fn off_diagonal(
        &self,
        b: &mut FunctionBuilder<'_>,
        row: Value,
        column: Value,
        rows: usize,
        vector: bool,
    ) {
        let mut sums = self.sums(b, row, column, rows, vector);
        for (i, sum) in sums.iter_mut().enumerate() {
            not_nan(b, *sum, vector, self.ordinary);
            *sum = self.normalize(b, *sum, vector);
            let r = b.ins().iadd_imm(row, i as i64);
            self.store(b, r, column, *sum);
        }
        // Transpose each two-by-two register tile into contiguous reflected
        // stores. The last odd column still has a full pair of output rows.
        for (i, pair) in sums.chunks_exact(2).enumerate() {
            let r = b.ins().iadd_imm(row, (2 * i) as i64);
            for lane in 0..if vector { 2 } else { 1 } {
                let left = if vector {
                    b.ins().extractlane(pair[0], lane)
                } else {
                    pair[0]
                };
                let right = if vector {
                    b.ins().extractlane(pair[1], lane)
                } else {
                    pair[1]
                };
                let packed = b.ins().splat(types::F64X2, left);
                let reflected = b.ins().insertlane(packed, right, 1);
                let c = b.ins().iadd_imm(column, i64::from(lane));
                self.store(b, c, r, reflected);
            }
        }
    }

    fn row_group(&self, b: &mut FunctionBuilder<'_>, r: Value, width: usize, header: Block) {
        self.diagonal(b, r, true);
        if width == 4 {
            let second = b.ins().iadd_imm(r, 2);
            self.off_diagonal(b, r, second, 2, true);
            self.diagonal(b, second, true);
        }
        let first = b.ins().iadd_imm(r, width as i64);
        let columns = b.create_block();
        b.append_block_param(columns, types::I64);
        let body = b.create_block();
        let advance = b.create_block();
        b.ins().jump(columns, &[first.into()]);
        b.switch_to_block(columns);
        let c = b.block_params(columns)[0];
        let remaining = b.ins().isub(self.columns, c);
        b.ins().brif(remaining, body, &[], advance, &[]);
        b.switch_to_block(body);
        let paired = b.create_block();
        let tail = b.create_block();
        let two = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
        b.ins().brif(two, paired, &[], tail, &[]);
        b.switch_to_block(paired);
        self.off_diagonal(b, r, c, width, true);
        let next = b.ins().iadd_imm(c, 2);
        b.ins().jump(columns, &[next.into()]);
        b.switch_to_block(tail);
        self.off_diagonal(b, r, c, width, false);
        b.ins().jump(advance, &[]);
        b.switch_to_block(advance);
        b.ins().jump(header, &[first.into()]);
    }
}

/// Source identity and the caller's already checked views prove a square
/// result. A private allocation precedes both routes; fallback requires no
/// second allocation, retains both source owners and rewrites every cell.
pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    diagonal_fill: Option<u64>,
    done: Block,
) {
    emit_impl(
        b,
        input,
        output,
        count,
        columns,
        inner,
        diagonal_fill,
        None,
        done,
    );
}

pub(in crate::native_artifact::program) fn emit_divided(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    divisor: Value,
    done: Block,
) {
    emit_impl(
        b,
        input,
        output,
        count,
        columns,
        inner,
        None,
        Some(divisor),
        done,
    );
}

fn emit_impl(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    diagonal_fill: Option<u64>,
    divisor: Option<Value>,
    done: Block,
) {
    let ordinary = b.create_block();
    let header = b.create_block();
    b.append_block_param(header, types::I64);
    let nonempty = b.create_block();
    let zero = b.ins().iconst(types::I64, 0);
    let stride = b.ins().imul_imm(columns, 8);
    let gram = Gram {
        input,
        output,
        columns,
        inner,
        stride,
        ordinary,
        diagonal_fill: diagonal_fill.map(|fill| b.ins().iconst(types::I64, fill as i64)),
        divisor: divisor.map(|scalar| [scalar, b.ins().splat(types::F64X2, scalar)]),
    };
    b.ins().jump(header, &[zero.into()]);
    b.switch_to_block(header);
    let row = b.block_params(header)[0];
    let remaining = b.ins().isub(columns, row);
    b.ins().brif(remaining, nonempty, &[], done, &[]);
    b.switch_to_block(nonempty);
    let four_rows = b.create_block();
    let fewer = b.create_block();
    let four = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 4);
    b.ins().brif(four, four_rows, &[], fewer, &[]);
    b.switch_to_block(four_rows);
    gram.row_group(b, row, 4, header);
    b.switch_to_block(fewer);
    let two_rows = b.create_block();
    let last = b.create_block();
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    b.ins().brif(two, two_rows, &[], last, &[]);
    b.switch_to_block(two_rows);
    gram.row_group(b, row, 2, header);
    b.switch_to_block(last);
    gram.diagonal(b, row, false);
    b.ins().jump(done, &[]);
    b.switch_to_block(ordinary);
    let normalize = divisor.map(|_| b.create_block()).unwrap_or(done);
    super::emit(
        b, input, input, output, count, columns, inner, true, true, true, normalize,
    );
    if let Some(divisor) = divisor {
        // A NaN in a dot may distinguish the two operand orders. Replay
        // the original ordered product and divide both orientations.
        b.switch_to_block(normalize);
        let zero = b.ins().iconst(types::I64, 0);
        let exact = b.ins().iconst(types::I64, 1);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), divisor);
        super::super::numeric_broadcast_rows::emit(
            b,
            mech_engine::native_artifact::NativeScalarOp::F64Div,
            output,
            output,
            zero,
            bits,
            output,
            count,
            columns,
            exact,
            zero,
            done,
        );
    }
}

/// Same-source proof for A ** A' over row-major input storage. Each ordered
/// dot contributes two symmetric cells while the result is still private.
pub(in crate::native_artifact::program) fn emit_row_gram(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    [rows, columns, inner]: [Value; 3],
    borrowed: Value,
    done: Block,
) {
    let ordinary = b.create_block();
    let symmetric = b.create_block();
    let enough_rows = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, rows, 2);
    let enough_terms = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, inner, 2);
    let suitable = b.ins().band(enough_rows, enough_terms);
    let suitable = b.ins().band(suitable, borrowed);
    b.ins().brif(suitable, symmetric, &[], ordinary, &[]);

    b.switch_to_block(symmetric);
    let row_bytes = b.ins().imul_imm(columns, 8);
    let input_pitch = b.ins().imul_imm(inner, 8);
    let two_rows = b.ins().iadd(row_bytes, row_bytes);
    let zero = b.ins().iconst(types::I64, 0);
    let row_loop = b.create_block();
    for _ in 0..4 {
        b.append_block_param(row_loop, types::I64);
    }
    b.ins().jump(
        row_loop,
        &[zero.into(), left.into(), output.into(), output.into()],
    );
    b.switch_to_block(row_loop);
    let [row, row_input, lower, mirror] = <[Value; 4]>::try_from(b.block_params(row_loop)).unwrap();
    let diagonal = paired_terms::emit_contiguous(b, row_input, row_input, inner, true);
    let diagonal_address = address(b, lower, row);
    b.ins()
        .store(MemFlags::new(), diagonal, diagonal_address, 0);

    let pairs = b.create_block();
    let tail = b.create_block();
    let advance = b.create_block();
    for _ in 0..4 {
        b.append_block_param(pairs, types::I64);
        b.append_block_param(tail, types::I64);
    }
    let has_pair = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, row, 2);
    let first = [right.into(), lower.into(), mirror.into(), row.into()];
    b.ins().brif(has_pair, pairs, &first, tail, &first);
    b.switch_to_block(pairs);
    let [column, lower_at, mirror_at, remaining] =
        <[Value; 4]>::try_from(b.block_params(pairs)).unwrap();
    let next_column = b.ins().iadd(column, input_pitch);
    let [first, second] =
        paired_terms::emit_contiguous_rows(b, [column, next_column], row_input, inner, true);
    // A reflected product can carry a different NaN payload. The ordinary
    // right view overwrites every result cell in source operand order.
    let valid_first = b.ins().fcmp(FloatCC::Ordered, first, first);
    let valid_second = b.ins().fcmp(FloatCC::Ordered, second, second);
    let valid = b.ins().band(valid_first, valid_second);
    let store = b.create_block();
    b.ins().brif(valid, store, &[], ordinary, &[]);
    b.switch_to_block(store);
    b.ins().store(MemFlags::new(), first, lower_at, 0);
    b.ins().store(MemFlags::new(), second, lower_at, 8);
    b.ins().store(MemFlags::new(), first, mirror_at, 0);
    let reflected = b.ins().iadd(mirror_at, row_bytes);
    b.ins().store(MemFlags::new(), second, reflected, 0);
    let column = b.ins().iadd(next_column, input_pitch);
    let lower_at = b.ins().iadd_imm(lower_at, 16);
    let mirror_at = b.ins().iadd(mirror_at, two_rows);
    let remaining = b.ins().iadd_imm(remaining, -2);
    let paired = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let next = [
        column.into(),
        lower_at.into(),
        mirror_at.into(),
        remaining.into(),
    ];
    b.ins().brif(paired, pairs, &next, tail, &next);
    b.switch_to_block(tail);
    let [column, lower_at, mirror_at, remaining] =
        <[Value; 4]>::try_from(b.block_params(tail)).unwrap();
    let last = b.create_block();
    b.ins().brif(remaining, last, &[], advance, &[]);
    b.switch_to_block(last);
    let value = paired_terms::emit_contiguous(b, row_input, column, inner, true);
    not_nan(b, value, false, ordinary);
    b.ins().store(MemFlags::new(), value, lower_at, 0);
    b.ins().store(MemFlags::new(), value, mirror_at, 0);
    b.ins().jump(advance, &[]);

    b.switch_to_block(advance);
    let next_row = b.ins().iadd_imm(row, 1);
    let row_input = b.ins().iadd(row_input, input_pitch);
    let lower = b.ins().iadd(lower, row_bytes);
    let mirror = b.ins().iadd_imm(mirror, 8);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next_row, rows);
    b.ins().brif(
        more,
        row_loop,
        &[
            next_row.into(),
            row_input.into(),
            lower.into(),
            mirror.into(),
        ],
        done,
        &[],
    );

    b.switch_to_block(ordinary);
    super::emit_right_transpose(
        b,
        left,
        right,
        output,
        [rows, columns, inner],
        borrowed,
        done,
    );
}

/// Evaluate each source-ordered product in the selected lower span. The
/// pointwise epilogue and the unchanged suffix initialize the complete row.
pub(in crate::native_artifact::program) fn emit_selected_rows(
    b: &mut FunctionBuilder<'_>,
    inputs: &[Value],
    products: &[[usize; 2]],
    unchanged: Value,
    output: Value,
    [rows, terms]: [Value; 2],
    includes_diagonal: bool,
    wide: bool,
    epilogue: &CompactProductCell<'_>,
    done: Block,
) {
    let input_pitch = b.ins().ishl_imm(terms, 3);
    let zero = b.ins().iconst(types::I64, 0);
    let head = b.create_block();
    for _ in 0..inputs.len() + 2 {
        b.append_block_param(head, types::I64);
    }
    let initial: Vec<_> = [zero]
        .into_iter()
        .chain(inputs.iter().copied())
        .chain([zero])
        .map(Into::into)
        .collect();
    b.ins().brif(rows, head, &initial, done, &[]);
    b.switch_to_block(head);
    let row_arguments = b.block_params(head).to_vec();
    let row = row_arguments[0];
    let row_inputs = &row_arguments[1..1 + inputs.len()];
    let row_index = row_arguments[1 + inputs.len()];
    let prefix = b.ins().iadd_imm(row, i64::from(includes_diagonal));

    // Two SIMD accumulators expose independent add chains and share
    // the left loads. Stay within the AArch64 vector register file and
    // use the original pair/scalar loop for every remainder.
    let pairs = b.create_block();
    let tail = b.create_block();
    let last = b.create_block();
    let suffix = b.create_block();
    for _ in 0..inputs.len() + 2 {
        b.append_block_param(pairs, types::I64);
        b.append_block_param(tail, types::I64);
    }
    let mut first: Vec<_> = inputs.iter().copied().chain([row_index, prefix]).collect();
    if wide {
        let group = b.create_block();
        let remainder = b.create_block();
        for _ in &first {
            b.append_block_param(group, types::I64);
            b.append_block_param(remainder, types::I64);
        }
        let args: Vec<_> = first.iter().copied().map(Into::into).collect();
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, prefix, 4);
        b.ins().brif(fits, group, &args, remainder, &args);
        b.switch_to_block(group);
        let args = b.block_params(group).to_vec();
        let (peers, rest) = args.split_at(inputs.len());
        let [index, remaining] = <[Value; 2]>::try_from(rest).unwrap();
        let mut packed = [Vec::new(), Vec::new()];
        for &[left, right] in products {
            let mut rows = [peers[right]; 4];
            for k in 1..4 {
                rows[k] = b.ins().iadd(rows[k - 1], input_pitch);
            }
            let sums = paired_terms::emit_shared_left_rows(b, rows, row_inputs[left], terms);
            for (lane, values) in packed.iter_mut().enumerate() {
                let low = b.ins().splat(types::F64X2, sums[2 * lane]);
                values.push(b.ins().insertlane(low, sums[2 * lane + 1], 1));
            }
        }
        for (lane, values) in packed.iter().enumerate() {
            let at = b.ins().iadd_imm(index, (2 * lane) as i64);
            let value = epilogue.apply_products(b, values, at, true);
            let destination = address(b, output, at);
            b.ins().store(MemFlags::new(), value, destination, 0);
        }
        let step = b.ins().ishl_imm(input_pitch, 2);
        let index = b.ins().iadd_imm(index, 4);
        let remaining = b.ins().iadd_imm(remaining, -4);
        let next: Vec<_> = peers
            .iter()
            .map(|&p| b.ins().iadd(p, step))
            .chain([index, remaining])
            .map(Into::into)
            .collect();
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 4);
        b.ins().brif(fits, group, &next, remainder, &next);
        b.switch_to_block(remainder);
        first = b.block_params(remainder).to_vec();
    }
    let enough = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, *first.last().unwrap(), 2);
    let first: Vec<_> = first.into_iter().map(Into::into).collect();
    b.ins().brif(enough, pairs, &first, tail, &first);
    b.switch_to_block(pairs);
    let pair_arguments = b.block_params(pairs).to_vec();
    let (peers, rest) = pair_arguments.split_at(inputs.len());
    let [index, remaining] = <[Value; 2]>::try_from(rest).unwrap();
    let next_peers: Vec<_> = peers
        .iter()
        .map(|&peer| b.ins().iadd(peer, input_pitch))
        .collect();
    let packed: Vec<_> = products
        .iter()
        .map(|&[left, right]| {
            let [first, second] = paired_terms::emit_contiguous_rows(
                b,
                [peers[right], next_peers[right]],
                row_inputs[left],
                terms,
                true,
            );
            let packed = b.ins().splat(types::F64X2, first);
            b.ins().insertlane(packed, second, 1)
        })
        .collect();
    let value = epilogue.apply_products(b, &packed, index, true);
    let destination = address(b, output, index);
    b.ins().store(MemFlags::new(), value, destination, 0);
    let advance: Vec<_> = next_peers
        .into_iter()
        .map(|peer| b.ins().iadd(peer, input_pitch))
        .collect();
    let next_index = b.ins().iadd_imm(index, 2);
    let remaining = b.ins().iadd_imm(remaining, -2);
    let another_pair = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let next: Vec<_> = advance
        .into_iter()
        .chain([next_index, remaining])
        .map(Into::into)
        .collect();
    b.ins().brif(another_pair, pairs, &next, tail, &next);

    b.switch_to_block(tail);
    let tail_arguments = b.block_params(tail).to_vec();
    let (peers, rest) = tail_arguments.split_at(inputs.len());
    let [index, remaining] = <[Value; 2]>::try_from(rest).unwrap();
    b.ins().brif(remaining, last, &[], suffix, &[]);
    b.switch_to_block(last);
    let sums: Vec<_> = products
        .iter()
        .map(|&[left, right]| {
            paired_terms::emit_contiguous(b, row_inputs[left], peers[right], terms, true)
        })
        .collect();
    let value = epilogue.apply_products(b, &sums, index, false);
    let destination = address(b, output, index);
    b.ins().store(MemFlags::new(), value, destination, 0);
    b.ins().jump(suffix, &[]);

    b.switch_to_block(suffix);
    let index = b.ins().iadd(row_index, prefix);
    let from = address(b, unchanged, index);
    let to = address(b, output, index);
    let cells = b.ins().isub(rows, prefix);
    let bytes = b.ins().ishl_imm(cells, 3);
    copy_f64_span(b, [from, to], bytes);
    let next_row = b.ins().iadd_imm(row, 1);
    let next_inputs: Vec<_> = row_inputs
        .iter()
        .map(|&input| b.ins().iadd(input, input_pitch))
        .collect();
    let index = b.ins().iadd(row_index, rows);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next_row, rows);
    let next: Vec<_> = [next_row]
        .into_iter()
        .chain(next_inputs)
        .chain([index])
        .map(Into::into)
        .collect();
    b.ins().brif(more, head, &next, done, &[]);
}
