//! Count matches in bit planes. In a plane, the same 64 columns of
//! successive rows are contiguous so the inner loop can load row pairs in
//! parallel. A zero plane supplies the carry at the right edge.
use super::{Arg, Body, Helper, Result};
use cranelift_codegen::ir::{
    Endianness, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Type, Value, condcodes::IntCC,
    types,
};

#[path = "emit_rotated_square_count.rs"]
mod rotated_square_count;

struct Planes {
    base: Value,
    height: Value,
    width: Value,
    stride: Value,
}

#[derive(Clone, Copy)]
struct RowPair {
    upper: Value,
    lower: Value,
}

#[derive(Clone, Copy)]
struct CornerPlanes {
    left: RowPair,
    right: Option<RowPair>,
    carry: Option<(RowPair, Value, Value)>,
}

enum Alignment {
    WholeWord,
    InWord(Value),
    AcrossWords(Value),
}

impl<M: cranelift_module::Module> Body<'_, '_, M> {
    fn sum_for(
        &mut self,
        count: Value,
        start: Value,
        mut body: impl FnMut(&mut Self, Value, Value) -> Value,
    ) -> Value {
        let header = self.b.create_block();
        let work = self.b.create_block();
        let end = self.b.create_block();
        let index = self.b.append_block_param(header, types::I64);
        let total = self
            .b
            .append_block_param(header, self.b.func.dfg.value_type(start));
        let zero = self.arg(Arg::Literal(0));
        self.b.ins().jump(header, &[zero.into(), start.into()]);
        self.b.switch_to_block(header);
        let more = self.b.ins().icmp(IntCC::UnsignedLessThan, index, count);
        self.b.ins().brif(more, work, &[], end, &[]);
        self.b.switch_to_block(work);
        let sum = body(self, index, total);
        let next = self.b.ins().iadd_imm(index, 1);
        self.b.ins().jump(header, &[next.into(), sum.into()]);
        self.b.switch_to_block(end);
        total
    }

    fn minimum(&mut self, left: Value, right: Value) -> Value {
        let less = self.b.ins().icmp(IntCC::UnsignedLessThan, left, right);
        self.b.ins().select(less, left, right)
    }

    fn intersection(&mut self, kind: Type, plane: RowPair, offset: Value) -> Value {
        let flags = MemFlags::new().with_notrap();
        let upper = self.b.ins().iadd(plane.upper, offset);
        let upper = self.b.ins().load(kind, flags, upper, 0);
        let lower = self.b.ins().iadd(plane.lower, offset);
        let lower = self.b.ins().load(kind, flags, lower, 0);
        self.b.ins().band(upper, lower)
    }

    fn square_bits(&mut self, kind: Type, offset: Value, planes: CornerPlanes) -> Value {
        let CornerPlanes { left, right, carry } = planes;
        let common = self.intersection(kind, left, offset);
        let right = match right {
            Some(plane) => self.intersection(kind, plane, offset),
            None => common,
        };
        let right = if let Some((carry, shift, carry_shift)) = carry {
            let more = self.intersection(kind, carry, offset);
            let lo = self.b.ins().ushr(right, shift);
            let hi = self.b.ins().ishl(more, carry_shift);
            self.b.ins().bor(lo, hi)
        } else {
            right
        };
        self.b.ins().band(common, right)
    }

    fn count_vector_batch(&mut self, count: Value, offset: Value, planes: CornerPlanes) -> Value {
        let zero = self.b.ins().iconst(types::I16, 0);
        let zero = self.b.ins().splat(types::I16X8, zero);
        let groups = self.b.ins().ushr_imm(count, 2);
        let total = self.count_vectors(groups, offset, zero, planes, 4);
        let tail = self.b.ins().band_imm(count, 3);
        let bytes = self.b.ins().ishl_imm(groups, 6);
        let offset = self.b.ins().iadd(offset, bytes);
        self.count_vectors(tail, offset, total, planes, 1)
    }

    fn count_vectors(
        &mut self,
        count: Value,
        offset: Value,
        start: Value,
        planes: CornerPlanes,
        unroll: i64,
    ) -> Value {
        let CornerPlanes { left, right, carry } = planes;
        let work = self.b.create_block();
        let end = self.b.create_block();
        let result = self.b.append_block_param(end, types::I16X8);
        let remaining = self.b.append_block_param(work, types::I64);
        let total = self.b.append_block_param(work, types::I16X8);
        let mut caller = vec![count.into(), start.into()];
        let mut cursors = Vec::with_capacity(6);
        let mut init = |pair: RowPair| {
            let upper = self.b.append_block_param(work, types::I64);
            let lower = self.b.append_block_param(work, types::I64);
            cursors.extend([upper, lower]);
            for base in [pair.upper, pair.lower] {
                caller.push(self.b.ins().iadd(base, offset).into());
            }
            RowPair { upper, lower }
        };
        let left = init(left);
        let right = right.map(&mut init);
        let carry = carry.map(|(plane, lo, hi)| (init(plane), lo, hi));
        self.b
            .ins()
            .brif(count, work, &caller, end, &[start.into()]);
        self.b.switch_to_block(work);
        let planes = CornerPlanes { left, right, carry };
        let vector_population = |this: &mut Self, i: i64| {
            let offset = this.arg(Arg::Literal((16 * i) as u64));
            let squares = this.square_bits(types::I64X2, offset, planes);
            let bytes = this.b.ins().bitcast(
                types::I8X16,
                MemFlags::new().with_endianness(Endianness::Little),
                squares,
            );
            this.b.ins().popcnt(bytes)
        };
        let first = vector_population(self, 0);
        let counts = if unroll == 4 {
            let second = vector_population(self, 1);
            let third = vector_population(self, 2);
            let fourth = vector_population(self, 3);
            let left = self.b.ins().iadd(first, second);
            let right = self.b.ins().iadd(third, fourth);
            self.b.ins().iadd(left, right)
        } else {
            first
        };
        let lo = self.b.ins().uwiden_low(counts);
        let hi = self.b.ins().uwiden_high(counts);
        let sums = self.b.ins().iadd_pairwise(lo, hi);
        let sum = self.b.ins().iadd(total, sums);
        let next = self.b.ins().iadd_imm(remaining, -1);
        caller.clear();
        caller.push(next.into());
        caller.push(sum.into());
        for cursor in cursors {
            caller.push(self.b.ins().iadd_imm(cursor, 16 * unroll).into());
        }
        self.b.ins().brif(next, work, &caller, end, &[sum.into()]);
        self.b.switch_to_block(end);
        result
    }

    fn count_plane(
        &mut self,
        stride: Value,
        pairs: Value,
        left: RowPair,
        right: Option<RowPair>,
        bits: Option<Value>,
    ) -> Value {
        let carry = bits.map(|bits| {
            let plane = right.unwrap_or(left);
            let upper = self.b.ins().iadd(plane.upper, stride);
            let lower = self.b.ins().iadd(plane.lower, stride);
            let word_bits = self.arg(Arg::Literal(64));
            let carry_shift = self.b.ins().isub(word_bits, bits);
            (RowPair { upper, lower }, bits, carry_shift)
        });
        let planes = CornerPlanes { left, right, carry };
        let zero = self.arg(Arg::Literal(0));
        if !cfg!(target_arch = "aarch64") {
            return self.sum_for(pairs, zero, |this, row, total| {
                let offset = this.b.ins().ishl_imm(row, 3);
                let squares = this.square_bits(types::I64, offset, planes);
                let count = this.b.ins().popcnt(squares);
                this.b.ins().iadd(total, count)
            });
        }

        // Each vector counts squares for two adjacent upper rows. Accumulate
        // at most 2048 vectors before reducing into a checked scalar subtotal.
        let vectors = self.b.ins().ushr_imm(pairs, 1);
        let batches = self.b.ins().iadd_imm(vectors, 2047);
        let batches = self.b.ins().ushr_imm(batches, 11);
        let sum = self.sum_for(batches, zero, |this, batch, sum| {
            let first = this.b.ins().ishl_imm(batch, 11);
            let remaining = this.b.ins().isub(vectors, first);
            let batch_size = this.arg(Arg::Literal(2048));
            let count = this.minimum(remaining, batch_size);
            let offset = this.b.ins().ishl_imm(first, 4);
            let packed = this.count_vector_batch(count, offset, planes);
            let count = this.horizontal_populations(packed);
            this.b.ins().iadd(sum, count)
        });
        self.count_odd_row(pairs, vectors, planes, sum)
    }

    fn horizontal_populations(&mut self, packed: Value) -> Value {
        let lo = self.b.ins().uwiden_low(packed);
        let hi = self.b.ins().uwiden_high(packed);
        let sums = self.b.ins().iadd_pairwise(lo, hi);
        let sums = self.b.ins().iadd_pairwise(sums, sums);
        let sums = self.b.ins().iadd_pairwise(sums, sums);
        let count = self.b.ins().extractlane(sums, 0);
        self.b.ins().uextend(types::I64, count)
    }

    fn count_odd_row(
        &mut self,
        pairs: Value,
        vectors: Value,
        planes: CornerPlanes,
        sum: Value,
    ) -> Value {
        let odd = self.b.ins().band_imm(pairs, 1);
        let tail = self.b.create_block();
        let end = self.b.create_block();
        let result = self.b.append_block_param(end, types::I64);
        self.b.ins().brif(odd, tail, &[], end, &[sum.into()]);
        self.b.switch_to_block(tail);
        let offset = self.b.ins().ishl_imm(vectors, 4);
        let squares = self.square_bits(types::I64, offset, planes);
        let count = self.b.ins().popcnt(squares);
        let total = self.b.ins().iadd(sum, count);
        self.b.ins().jump(end, &[total.into()]);
        self.b.switch_to_block(end);
        result
    }

    fn count_planes(
        &mut self,
        grid: &Planes,
        side: Value,
        word: Value,
        left_planes: Value,
        alignment: Alignment,
    ) -> Value {
        let pairs = self.b.ins().isub(grid.height, side);
        let vertical = self.b.ins().ishl_imm(side, 3);
        let across = self.b.ins().imul(word, grid.stride);
        let zero = self.arg(Arg::Literal(0));
        self.sum_for(left_planes, zero, |this, plane, sum| {
            let offset = this.b.ins().imul(plane, grid.stride);
            let upper = this.b.ins().iadd(grid.base, offset);
            let lower = this.b.ins().iadd(upper, vertical);
            let left = RowPair { upper, lower };
            let right = if matches!(alignment, Alignment::InWord(_)) {
                None
            } else {
                Some(RowPair {
                    upper: this.b.ins().iadd(upper, across),
                    lower: this.b.ins().iadd(lower, across),
                })
            };
            let bits = match alignment {
                Alignment::WholeWord => None,
                Alignment::InWord(shift) | Alignment::AcrossWords(shift) => Some(shift),
            };
            let value = this.count_plane(grid.stride, pairs, left, right, bits);
            this.b.ins().iadd(sum, value)
        })
    }

    fn wide_side(&mut self, grid: &Planes, side: Value) -> Value {
        let word = self.b.ins().ushr_imm(side, 6);
        let bits = self.b.ins().band_imm(side, 63);
        // Only starting columns that also have room for the right corner.
        let eligible = self.b.ins().isub(grid.width, side);
        let left_planes = self.b.ins().iadd_imm(eligible, 63);
        let left_planes = self.b.ins().ushr_imm(left_planes, 6);
        let aligned = self.b.ins().icmp_imm(IntCC::Equal, bits, 0);
        let whole = self.b.create_block();
        let shifted = self.b.create_block();
        let near = self.b.create_block();
        let far = self.b.create_block();
        let end = self.b.create_block();
        let sum = self.b.append_block_param(end, types::I64);
        self.b.ins().brif(aligned, whole, &[], shifted, &[]);
        self.b.switch_to_block(shifted);
        let within_word = self.b.ins().icmp_imm(IntCC::Equal, word, 0);
        self.b.ins().brif(within_word, near, &[], far, &[]);
        for (block, alignment) in [
            (whole, Alignment::WholeWord),
            (near, Alignment::InWord(bits)),
            (far, Alignment::AcrossWords(bits)),
        ] {
            self.b.switch_to_block(block);
            let total = self.count_planes(grid, side, word, left_planes, alignment);
            self.b.ins().jump(end, &[total.into()]);
        }
        self.b.switch_to_block(end);
        sum
    }

    fn shift_batch(&mut self, kind: Type, count: Value, inputs: [Value; 3], unroll: i32) {
        let work = self.b.create_block();
        let end = self.b.create_block();
        let remaining = self.b.append_block_param(work, types::I64);
        let cursors = inputs.map(|_| self.b.append_block_param(work, types::I64));
        let [input, following, output] = cursors;
        self.b.ins().brif(
            count,
            work,
            &[
                count.into(),
                inputs[0].into(),
                inputs[1].into(),
                inputs[2].into(),
            ],
            end,
            &[],
        );
        self.b.switch_to_block(work);
        let flags = MemFlags::new().with_notrap();
        let bytes = kind.bytes() as i32;
        for item in 0..unroll {
            let offset = item * bytes;
            let lo = self.b.ins().load(kind, flags, input, offset);
            let hi = self.b.ins().load(kind, flags, following, offset);
            let lo = self.b.ins().ushr_imm(lo, 1);
            let hi = self.b.ins().ishl_imm(hi, 63);
            let shifted = self.b.ins().bor(lo, hi);
            self.b.ins().store(flags, shifted, output, offset);
        }
        let next = self.b.ins().iadd_imm(remaining, -1);
        let [input, following, output] =
            cursors.map(|addr| self.b.ins().iadd_imm(addr, i64::from(bytes * unroll)));
        self.b.ins().brif(
            next,
            work,
            &[next.into(), input.into(), following.into(), output.into()],
            end,
            &[],
        );
        self.b.switch_to_block(end);
    }

    fn shift_planes(&mut self, input: Value, stride: Value, into: Value, words: Value) {
        // Advance the alignment by one bit. A following plane always lies
        // ahead of this forward scan, including when input and output coincide.
        let next = self.b.ins().iadd(input, stride);
        if !cfg!(target_arch = "aarch64") {
            self.shift_batch(types::I64, words, [input, next, into], 1);
            return;
        }

        let groups = self.b.ins().ushr_imm(words, 3);
        self.shift_batch(types::I64X2, groups, [input, next, into], 4);
        let bytes = self.b.ins().ishl_imm(groups, 6);
        let addresses = [input, next, into].map(|addr| self.b.ins().iadd(addr, bytes));
        let tail = self.b.ins().band_imm(words, 7);
        let vectors = self.b.ins().ushr_imm(tail, 1);
        self.shift_batch(types::I64X2, vectors, addresses, 1);
        let bytes = self.b.ins().ishl_imm(vectors, 4);
        let addresses = addresses.map(|addr| self.b.ins().iadd(addr, bytes));
        let last = self.b.ins().band_imm(tail, 1);
        self.shift_batch(types::I64, last, addresses, 1);
    }

    fn sum_aligned_sides(
        &mut self,
        grid: &Planes,
        plane_bases: [Value; 2],
        first: Value,
        pad: Value,
        sides: Value,
        total: Value,
    ) -> Value {
        let zero = self.arg(Arg::Literal(0));
        let n = self.b.ins().isub(sides, first);
        let n = self.b.ins().ushr_imm(n, 6);
        let n = self.b.ins().iadd_imm(n, 1);
        self.sum_for(n, total, |this, chunk, total| {
            let distance = this.b.ins().ishl_imm(chunk, 6);
            let side = this.b.ins().iadd(first, distance);
            let eligible = this.b.ins().isub(grid.width, side);
            let eligible = this.b.ins().iadd(eligible, pad);
            let planes = this.b.ins().iadd_imm(eligible, 63);
            let planes = this.b.ins().ushr_imm(planes, 6);
            let pairs = this.b.ins().isub(grid.height, side);
            let vertical = this.b.ins().ishl_imm(side, 3);
            let word_shift = this.b.ins().ushr_imm(side, 6);
            let shift_bytes = this.b.ins().imul(word_shift, grid.stride);
            let shifted = this.b.ins().iadd(plane_bases[1], shift_bytes);
            let matches = this.sum_for(planes, zero, |this, plane, sum| {
                let offset = this.b.ins().imul(plane, grid.stride);
                let left = this.b.ins().iadd(plane_bases[0], offset);
                let right = this.b.ins().iadd(shifted, offset);
                let left = RowPair {
                    upper: left,
                    lower: this.b.ins().iadd(left, vertical),
                };
                let right = RowPair {
                    upper: right,
                    lower: this.b.ins().iadd(right, vertical),
                };
                let found = this.count_plane(grid.stride, pairs, left, Some(right), None);
                this.b.ins().iadd(sum, found)
            });
            let (total, overflow) = this.b.ins().uadd_overflow(total, matches);
            this.reject(overflow, this.overflow);
            total
        })
    }

    fn count_aligned_sides(&mut self, grid: &Planes, sides: Value) -> Result<Value> {
        let plane_count = self.b.ins().iadd_imm(grid.width, 63);
        let plane_count = self.b.ins().ushr_imm(plane_count, 6);
        let plane_count = self.b.ins().iadd_imm(plane_count, 1);
        let words = self.b.ins().imul(plane_count, grid.height);
        // Keep the trailing guard plane zero. The leading guard receives
        // the first few bits as they shift out of the first input plane.
        let capacity = self.b.ins().iadd(words, grid.height);
        let handle = self.handle(Helper::Zeroed, &[capacity])?;
        let buffer = self.pointer(Helper::DataMut, handle, capacity)?;
        let origin = self.b.ins().isub(grid.base, grid.stride);
        let shifted_base = self.b.ins().iadd(buffer, grid.stride);
        let word_size = self.arg(Arg::Literal(64));
        let residues = self.arg(Arg::Literal(33));
        let zero = self.arg(Arg::Literal(0));
        Ok(self.sum_for(residues, zero, |this, bits, total| {
            let original = this.b.create_block();
            let shifted = this.b.create_block();
            let next = this.b.create_block();
            let prior = this.b.append_block_param(next, types::I64);
            let unshifted = this.b.ins().icmp_imm(IntCC::Equal, bits, 0);
            this.b.ins().brif(unshifted, original, &[], shifted, &[]);
            this.b.switch_to_block(original);
            let exact =
                this.sum_aligned_sides(grid, [grid.base, grid.base], word_size, zero, sides, total);
            this.b.ins().jump(next, &[exact.into()]);

            this.b.switch_to_block(shifted);
            let first_shift = this.b.ins().icmp_imm(IntCC::Equal, bits, 1);
            let input = this.b.ins().select(first_shift, origin, buffer);
            this.shift_planes(input, grid.stride, buffer, words);
            let direct =
                this.sum_aligned_sides(grid, [grid.base, shifted_base], bits, zero, sides, total);
            // Shift the left planes for the complementary residue 64 - bits.
            // The leading plane accounts for columns moved below zero.
            let mirrored = this.b.create_block();
            let half_word = this.b.ins().icmp_imm(IntCC::Equal, bits, 32);
            this.b
                .ins()
                .brif(half_word, next, &[direct.into()], mirrored, &[]);
            this.b.switch_to_block(mirrored);
            let complement = this.b.ins().isub(word_size, bits);
            let both = this.sum_aligned_sides(
                grid,
                [buffer, grid.base],
                complement,
                complement,
                sides,
                direct,
            );
            this.b.ins().jump(next, &[both.into()]);
            this.b.switch_to_block(next);
            prior
        }))
    }

    fn narrow_side(&mut self, grid: &Planes, side: Value) -> Value {
        let pairs = self.b.ins().isub(grid.height, side);
        let distance = self.b.ins().ishl_imm(side, 3);
        let bottom = self.b.ins().iadd(grid.base, distance);
        let zero = self.arg(Arg::Literal(0));
        self.sum_for(pairs, zero, |this, row, total| {
            let offset = this.b.ins().ishl_imm(row, 3);
            let pair = RowPair {
                upper: grid.base,
                lower: bottom,
            };
            let shared = this.intersection(types::I64, pair, offset);
            let right = this.b.ins().ushr(shared, side);
            let squares = this.b.ins().band(shared, right);
            let count = this.b.ins().popcnt(squares);
            this.b.ins().iadd(total, count)
        })
    }

    pub(super) fn pack_rows(&mut self, text: Arg, needle: u8, helper: Helper) -> Result<Value> {
        // Small grids can use the entry's own scratch space. Larger packed
        // grids are owned by the context for the duration of the call.
        let capacity: u32 = if helper == Helper::PackShiftedRows {
            256
        } else {
            32
        };
        let slot = self.b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            capacity * 8,
            3,
        ));
        let scratch = self.b.ins().stack_addr(types::I64, slot, 0);
        let capacity = self.arg(Arg::Literal(u64::from(capacity)));
        let text = self.arg(text);
        let needle = self.arg(Arg::Literal(u64::from(needle)));
        self.handle(helper, &[text, needle, scratch, capacity])
    }

    pub(super) fn rotated_square_count(&mut self, grid: Arg) -> Value {
        self.count_rotations(grid)
    }

    fn direct_aligned_count(&mut self, grid: &Planes, sides: Value) -> Value {
        let zero = self.arg(Arg::Literal(0));
        let single = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, grid.width, 64);
        let narrow = self.b.create_block();
        let wide = self.b.create_block();
        let end = self.b.create_block();
        let answer = self.b.append_block_param(end, types::I64);
        self.b.ins().brif(single, narrow, &[], wide, &[]);
        for (block, single) in [(narrow, true), (wide, false)] {
            self.b.switch_to_block(block);
            let count = self.sum_for(sides, zero, |this, i, total| {
                let side = this.b.ins().iadd_imm(i, 1);
                let matches = if single {
                    this.narrow_side(grid, side)
                } else {
                    this.wide_side(grid, side)
                };
                // The portable index bounds prove the subtotal for one side
                // is smaller than u64::MAX, regardless of grid density.
                let (total, overflow) = this.b.ins().uadd_overflow(total, matches);
                this.reject(overflow, this.overflow);
                total
            });
            self.b.ins().jump(end, &[count.into()]);
        }
        self.b.switch_to_block(end);
        answer
    }

    fn aligned_sides(&mut self, grid: &Planes) -> Value {
        let extent = self.minimum(grid.height, grid.width);
        let zero = self.arg(Arg::Literal(0));
        let one = self.arg(Arg::Literal(1));
        let (sides, underflow) = self.b.ins().usub_overflow(extent, one);
        self.b.ins().select(underflow, zero, sides)
    }

    pub(super) fn aligned_packed_count(&mut self, data: Arg) -> Value {
        let pointer = self.arg(data);
        let height = self.b.ins().load(types::I64, MemFlags::trusted(), pointer, 0);
        let width = self.b.ins().load(types::I64, MemFlags::trusted(), pointer, 8);
        let base = self.b.ins().iadd_imm(pointer, 16);
        let stride = self.b.ins().ishl_imm(height, 3);
        let grid = Planes {
            base,
            height,
            width,
            stride,
        };
        let sides = self.aligned_sides(&grid);
        self.direct_aligned_count(&grid, sides)
    }

    pub(super) fn square_count(&mut self, text: Arg, needle: u8) -> Result<Value> {
        let data = self.pack_rows(text, needle, Helper::PackRows)?;
        let height = self.b.ins().load(types::I64, MemFlags::trusted(), data, 0);
        let width = self.b.ins().load(types::I64, MemFlags::trusted(), data, 8);
        let origin = self.b.ins().iadd_imm(data, 16);
        let stride = self.b.ins().ishl_imm(height, 3);
        let base = self.b.ins().iadd(origin, stride);
        let grid = Planes {
            base,
            height,
            width,
            stride,
        };
        let sides = self.aligned_sides(&grid);
        let end = self.b.create_block();
        let answer = self.b.append_block_param(end, types::I64);
        let from_direct = self.b.create_block();
        let bulk = self.b.create_block();
        // At least four uses of each alignment amortize the shift pass.
        let reuse = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, sides, 256);
        self.b.ins().brif(reuse, bulk, &[], from_direct, &[]);
        self.b.switch_to_block(bulk);
        let count = self.count_aligned_sides(&grid, sides)?;
        self.b.ins().jump(end, &[count.into()]);
        self.b.switch_to_block(from_direct);
        let count = self.direct_aligned_count(&grid, sides);
        self.b.ins().jump(end, &[count.into()]);
        self.b.switch_to_block(end);
        Ok(answer)
    }
}
