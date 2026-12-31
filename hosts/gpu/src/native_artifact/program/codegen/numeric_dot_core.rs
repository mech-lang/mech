//! Strict ordered reductions shared by products and source-proved dot maps.
//! Streams are compiler SSA recipes, never runtime dispatch or storage. The
//! caller proves each reached load's full bounds and immutable loan lifetime.
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;

#[derive(Clone, Copy)]
pub(super) struct Stream {
    pub pointer: Value,
    /// Signed byte step between consecutive original reduction terms.
    pub step: Value,
    /// Adjacent independent output columns are contiguous at this input.
    pub vector: bool,
}
impl Stream {
    fn load(self, b: &mut FunctionBuilder<'_>, at: Value, vector: bool) -> Value {
        let pointer = self.address_at(b, at);
        self.load_at(b, pointer, vector)
    }
    fn address_at(self, b: &mut FunctionBuilder<'_>, at: Value) -> Value {
        let offset = b.ins().imul(at, self.step);
        b.ins().iadd(self.pointer, offset)
    }
    fn load_at(self, b: &mut FunctionBuilder<'_>, pointer: Value, vector: bool) -> Value {
        let packed = vector && self.vector;
        let kind = if packed {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        let value = b.ins().load(kind, MemFlags::new(), pointer, 0);
        if vector && !packed {
            b.ins().splat(types::F64.by(2).unwrap(), value)
        } else {
            value
        }
    }
}
/// A product tile has one common reduction position across adjacent rows.
/// Comprehension reductions may instead supply unrelated signed streams.
enum LeftStreams<'a> {
    Independent(&'a [Stream]),
    SharedFirst(&'a [Stream]),
    Rows {
        first: Stream,
        pitch: Value,
        count: usize,
    },
}
impl LeftStreams<'_> {
    fn count(&self) -> usize {
        match self {
            Self::Independent(streams) | Self::SharedFirst(streams) => streams.len(),
            Self::Rows { count, .. } => *count,
        }
    }
    fn load_each(
        self,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        vector: bool,
        mut term: impl FnMut(&mut FunctionBuilder<'_>, usize, Value),
    ) {
        match self {
            Self::Independent(streams) | Self::SharedFirst(streams) => {
                for (index, &stream) in streams.iter().enumerate() {
                    let value = stream.load(b, at, vector);
                    term(b, index, value);
                }
            }
            Self::Rows {
                first,
                pitch,
                count,
            } => {
                let mut pointer = first.address_at(b, at);
                for index in 0..count {
                    if index > 0 {
                        pointer = b.ins().iadd(pointer, pitch);
                    }
                    let value = first.load_at(b, pointer, vector);
                    term(b, index, value);
                }
            }
        }
    }
}
/// One reached right load serves up to four independent left-row sums. SIMD
/// lanes represent separate outputs. Every output keeps original +0, term
/// order, separate rounded multiply and add; no partial or horizontal sums.
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
    vector: bool,
) -> Vec<Value> {
    emit_inner(
        b,
        LeftStreams::Independent(left),
        right,
        count,
        vector,
        None,
    )
    .0
}
pub(super) fn emit_rows(
    b: &mut FunctionBuilder<'_>,
    first: Stream,
    row_pitch: Value,
    rows: usize,
    right: Stream,
    count: Value,
    vector: bool,
) -> Vec<Value> {
    let left = LeftStreams::Rows {
        first,
        pitch: row_pitch,
        count: rows,
    };
    emit_inner(b, left, right, count, vector, None).0
}
/// Broadcast one invariant factor across independent ordered streams.
/// Keep the original operand order even when the shared stream is first.
pub(super) fn emit_columns_recorded(
    b: &mut FunctionBuilder<'_>,
    columns: &[Stream],
    shared: Stream,
    count: Value,
    maximum: u64,
    shared_first: bool,
) -> (Vec<Value>, Vec<super::numeric_transaction::LoopBound>) {
    let streams = if shared_first {
        LeftStreams::SharedFirst(columns)
    } else {
        LeftStreams::Independent(columns)
    };
    emit_inner(b, streams, shared, count, true, Some(maximum))
}
pub(super) fn emit_recorded(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
    vector: bool,
    maximum: u64,
) -> (Vec<Value>, Vec<super::numeric_transaction::LoopBound>) {
    emit_inner(
        b,
        LeftStreams::Independent(left),
        right,
        count,
        vector,
        Some(maximum),
    )
}
fn emit_inner(
    b: &mut FunctionBuilder<'_>,
    left: LeftStreams<'_>,
    right: Stream,
    count: Value,
    vector: bool,
    maximum: Option<u64>,
) -> (Vec<Value>, Vec<super::numeric_transaction::LoopBound>) {
    assert!((1..=4).contains(&left.count()));
    let kind = if vector {
        types::F64.by(2).unwrap()
    } else {
        types::F64
    };
    let cursor = b.declare_var(types::I64);
    let sums = (0..left.count())
        .map(|_| b.declare_var(kind))
        .collect::<Vec<_>>();
    let zero = b.ins().iconst(types::I64, 0);
    let identity = b.ins().f64const(0.0);
    let identity = if vector {
        b.ins().splat(kind, identity)
    } else {
        identity
    };
    b.def_var(cursor, zero);
    for &sum in &sums {
        b.def_var(sum, identity);
    }
    let head = b.create_block();
    let body = b.create_block();
    let done = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let at = b.use_var(cursor);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let rhs = right.load(b, at, vector);
    let reverse = matches!(left, LeftStreams::SharedFirst(_));
    left.load_each(b, at, vector, |b, index, lhs| {
        let (lhs, rhs) = if reverse { (rhs, lhs) } else { (lhs, rhs) };
        let sum = sums[index];
        let term = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
        let prior = b.use_var(sum);
        let next = f64_arithmetic(b, NativeScalarOp::F64Add, prior, term);
        b.def_var(sum, next);
    });
    let next = b.ins().iadd_imm(at, 1);
    b.def_var(cursor, next);
    b.ins().jump(head, &[]);
    b.switch_to_block(done);
    let sums = sums.into_iter().map(|sum| b.use_var(sum)).collect();
    let loops = maximum
        .map(|maximum| super::numeric_transaction::LoopBound {
            header: head,
            latches: std::collections::BTreeSet::from([body]),
            maximum,
        })
        .into_iter()
        .collect();
    (sums, loops)
}

/// Carry both addresses through a nonempty ordered dot. The enclosing
/// source proof has checked the complete span of each affine stream.
pub(super) fn emit_carried_dot(
    b: &mut FunctionBuilder<'_>,
    [left, right]: [Stream; 2],
    count: Value,
    maximum: Option<u64>,
) -> (Value, Option<super::numeric_transaction::LoopBound>) {
    let body = b.create_block();
    let done = b.create_block();
    for ty in [types::I64, types::I64, types::I64, types::F64] {
        b.append_block_param(body, ty);
    }
    let result = b.append_block_param(done, types::F64);
    let zero = b.ins().f64const(0.0);
    let start = [left.pointer, right.pointer, count, zero];
    b.ins().jump(body, &start.map(Into::into));
    b.switch_to_block(body);

    let [lhs, rhs, remaining, sum] = <[Value; 4]>::try_from(b.block_params(body)).unwrap();
    let a = left.load_at(b, lhs, false);
    let c = right.load_at(b, rhs, false);
    let term = f64_arithmetic(b, NativeScalarOp::F64Mul, a, c);
    let next_sum = f64_arithmetic(b, NativeScalarOp::F64Add, sum, term);
    let lhs = b.ins().iadd(lhs, left.step);
    let rhs = b.ins().iadd(rhs, right.step);
    let remaining = b.ins().iadd_imm(remaining, -1);
    let next = [lhs, rhs, remaining, next_sum];
    b.ins().brif(
        remaining,
        body,
        &next.map(Into::into),
        done,
        &[next_sum.into()],
    );
    b.switch_to_block(done);

    let audited = maximum.map(|maximum| super::numeric_transaction::LoopBound {
        header: body,
        latches: std::collections::BTreeSet::from([body]),
        maximum,
    });
    (result, audited)
}

/// Expand complete groups of four terms over the same checked streams.
/// Each product and every addition retains the original scalar order.
pub(super) fn emit_grouped_dot(
    b: &mut FunctionBuilder<'_>,
    streams: [Stream; 2],
    count: Value,
    maximum: Option<u64>,
) -> (Value, Option<super::numeric_transaction::LoopBound>) {
    fn update(
        b: &mut FunctionBuilder<'_>,
        [left, right]: [Stream; 2],
        pointers: [Value; 2],
        mut sum: Value,
        count: usize,
    ) -> Value {
        let streams = [
            Stream {
                pointer: pointers[0],
                ..left
            },
            Stream {
                pointer: pointers[1],
                ..right
            },
        ];
        for at in 0..count {
            let at = b.ins().iconst(types::I64, at as i64);
            let lhs = streams[0].load(b, at, false);
            let rhs = streams[1].load(b, at, false);
            let term = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
            sum = f64_arithmetic(b, NativeScalarOp::F64Add, sum, term);
        }
        sum
    }

    let body = b.create_block();
    let tail = b.create_block();
    let pair = b.create_block();
    let odd = b.create_block();
    let single = b.create_block();
    let done = b.create_block();
    for ty in [types::I64, types::I64, types::I64, types::F64] {
        b.append_block_param(body, ty);
    }
    for block in [tail, odd] {
        for ty in [types::I64, types::I64, types::F64] {
            b.append_block_param(block, ty);
        }
    }
    let result = b.append_block_param(done, types::F64);
    let groups = b.ins().ushr_imm(count, 2);
    let zero = b.ins().f64const(0.0);
    let [left, right] = streams.map(|stream| stream.pointer);
    b.ins().brif(
        groups,
        body,
        &[left.into(), right.into(), groups.into(), zero.into()],
        tail,
        &[left.into(), right.into(), zero.into()],
    );
    b.switch_to_block(body);
    let [left, right, groups, sum] = <[Value; 4]>::try_from(b.block_params(body)).unwrap();
    let sum = update(b, streams, [left, right], sum, 4);
    let left_step = b.ins().imul_imm(streams[0].step, 4);
    let right_step = b.ins().imul_imm(streams[1].step, 4);
    let left = b.ins().iadd(left, left_step);
    let right = b.ins().iadd(right, right_step);
    let groups = b.ins().iadd_imm(groups, -1);
    b.ins().brif(
        groups,
        body,
        &[left.into(), right.into(), groups.into(), sum.into()],
        tail,
        &[left.into(), right.into(), sum.into()],
    );

    b.switch_to_block(tail);
    let [left, right, sum] = <[Value; 3]>::try_from(b.block_params(tail)).unwrap();
    let two = b.ins().band_imm(count, 2);
    b.ins().brif(
        two,
        pair,
        &[],
        odd,
        &[left.into(), right.into(), sum.into()],
    );
    b.switch_to_block(pair);
    let sum = update(b, streams, [left, right], sum, 2);
    let left_step = b.ins().imul_imm(streams[0].step, 2);
    let right_step = b.ins().imul_imm(streams[1].step, 2);
    let left = b.ins().iadd(left, left_step);
    let right = b.ins().iadd(right, right_step);
    b.ins().jump(odd, &[left.into(), right.into(), sum.into()]);

    b.switch_to_block(odd);
    let [left, right, sum] = <[Value; 3]>::try_from(b.block_params(odd)).unwrap();
    let one = b.ins().band_imm(count, 1);
    b.ins().brif(one, single, &[], done, &[sum.into()]);
    b.switch_to_block(single);
    let sum = update(b, streams, [left, right], sum, 1);
    b.ins().jump(done, &[sum.into()]);
    b.switch_to_block(done);

    (
        result,
        maximum.map(|maximum| super::numeric_transaction::LoopBound {
            header: body,
            latches: std::collections::BTreeSet::from([body]),
            maximum: maximum / 4,
        }),
    )
}

/// Four adjacent output columns share each broadcast in a dense row tile.
/// The two packed accumulators per row each keep their own ordered sum.
pub(super) fn emit_four_columns(
    b: &mut FunctionBuilder<'_>,
    first: Stream,
    pitch: Value,
    right: Stream,
    count: Value,
) -> [[Value; 2]; 4] {
    debug_assert!(!first.vector && right.vector);
    let last = Stream {
        pointer: b.ins().iadd_imm(right.pointer, 16),
        ..right
    };
    let left = LeftStreams::Rows {
        first,
        pitch,
        count: 4,
    };

    let cursor = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.def_var(cursor, zero);
    let zero = b.ins().f64const(0.0);
    let identity = b.ins().splat(types::F64X2, zero);
    let sums: [[_; 2]; 4] = std::array::from_fn(|_| {
        std::array::from_fn(|_| {
            let sum = b.declare_var(types::F64X2);
            b.def_var(sum, identity);
            sum
        })
    });

    let head = b.create_block();
    let body = b.create_block();
    let done = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let at = b.use_var(cursor);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let weights = [right.load(b, at, true), last.load(b, at, true)];
    left.load_each(b, at, true, |b, row, factor| {
        for (sum, weight) in sums[row].into_iter().zip(weights) {
            let term = f64_arithmetic(b, NativeScalarOp::F64Mul, factor, weight);
            let prior = b.use_var(sum);
            let after = f64_arithmetic(b, NativeScalarOp::F64Add, prior, term);
            b.def_var(sum, after);
        }
    });
    let next = b.ins().iadd_imm(at, 1);
    b.def_var(cursor, next);
    b.ins().jump(head, &[]);
    b.switch_to_block(done);
    sums.map(|row| row.map(|sum| b.use_var(sum)))
}

/// Symmetric ordered products share one physical reduction stride.
/// Carry each address through the steady loop, with one RHS load per term.
pub(super) fn emit_strided_rows(
    b: &mut FunctionBuilder<'_>,
    first: Stream,
    row_pitch: Value,
    rows: usize,
    right: Stream,
    count: Value,
    vector: bool,
) -> Vec<Value> {
    emit_address_tile(
        b,
        first,
        row_pitch,
        rows,
        right,
        1,
        count,
        vector,
        true,
        false,
        None,
        PairLanes::Columns {
            indexed_left: false,
        },
        None,
    )
}

pub(super) const MAX_FULL_ROW_PAIRS: usize = 16;

/// Traverse the common reduction dimension once for a bounded output tile.
pub(super) fn emit_register_tile(
    b: &mut FunctionBuilder<'_>,
    left: Stream,
    row_pitch: Value,
    height: usize,
    right: Stream,
    packs: usize,
    count: Value,
    adjacent_right_pairs: bool,
) -> Vec<Value> {
    emit_address_tile(
        b,
        left,
        row_pitch,
        height,
        right,
        packs,
        count,
        right.vector,
        false,
        adjacent_right_pairs,
        None,
        PairLanes::Columns {
            indexed_left: false,
        },
        None,
    )
}

/// A proved leading term has already seeded each independent column.
#[cfg(feature = "canonical-native-program")]
pub(super) fn emit_register_tile_from(
    b: &mut FunctionBuilder<'_>,
    left: Stream,
    row_pitch: Value,
    height: usize,
    right: Stream,
    count: Value,
    seed: &[Value],
    stream_packs: bool,
) -> Vec<Value> {
    let layout = if stream_packs {
        PairLanes::StreamedColumns
    } else {
        PairLanes::Columns {
            indexed_left: false,
        }
    };
    emit_address_tile(
        b,
        left,
        row_pitch,
        height,
        right,
        seed.len() / height,
        count,
        right.vector,
        false,
        true,
        None,
        layout,
        Some(seed),
    )
}

#[derive(Clone, Copy)]
pub(super) enum PairLanes {
    Columns { indexed_left: bool },
    StreamedColumns,
    InterleavedRows,
    SeparateRows { stride_bytes: i32 },
}

/// The caller's checked dimensions admit this whole positive reduction.
pub(super) fn emit_peeled_register_pair(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    columns: i64,
    inner: i64,
    layout: PairLanes,
) -> Vec<Value> {
    emit_peeled_register_tile(b, left, right, columns, inner, 2, layout)
}

pub(super) fn emit_peeled_register_tile(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    columns: i64,
    inner: i64,
    height: usize,
    layout: PairLanes,
) -> Vec<Value> {
    let row_pitch = b.ins().iconst(types::I64, inner * 8);
    let right_pitch = b.ins().iconst(types::I64, columns * 8);
    let left_stride = match layout {
        PairLanes::InterleavedRows => 16,
        _ => 8,
    };
    let step = b.ins().iconst(types::I64, left_stride);
    let count = b.ins().iconst(types::I64, inner);
    emit_address_tile(
        b,
        Stream {
            pointer: left,
            step,
            vector: false,
        },
        row_pitch,
        height,
        Stream {
            pointer: right,
            step: right_pitch,
            vector: true,
        },
        (columns / 2) as usize,
        count,
        true,
        false,
        true,
        Some(inner),
        layout,
        None,
    )
}

/// Emit the complete ordered reduction for a fixed tile of dense output rows.
pub(super) fn emit_unrolled_register_tile(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    columns: i64,
    terms: i64,
    height: usize,
    layout: PairLanes,
) -> Vec<Value> {
    let row_pitch = b.ins().iconst(types::I64, terms * 8);
    let left_step = b.ins().iconst(types::I64, 8);
    let right_step = b.ins().iconst(types::I64, columns * 8);
    let tile = RowTile {
        left: Stream {
            pointer: left,
            step: left_step,
            vector: false,
        },
        row_pitch,
        height,
        right: Stream {
            pointer: right,
            step: right_step,
            vector: true,
        },
        packs: (columns / 2) as usize,
        vector: true,
        adjacent_right_pairs: true,
        layout,
    };
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(types::F64X2, zero);
    let mut sums = vec![zero; height * tile.packs];
    let mut term = 0;
    if let PairLanes::SeparateRows { stride_bytes } = layout {
        // Load two consecutive factors from each admitted row and turn
        // them into the two row-lane vectors. This replaces the two
        // separate strided lane insertions for each row pair.
        for pair in 0..terms / 2 {
            let offset = (pair * 16) as i32;
            let mut factors = [
                Vec::with_capacity(height / 2),
                Vec::with_capacity(height / 2),
            ];
            for row in (0..height).step_by(2) {
                let at = offset + row as i32 * stride_bytes;
                let top = b.ins().load(types::F64X2, MemFlags::new(), left, at);
                let bottom = b
                    .ins()
                    .load(types::F64X2, MemFlags::new(), left, at + stride_bytes);
                let [first, second] = super::numeric_transpose::interleave(b, top, bottom);
                factors[0].push(first);
                factors[1].push(second);
            }
            for pair_factors in factors {
                let rhs = b.ins().iadd_imm(right, term * columns * 8);
                sums = RowTile::row_lane_updates(b, &pair_factors, rhs, 0, &sums);
                term += 1;
            }
        }
    }
    for term in term..terms {
        let lhs = b.ins().iadd_imm(left, term * 8);
        let rhs = b.ins().iadd_imm(right, term * columns * 8);
        sums = tile.term(b, lhs, rhs, &sums, false);
    }
    sums
}

/// Fold a bounded tile of independent admitted columns. The packed producer bank holds two
/// rows for each term, and the right-hand stride is the complete matrix width.
pub(super) fn emit_unrolled_packed_tile(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    stride_bytes: i64,
    terms: i64,
    columns: i64,
) -> Vec<Value> {
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(types::F64X2, zero);
    let mut sums = vec![zero; columns as usize];
    // Keep every paired load within the target's signed scaled displacement.
    let max_pack_offset = 8 * (columns - 4);
    let terms_per_base = 1 + (1008 - max_pack_offset) / stride_bytes;
    for term in 0..terms {
        let factors = b
            .ins()
            .load(types::F64X2, MemFlags::new(), left, (term * 16) as i32);
        let relative_term = term % terms_per_base;
        let base = b
            .ins()
            .iadd_imm(right, (term - relative_term) * stride_bytes);
        let offset = (relative_term * stride_bytes) as i32;
        sums = RowTile::row_lane_updates(b, &[factors], base, offset, &sums);
    }
    sums
}

/// Shared ordered term for a tile of independent outputs. Each operand view is
/// fully admitted by the caller. A stream stride may be signed or zero.
struct RowTile {
    left: Stream,
    row_pitch: Value,
    height: usize,
    right: Stream,
    packs: usize,
    vector: bool,
    adjacent_right_pairs: bool,
    layout: PairLanes,
}
impl RowTile {
    fn term(
        &self,
        b: &mut FunctionBuilder<'_>,
        lhs: Value,
        rhs: Value,
        previous: &[Value],
        stream_rows: bool,
    ) -> Vec<Value> {
        let (indexed_left, stream_packs) = match self.layout {
            PairLanes::Columns { indexed_left } => {
                (indexed_left, self.height > 1 && self.packs > 2)
            }
            PairLanes::StreamedColumns => (false, true),
            PairLanes::InterleavedRows | PairLanes::SeparateRows { .. } => {
                return self.row_lane_term(b, lhs, rhs, previous);
            }
        };
        if stream_rows {
            // The common RHS is available before the row loads. Keep each
            // scalar load with its broadcast, multiply, and independent sum.
            let right = self.right.load_at(b, rhs, self.vector);
            let mut pointer = lhs;
            return previous
                .iter()
                .enumerate()
                .map(|(row, &sum)| {
                    if row > 0 {
                        pointer = b.ins().iadd(pointer, self.row_pitch);
                    }
                    let left = self.left.load_at(b, pointer, self.vector);
                    let term = f64_arithmetic(b, NativeScalarOp::F64Mul, left, right);
                    f64_arithmetic(b, NativeScalarOp::F64Add, sum, term)
                })
                .collect();
        }
        let mut left_row = lhs;
        let factors = (0..self.height)
            .map(|row| {
                if row > 0 {
                    left_row = b.ins().iadd(left_row, self.row_pitch);
                }
                if indexed_left {
                    let scalar = self.left.load_at(b, left_row, false);
                    b.func.preserve_value_placement(scalar);
                    return b.ins().splat(types::F64X2, scalar);
                }
                let factor = self.left.load_at(b, left_row, self.vector);
                if stream_packs {
                    // The same replicated load serves every adjacent column pair.
                    b.func.preserve_value_placement(factor);
                }
                factor
            })
            .collect::<Vec<_>>();
        let mut sums = Vec::with_capacity(self.height * self.packs);
        let mut paired_right = None;
        for (pack, group) in previous.chunks_exact(self.height).enumerate() {
            let offset = (16 * pack) as i32;
            let right_term = if let Some(saved) = paired_right.take() {
                saved
            } else if self.adjacent_right_pairs && pack + 1 < self.packs {
                // Both packs belong to the same admitted row. Load them
                // together and keep just one additional vector live.
                let (first, second) =
                    b.ins()
                        .load_f64x2_pair(types::F64X2, MemFlags::new(), rhs, offset);
                paired_right = Some(second);
                first
            } else {
                let right_at = b.ins().iadd_imm(rhs, i64::from(offset));
                self.right.load_at(b, right_at, self.vector)
            };
            for (&left_term, &sum) in factors.iter().zip(group) {
                // By-element multiplication reads its coefficient on the
                // right. The caller replays any NaN in source operand order.
                let (lhs, rhs) = if indexed_left {
                    (right_term, left_term)
                } else {
                    (left_term, right_term)
                };
                let term = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
                let sum = f64_arithmetic(b, NativeScalarOp::F64Add, sum, term);
                if stream_packs {
                    // Keep each RHS vector live for its immediate updates.
                    // Lifting all RHS loads ahead of all sums spills the tile.
                    b.func.preserve_value_placement(sum);
                }
                sums.push(sum);
            }
        }
        sums
    }

    fn row_lane_term(
        &self,
        b: &mut FunctionBuilder<'_>,
        lhs: Value,
        rhs: Value,
        previous: &[Value],
    ) -> Vec<Value> {
        let factors = match self.layout {
            PairLanes::InterleavedRows => vec![b.ins().load(types::F64X2, MemFlags::new(), lhs, 0)],
            PairLanes::SeparateRows { stride_bytes } => (0..self.height / 2)
                .map(|pair| {
                    let base = b
                        .ins()
                        .iadd_imm(lhs, 2 * pair as i64 * i64::from(stride_bytes));
                    b.ins()
                        .load_f64x2_strided(types::F64X2, MemFlags::new(), base, stride_bytes)
                })
                .collect(),
            PairLanes::Columns { .. } | PairLanes::StreamedColumns => {
                unreachable!("row-lane schedule required")
            }
        };
        Self::row_lane_updates(b, &factors, rhs, 0, previous)
    }

    fn row_lane_updates(
        b: &mut FunctionBuilder<'_>,
        factors: &[Value],
        rhs: Value,
        base_offset: i32,
        previous: &[Value],
    ) -> Vec<Value> {
        for &row_pair in factors {
            b.func.preserve_value_placement(row_pair);
        }
        let mut sums = Vec::with_capacity(previous.len());
        let lanes = factors.len();
        for (group, accumulators) in previous.chunks(4 * lanes).enumerate() {
            let offset = base_offset + (group * 32) as i32;
            let weights = if accumulators.len() == 4 * lanes {
                let (first, second) =
                    b.ins()
                        .load_f64x2_pair(types::F64X2, MemFlags::new(), rhs, offset);
                [first, second]
            } else {
                let last = b.ins().load(types::F64X2, MemFlags::new(), rhs, offset);
                [last; 2]
            };
            for (column, group) in accumulators.chunks_exact(lanes).enumerate() {
                let coefficient = b.ins().extractlane(weights[column / 2], (column % 2) as u8);
                let scale = b.ins().splat(types::F64X2, coefficient);
                for (&row_pair, &sum) in factors.iter().zip(group) {
                    let product = f64_arithmetic(b, NativeScalarOp::F64Mul, row_pair, scale);
                    let next = f64_arithmetic(b, NativeScalarOp::F64Add, sum, product);
                    b.func.preserve_value_placement(next);
                    sums.push(next);
                }
            }
        }
        sums
    }
}

/// Traverse the common reduction dimension once for a bounded output tile.
/// Each accumulator keeps the original order and holds one scalar or pair.
fn emit_address_tile(
    b: &mut FunctionBuilder<'_>,
    left: Stream,
    row_pitch: Value,
    height: usize,
    right: Stream,
    packs: usize,
    count: Value,
    vector: bool,
    stream_rows: bool,
    adjacent_right_pairs: bool,
    admitted_terms: Option<i64>,
    layout: PairLanes,
    seed: Option<&[Value]>,
) -> Vec<Value> {
    debug_assert!((1..=4).contains(&height));
    debug_assert!(!stream_rows || packs == 1);
    debug_assert!((1..=MAX_FULL_ROW_PAIRS).contains(&packs));
    debug_assert!(packs == 1 || (right.vector && vector));
    debug_assert!(height * packs <= 24);
    let kind = if vector { types::F64X2 } else { types::F64 };
    let initial = seed.map_or_else(
        || {
            let zero = b.ins().f64const(0.0);
            let identity = if vector {
                b.ins().splat(kind, zero)
            } else {
                zero
            };
            vec![identity; height * packs]
        },
        |values| values.to_vec(),
    );
    let body = b.create_block();
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(body, types::I64);
    }
    for _ in 0..height * packs {
        b.append_block_param(body, kind);
        b.append_block_param(done, kind);
    }
    let tile = RowTile {
        left,
        row_pitch,
        height,
        right,
        packs,
        vector,
        adjacent_right_pairs,
        layout,
    };
    if let Some(terms) = admitted_terms {
        debug_assert!(terms > 0);
        let first = tile.term(b, left.pointer, right.pointer, &initial, stream_rows);
        if terms == 1 {
            return first;
        }
        let lhs = b.ins().iadd(left.pointer, left.step);
        let rhs = b.ins().iadd(right.pointer, right.step);
        let remaining = b.ins().iconst(types::I64, terms - 1);
        let mut next = vec![lhs.into(), rhs.into(), remaining.into()];
        next.extend(first.into_iter().map(cranelift_codegen::ir::BlockArg::from));
        b.ins().jump(body, &next);
    } else {
        let initial: Vec<_> = initial.into_iter().map(Into::into).collect();
        let mut first = vec![left.pointer.into(), right.pointer.into(), count.into()];
        first.extend_from_slice(&initial);
        b.ins().brif(count, body, &first, done, &initial);
    }
    b.switch_to_block(body);
    let params = b.block_params(body).to_vec();
    let [lhs, rhs, remaining] = [params[0], params[1], params[2]];
    let sums: Vec<_> = tile
        .term(b, lhs, rhs, &params[3..], stream_rows)
        .into_iter()
        .map(Into::into)
        .collect();
    let next = b.ins().iadd_imm(remaining, -1);
    let lhs = b.ins().iadd(lhs, left.step);
    let rhs = b.ins().iadd(rhs, right.step);
    let mut update = vec![lhs.into(), rhs.into(), next.into()];
    update.extend_from_slice(&sums);
    b.ins().brif(next, body, &update, done, &sums);
    b.switch_to_block(done);
    b.block_params(done).to_vec()
}

#[cfg(test)]
#[path = "numeric_dot_core_tests.rs"]
mod tests;
