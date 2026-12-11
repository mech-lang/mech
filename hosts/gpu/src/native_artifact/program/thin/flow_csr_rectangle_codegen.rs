//! Certify a Cartesian product of two paths with generated primitive code.
use super::{CoordinateIndex, Flow, Result, Value, Words};
use cranelift_codegen::ir::{Block, InstBuilder, condcodes::IntCC};

impl Flow<'_, '_, '_> {
    fn rectangle_group(&mut self, groups: Words, slot: Value) -> [Value; 2] {
        let index = self.body.b.ins().iadd_imm(slot, -1);
        self.packed_group(groups.data, index)
    }

    fn rectangle_corner(&mut self, groups: Words, reject: Block) -> Value {
        let scan = self.graph_block(1);
        let inspect = self.graph_block(0);
        let advance = self.graph_block(0);
        let found = self.graph_block(0);
        let zero = self.iconst(0);
        self.graph_jump(scan, &[zero]);
        self.body.b.switch_to_block(scan);
        let [label] = self.graph_params(scan);
        let in_range = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, label, groups.len);
        self.body.b.ins().brif(in_range, inspect, &[], reject, &[]);
        self.body.b.switch_to_block(inspect);
        let group = self.packed_group(groups.data, label);
        let degree = self.packed_degree(group);
        let corner = self.body.b.ins().icmp_imm(IntCC::Equal, degree, 2);
        self.body.b.ins().brif(corner, found, &[], advance, &[]);
        self.body.b.switch_to_block(advance);
        let next = self.body.b.ins().iadd_imm(label, 1);
        self.graph_jump(scan, &[next]);
        self.body.b.switch_to_block(found);
        self.body.b.ins().iadd_imm(label, 1)
    }

    fn rectangle_side(
        &mut self,
        groups: Words,
        order: Value,
        corner: Value,
        reject: Block,
    ) -> Value {
        let zero = self.iconst(0);
        let one = self.iconst(1);
        let two = self.iconst(2);
        let group = self.rectangle_group(groups, corner);
        let first = self.packed_lane(group, 0);
        self.write_vertex(order, zero, corner, true);
        self.write_vertex(order, one, first, true);
        let scan = self.graph_block(3);
        let grow = self.graph_block(0);
        let done = self.graph_block(0);
        self.graph_jump(scan, &[two, corner, first]);
        self.body.b.switch_to_block(scan);
        let [width, previous, current] = self.graph_params(scan);
        let group = self.rectangle_group(groups, current);
        let degree = self.packed_degree(group);
        let corner = self.body.b.ins().icmp_imm(IntCC::Equal, degree, 2);
        self.body.b.ins().brif(corner, done, &[], grow, &[]);
        self.body.b.switch_to_block(grow);
        let edge = self.body.b.ins().icmp_imm(IntCC::Equal, degree, 3);
        let room = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, width, groups.len);
        let valid = self.body.b.ins().band(edge, room);
        self.graph_guard(valid, reject);

        let mut next = zero;
        for lane in 0..3 {
            // All three lanes are occupied after the degree check.
            let slot = self.packed_lane(group, lane);
            let neighbor = self.rectangle_group(groups, slot);
            let high = self.packed_lane(neighbor, 3);
            let boundary = self.body.b.ins().icmp_imm(IntCC::Equal, high, 0);
            let different = self.body.b.ins().icmp(IntCC::NotEqual, slot, previous);
            let candidate = self.body.b.ins().band(boundary, different);
            next = self.body.b.ins().select(candidate, slot, next);
        }
        let found = self.body.b.ins().icmp_imm(IntCC::NotEqual, next, 0);
        self.graph_guard(found, reject);
        self.write_vertex(order, width, next, true);
        let advanced = self.body.b.ins().iadd_imm(width, 1);
        self.graph_jump(scan, &[advanced, current, next]);
        self.body.b.switch_to_block(done);
        let wide_enough = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, width, 3);
        self.graph_guard(wide_enough, reject);
        width
    }

    fn validate_rectangle(&mut self, groups: Words, reject: Block) -> Result<[Value; 4]> {
        let corner = self.rectangle_corner(groups, reject);
        let rounded = self.body.b.ins().iadd_imm(groups.len, 1);
        let words = self.body.b.ins().ushr_imm(rounded, 1);
        let both = self.body.b.ins().ishl_imm(words, 1);
        let (_, order) = self.graph_alloc(both)?;
        let byte_offset = self.body.b.ins().ishl_imm(words, 3);
        let ranks = self.body.b.ins().iadd(order, byte_offset);
        let width = self.rectangle_side(groups, order, corner, reject);
        let row = self.graph_block(2);
        let complete = self.graph_block(0);
        let zero = self.iconst(0);
        self.graph_jump(row, &[zero, zero]);
        self.body.b.switch_to_block(row);
        let [begin, y] = self.graph_params(row);
        let end = self.body.b.ins().iadd(begin, width);
        let first = self.vertex_at(order, begin, true);
        let first_group = self.rectangle_group(groups, first);
        let first_degree = self.packed_degree(first_group);
        let has_above = self.body.b.ins().icmp_imm(IntCC::NotEqual, y, 0);
        let above = self
            .body
            .b
            .ins()
            .uextend(cranelift_codegen::ir::types::I64, has_above);
        let above_and_right = self.body.b.ins().iadd_imm(above, 1);
        let below = self.body.b.ins().isub(first_degree, above_and_right);
        let valid_degree = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, below, 1);
        let another = self.body.b.ins().icmp_imm(IntCC::Equal, below, 1);
        let next_end = self.body.b.ins().iadd(end, width);
        let room = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, next_end, groups.len);
        let fits = self.body.b.ins().bor_not(room, another);
        let valid = self.body.b.ins().band(valid_degree, fits);
        self.graph_guard(valid, reject);
        let vertical = self.body.b.ins().iadd(above, below);

        self.graph_scan(zero, width, [], |emitter, x, []| {
            let at = emitter.body.b.ins().iadd(begin, x);
            let slot = emitter.vertex_at(order, at, true);
            let label = emitter.body.b.ins().iadd_imm(slot, -1);
            let old = emitter.vertex_at(ranks, label, true);
            let fresh = emitter.body.b.ins().icmp_imm(IntCC::Equal, old, 0);
            emitter.graph_guard(fresh, reject);
            let ordinal = emitter.body.b.ins().iadd_imm(at, 1);
            emitter.write_vertex(ranks, label, ordinal, true);

            let group = emitter.packed_group(groups.data, label);
            let halves = emitter.body.b.ins().bxor(group[0], group[1]);
            let high = emitter.body.b.ins().ushr_imm(halves, 32);
            let xored = emitter.body.b.ins().bxor(halves, high);
            let xored = emitter.body.b.ins().band_imm(xored, u32::MAX as i64);

            // The preceding row proved the upward edge. The next column
            // checks its left edge, which also certifies our right edge.
            let [up] = emitter.graph_if(
                has_above,
                |emitter| {
                    let above = emitter.body.b.ins().isub(at, width);
                    Ok([emitter.vertex_at(order, above, true)])
                },
                |_| Ok([zero]),
            )?;
            let has_left = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, x, 0);
            let [left] = emitter.graph_if(
                has_left,
                |emitter| {
                    let index = emitter.body.b.ins().iadd_imm(at, -1);
                    let slot = emitter.vertex_at(order, index, true);
                    let joined = emitter.packed_has_neighbor(group, slot);
                    emitter.graph_guard(joined, reject);
                    Ok([slot])
                },
                |_| Ok([zero]),
            )?;
            let next_x = emitter.body.b.ins().iadd_imm(x, 1);
            let has_right = emitter
                .body
                .b
                .ins()
                .icmp(IntCC::UnsignedLessThan, next_x, width);
            let [right] = emitter.graph_if(
                has_right,
                |emitter| {
                    let index = emitter.body.b.ins().iadd_imm(at, 1);
                    Ok([emitter.vertex_at(order, index, true)])
                },
                |_| Ok([zero]),
            )?;

            let degree = emitter.packed_degree(group);
            let left_count = emitter
                .body
                .b
                .ins()
                .uextend(cranelift_codegen::ir::types::I64, has_left);
            let right_count = emitter
                .body
                .b
                .ins()
                .uextend(cranelift_codegen::ir::types::I64, has_right);
            let horizontal = emitter.body.b.ins().iadd(left_count, right_count);
            let expected = emitter.body.b.ins().iadd(vertical, horizontal);
            let exact = emitter.body.b.ins().icmp(IntCC::Equal, degree, expected);
            emitter.graph_guard(exact, reject);

            let down = emitter.body.b.ins().bxor(xored, up);
            let down = emitter.body.b.ins().bxor(down, left);
            let down = emitter.body.b.ins().bxor(down, right);
            emitter.graph_if(
                another,
                |emitter| {
                    let index = emitter.body.b.ins().iadd_imm(down, -1);
                    let valid =
                        emitter
                            .body
                            .b
                            .ins()
                            .icmp(IntCC::UnsignedLessThan, index, groups.len);
                    emitter.graph_guard(valid, reject);
                    let target = emitter.body.b.ins().iadd(end, x);
                    emitter.write_vertex(order, target, down, true);
                    Ok([])
                },
                |emitter| {
                    let closed = emitter.body.b.ins().icmp_imm(IntCC::Equal, down, 0);
                    emitter.graph_guard(closed, reject);
                    Ok([])
                },
            )
        })?;
        let height = self.body.b.ins().iadd_imm(y, 1);
        self.body
            .b
            .ins()
            .brif(another, row, &[end.into(), height.into()], complete, &[]);
        self.body.b.switch_to_block(complete);
        let tall_enough = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, height, 3);
        self.graph_guard(tall_enough, reject);
        Ok([width, height, order, ranks])
    }

    pub(super) fn compute_coordinates(&mut self, packed: Value) -> Result<CoordinateIndex> {
        let zero = self.iconst(0);
        let present = self.body.b.ins().icmp_imm(IntCC::NotEqual, packed, 0);
        let attempt = self.graph_block(0);
        let reject = self.graph_block(0);
        let done = self.graph_block(4);
        self.body.b.ins().brif(present, attempt, &[], reject, &[]);
        self.body.b.switch_to_block(attempt);
        let groups = self.packed_groups(packed)?;
        let index = self.validate_rectangle(groups, reject)?;
        self.graph_jump(done, &index);
        self.body.b.switch_to_block(reject);
        self.graph_jump(done, &[zero; 4]);
        self.body.b.switch_to_block(done);
        let [width, height, order, ranks] = self.graph_params(done);
        Ok(CoordinateIndex {
            width,
            height,
            order,
            ranks,
        })
    }

    fn rectangle_rank(
        &mut self,
        groups: Words,
        index: CoordinateIndex,
        label: Value,
    ) -> Result<Value> {
        let present = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, label, groups.len);
        let [rank] = self.graph_if(
            present,
            |emitter| Ok([emitter.vertex_at(index.ranks, label, true)]),
            |emitter| Ok([emitter.iconst(0)]),
        )?;
        Ok(rank)
    }

    fn grid_xy(&mut self, rank: Value, width: Value) -> [Value; 2] {
        let ordinal = self.body.b.ins().iadd_imm(rank, -1);
        let y = self.body.b.ins().udiv(ordinal, width);
        let row = self.body.b.ins().imul(y, width);
        let x = self.body.b.ins().isub(ordinal, row);
        [x, y]
    }

    fn step_distance(&mut self, a: Value, b: Value) -> Value {
        let smaller = self.body.b.ins().umin(a, b);
        let larger = self.body.b.ins().umax(a, b);
        self.body.b.ins().isub(larger, smaller)
    }

    pub(super) fn search_rectangle(
        &mut self,
        groups: Words,
        index: CoordinateIndex,
        seeds: Words,
        probes: Option<Words>,
        target: Value,
        reject: Block,
    ) -> Result<()> {
        let valid = self.body.b.ins().icmp_imm(IntCC::NotEqual, index.width, 0);
        self.graph_guard(valid, reject);
        let zero = self.iconst(0);
        if let Some(probes) = probes {
            let single = self.body.b.ins().icmp_imm(IntCC::Equal, seeds.len, 1);
            self.graph_guard(single, reject);
            let origin = self.native_word_at(seeds.data, zero);
            let rank = self.rectangle_rank(groups, index, origin)?;
            let inside = self.body.b.ins().icmp_imm(IntCC::NotEqual, rank, 0);
            self.graph_guard(inside, reject);
            let [x0, y0] = self.grid_xy(rank, index.width);

            let words = self.body.b.ins().ishl_imm(probes.len, 1);
            let output = self.graph_output(target, words)?;
            let [count] = self.graph_scan(zero, probes.len, [zero], |emitter, i, [count]| {
                let probe = emitter.native_word_at(probes.data, i);
                let rank = emitter.rectangle_rank(groups, index, probe)?;
                let inside = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, rank, 0);
                emitter.graph_if(
                    inside,
                    |emitter| {
                        let [x, y] = emitter.grid_xy(rank, index.width);
                        let dx = emitter.step_distance(x, x0);
                        let dy = emitter.step_distance(y, y0);
                        let distance = emitter.body.b.ins().iadd(dx, dy);
                        let value = emitter.body.b.ins().iadd_imm(count, 1);
                        emitter.graph_store(output, count, probe);
                        emitter.graph_store(output, value, distance);
                        Ok([emitter.body.b.ins().iadd_imm(count, 2)])
                    },
                    |_| Ok([count]),
                )
            })?;
            self.graph_truncate(target, count)?;
        } else {
            let square = self
                .body
                .b
                .ins()
                .icmp(IntCC::Equal, index.width, index.height);
            let odd_bit = self.body.b.ins().band_imm(index.width, 1);
            let odd = self.body.b.ins().icmp_imm(IntCC::NotEqual, odd_bit, 0);
            let one_center = self.body.b.ins().band(square, odd);
            self.graph_guard(one_center, reject);
            let doubled = self.body.b.ins().ishl_imm(index.width, 2);
            let boundary = self.body.b.ins().iadd_imm(doubled, -4);
            let right_count = self.body.b.ins().icmp(IntCC::Equal, seeds.len, boundary);
            self.graph_guard(right_count, reject);
            self.graph_scan(zero, seeds.len, [], |emitter, i, []| {
                let seed = emitter.native_word_at(seeds.data, i);
                let rank = emitter.rectangle_rank(groups, index, seed)?;
                let inside = emitter.body.b.ins().icmp_imm(IntCC::NotEqual, rank, 0);
                emitter.graph_guard(inside, reject);
                let group = emitter.packed_group(groups.data, seed);
                let high_lane = emitter.packed_lane(group, 3);
                let boundary = emitter.body.b.ins().icmp_imm(IntCC::Equal, high_lane, 0);
                emitter.graph_guard(boundary, reject);
                Ok([])
            })?;

            let area = self.body.b.ins().imul(index.width, index.height);
            let middle = self.body.b.ins().ushr_imm(area, 1);
            let center = self.vertex_at(index.order, middle, true);
            let center = self.body.b.ins().iadd_imm(center, -1);
            let one = self.iconst(1);
            let output = self.graph_output(target, one)?;
            self.graph_store(output, zero, center);
        }
        Ok(())
    }
}
