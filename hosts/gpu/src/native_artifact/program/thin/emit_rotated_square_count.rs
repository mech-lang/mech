//! In a bounding box of span s, put d = dy and e = dx, so s = d + e.
//! The clockwise corners relative to its upper-left are (row, column)
//! (0,d), (d,s), (e,0), and (s,e). Each alignment is computed once.
use super::{Arg, Body, CornerPlanes, Planes, RowPair};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};

#[derive(Clone, Copy, PartialEq)]
enum Traversal {
    Angles,
    Planes,
    CheckedPlanes,
}

impl<M: cranelift_module::Module> Body<'_, '_, M> {
    fn aligned_column(&mut self, grid: &Planes, stride: Value, columns: Value) -> Value {
        let words = self.b.ins().ushr_imm(columns, 6);
        let alignment = self.b.ins().band_imm(columns, 63);
        let word = self.b.ins().imul(words, grid.stride);
        let shifted = self.b.ins().imul(alignment, stride);
        let base = self.b.ins().iadd(grid.base, shifted);
        self.b.ins().iadd(base, word)
    }

    fn lookup_column(&mut self, table: Value, columns: Value) -> Value {
        let offset = self.b.ins().ishl_imm(columns, 3);
        let address = self.b.ins().iadd(table, offset);
        self.b
            .ins()
            .load(types::I64, MemFlags::trusted(), address, 0)
    }

    fn rotation_bases(
        &mut self,
        grid: &Planes,
        table: Value,
        span: Value,
        down: Value,
        right_side: Value,
    ) -> [Value; 4] {
        let across = self.b.ins().isub(span, down);
        let a = self.lookup_column(table, down);
        let down_bytes = self.b.ins().ishl_imm(down, 3);
        let b = self.b.ins().iadd(right_side, down_bytes);
        let across_bytes = self.b.ins().ishl_imm(across, 3);
        let c = self.b.ins().iadd(grid.base, across_bytes);
        let bottom = self.b.ins().ishl_imm(span, 3);
        let d = self.lookup_column(table, across);
        let d = self.b.ins().iadd(d, bottom);
        [a, b, c, d]
    }

    fn rotated_plane(
        &mut self,
        grid: &Planes,
        pairs: Value,
        bases: [Value; 4],
        offset: Value,
        traversal: Traversal,
    ) -> Value {
        let [a, b, c, d] = bases.map(|base| self.b.ins().iadd(base, offset));
        let first = RowPair { upper: a, lower: b };
        let second = RowPair { upper: c, lower: d };
        if cfg!(target_arch = "aarch64") && traversal != Traversal::CheckedPlanes {
            // At most 4096 rows means one SIMD batch fits in the narrow
            // population accumulators. It needs no outer batch loop.
            let planes = CornerPlanes {
                left: first,
                right: Some(second),
                carry: None,
            };
            let vectors = self.b.ins().ushr_imm(pairs, 1);
            let zero = self.arg(Arg::Literal(0));
            let packed = self.count_vector_batch(vectors, zero, planes);
            let sum = self.horizontal_populations(packed);
            self.count_odd_row(pairs, vectors, planes, sum)
        } else {
            self.count_plane(grid.stride, pairs, first, Some(second), None)
        }
    }

    fn add_squares(&mut self, total: Value, count: Value, traversal: Traversal) -> Value {
        if traversal != Traversal::CheckedPlanes {
            return self.b.ins().iadd(total, count);
        }
        let (total, overflow) = self.b.ins().uadd_overflow(total, count);
        self.reject(overflow, self.overflow);
        total
    }

    fn count_rotated_span(
        &mut self,
        grid: &Planes,
        table: Value,
        span: Value,
        total: Value,
        traversal: Traversal,
    ) -> Value {
        let pairs = self.b.ins().isub(grid.height, span);
        let valid = self.b.ins().isub(grid.width, span);
        let planes = self.b.ins().iadd_imm(valid, 63);
        let planes = self.b.ins().ushr_imm(planes, 6);
        let right_side = self.lookup_column(table, span);

        if traversal != Traversal::Angles {
            let word_bits = self.arg(Arg::Literal(64));
            let residues = self.minimum(span, word_bits);
            // Angles separated by 64 use the same two alignment buffers at
            // different plane offsets. Keep those buffers hot as the plane
            // advances instead of walking all 64 alignments for each plane.
            return self.sum_for(residues, total, |this, residue, total| {
                let last = this.b.ins().iadd_imm(span, -1);
                let remaining = this.b.ins().isub(last, residue);
                let angles = this.b.ins().ushr_imm(remaining, 6);
                let angles = this.b.ins().iadd_imm(angles, 1);
                this.sum_for(planes, total, |this, plane, total| {
                    let offset = this.b.ins().imul(plane, grid.stride);
                    this.sum_for(angles, total, |this, angle, total| {
                        let displacement = this.b.ins().ishl_imm(angle, 6);
                        let down = this.b.ins().iadd(residue, displacement);
                        let bases = this.rotation_bases(grid, table, span, down, right_side);
                        let count = this.rotated_plane(grid, pairs, bases, offset, traversal);
                        this.add_squares(total, count, traversal)
                    })
                })
            });
        }

        let zero = self.arg(Arg::Literal(0));
        self.sum_for(span, total, |this, down, total| {
            let bases = this.rotation_bases(grid, table, span, down, right_side);
            let count = this.sum_for(planes, zero, |this, plane, sum| {
                let offset = this.b.ins().imul(plane, grid.stride);
                let squares = this.rotated_plane(grid, pairs, bases, offset, traversal);
                this.b.ins().iadd(sum, squares)
            });
            // At most width * height positions per direction. The original
            // positional bounds make that subtotal fit in a word.
            this.add_squares(total, count, traversal)
        })
    }

    fn count_short_grid(&mut self, grid: &Planes, extent: Value) -> Value {
        let zero = self.arg(Arg::Literal(0));
        let spans = self.b.ins().iadd_imm(extent, -1);
        self.sum_for(spans, zero, |this, i, total| {
            let span = this.b.ins().iadd_imm(i, 1);
            let pairs = this.b.ins().isub(grid.height, span);
            let bottom = this.b.ins().ishl_imm(span, 3);
            this.sum_for(span, total, |this, down, total| {
                let across = this.b.ins().isub(span, down);
                let right = this.b.ins().ishl_imm(down, 3);
                let left = this.b.ins().ishl_imm(across, 3);
                this.sum_for(pairs, total, |this, row, total| {
                    let offset = this.b.ins().ishl_imm(row, 3);
                    let top = this.b.ins().iadd(grid.base, offset);
                    let read = |this: &mut Self, row| {
                        this.b.ins().load(types::I64, MemFlags::trusted(), row, 0)
                    };
                    let b = this.b.ins().iadd(top, right);
                    let c = this.b.ins().iadd(top, left);
                    let d = this.b.ins().iadd(top, bottom);
                    let a = read(this, top);
                    let b = read(this, b);
                    let c = read(this, c);
                    let d = read(this, d);
                    let a = this.b.ins().ushr(a, down);
                    let b = this.b.ins().ushr(b, span);
                    let d = this.b.ins().ushr(d, across);
                    let top_corners = this.b.ins().band(a, b);
                    let bottom_corners = this.b.ins().band(c, d);
                    let all = this.b.ins().band(top_corners, bottom_corners);
                    let count = this.b.ins().popcnt(all);
                    // A single word and at most 16 rows bound the entire sum.
                    this.b.ins().iadd(total, count)
                })
            })
        })
    }

    pub(super) fn count_rotations(&mut self, grid: Arg) -> Value {
        let data = self.arg(grid);
        let height = self.b.ins().load(types::I64, MemFlags::trusted(), data, 0);
        let width = self.b.ins().load(types::I64, MemFlags::trusted(), data, 8);
        let base = self.b.ins().iadd_imm(data, 16);
        let stride = self.b.ins().ishl_imm(height, 3);
        let extent = self.minimum(height, width);
        let zero = self.arg(Arg::Literal(0));
        let empty = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, extent, 2);
        let count = self.b.create_block();
        let done = self.b.create_block();
        let result = self.b.append_block_param(done, types::I64);
        self.b.ins().brif(empty, done, &[zero.into()], count, &[]);
        self.b.switch_to_block(count);

        let grid = Planes {
            base,
            height,
            width,
            stride,
        };
        // Short rows can be shifted directly with less setup than building
        // every alignment. Keep the batched word kernel for larger grids.
        let single = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, width, 64);
        let short = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, height, 16);
        let small = self.b.ins().band(single, short);
        let direct = self.b.create_block();
        let aligned = self.b.create_block();
        self.b.ins().brif(small, direct, &[], aligned, &[]);
        self.b.switch_to_block(direct);
        let answer = self.count_short_grid(&grid, extent);
        self.b.ins().jump(done, &[answer.into()]);
        self.b.switch_to_block(aligned);
        let planes = self.b.ins().iadd_imm(width, 63);
        let planes = self.b.ins().ushr_imm(planes, 6);
        let words = self.b.ins().imul(planes, height);
        let padded = self.b.ins().iadd(words, height);
        let alignment_stride = self.b.ins().ishl_imm(padded, 3);
        let sixty_four = self.arg(Arg::Literal(64));
        let alignments = self.minimum(extent, sixty_four);
        let remaining = self.b.ins().iadd_imm(alignments, -1);
        self.sum_for(remaining, zero, |this, i, unit| {
            let offset = this.b.ins().imul(i, alignment_stride);
            let previous = this.b.ins().iadd(base, offset);
            let current = this.b.ins().iadd(previous, alignment_stride);
            this.shift_planes(previous, stride, current, words);
            unit
        });

        // An offset is reused across every row/column pairing for this grid.
        let shifted_bytes = self.b.ins().imul(alignments, alignment_stride);
        let table = self.b.ins().iadd(base, shifted_bytes);
        self.sum_for(extent, zero, |this, columns, unit| {
            let aligned = this.aligned_column(&grid, alignment_stride, columns);
            let offset = this.b.ins().ishl_imm(columns, 3);
            let address = this.b.ins().iadd(table, offset);
            this.b.ins().store(MemFlags::trusted(), aligned, address, 0);
            unit
        });

        let spans = self.b.ins().iadd_imm(extent, -1);
        let tall_planes = self.b.create_block();
        let bounded = self.b.create_block();
        let plane_first = self.b.create_block();
        let angle_first = self.b.create_block();
        let tall = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThan, height, 4096);
        let cells = self.b.ins().imul(height, width);
        // Each square has a unique ordered pair of endpoints. The portable
        // index bounds make the area product exact, and below 2^32 cells
        // the square of that area fits in a U64.
        let large_count =
            self.b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThan, cells, i64::from(u32::MAX));
        let checked = self.b.ins().bor(tall, large_count);
        self.b.ins().brif(checked, tall_planes, &[], bounded, &[]);
        self.b.switch_to_block(bounded);
        // An intersection loads four bit masks. Reuse the fixed column
        // planes across angles once the four masks exceed a cache-sized tile.
        let large = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThan, words, 4096);
        self.b.ins().brif(large, plane_first, &[], angle_first, &[]);
        for (block, traversal) in [
            (plane_first, Traversal::Planes),
            (angle_first, Traversal::Angles),
            (tall_planes, Traversal::CheckedPlanes),
        ] {
            self.b.switch_to_block(block);
            let total = self.sum_for(spans, zero, |this, i, total| {
                let span = this.b.ins().iadd_imm(i, 1);
                this.count_rotated_span(&grid, table, span, total, traversal)
            });
            self.b.ins().jump(done, &[total.into()]);
        }
        self.b.switch_to_block(done);
        result
    }
}
