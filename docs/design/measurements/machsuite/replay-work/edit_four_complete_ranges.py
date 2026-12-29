from pathlib import Path
p=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/span_cycle.rs').read_text()
mark='            emit_neighbor_ranges(b, self.comparison, [out, next, past], [data, stop]);'
assert p.count(mark)==1
p=p.replace(mark,'''            // With four complete disjoint ranges, all four exclusive
            // high cursors advance independently under one progress value.
            // AArch64 has room for the cursors and output bases. Do not
            // duplicate the copy paths if even the shortest eligible group
            // cannot fit. Shorter widths already select in registers.
            if cfg!(target_endian = "little") && self.maximum_width > 2 && self.last >= 4 * 2 * 3 {
                let four = b.create_block();
                let two = b.create_block();
                // The first pair fitted. Its end is at most last+1 and
                // double at most last, with last bounded by isize::MAX/8.
                let fourth = b.ins().iadd(after, double);
                let complete = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, fourth, final_start);
                b.ins().brif(complete, four, &[], two, &[]);
                b.switch_to_block(four);
                let (third_out, _, _, third_end) = mirror(b, after);
                let (fourth_out, fourth_in, _, end) = mirror(b, third_end);
                let limit = cell_pointer(b, scratch.data, end);
                emit_complete_ranges(
                    b,
                    self.comparison,
                    out,
                    [next, past, fourth_in, limit],
                    [data, stop, third_out, fourth_out],
                );
                let more = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, final_start);
                b.ins().brif(more, group, &[end.into()], done, &[end.into()]);
                b.switch_to_block(two);
            }
''' +mark)
p=p.replace('// Both ranges have the same positive length.', '// All ranges have the same positive length.')
Path('four-complete-ranges-src.rs').write_text(p)
p=p.replace('fn neighboring_selections_stay_inside_their_own_slices() {','''fn neighboring_selections_stay_inside_their_own_slices() {
    check_range_group::<2>();
}

#[test]
fn four_selections_stay_inside_their_own_slices() {
    check_range_group::<4>();
}

#[cfg(test)]
fn check_range_group<const N: usize>() {''')
a,p=p.split('fn check_range_group<const N: usize>() {')
p=p.replace('vec![AbiParam::new(types::I64); 5]', 'vec![AbiParam::new(types::I64); 3]')
p=p.replace('''    let [lo, next, end, out1, out2] = b.block_params(entry).try_into().unwrap();
    emit_neighbor_ranges(&mut b, IntCC::SignedLessThan, [lo, next, end], [out1, out2]);''','''    let [src, dst, bytes] = b.block_params(entry).try_into().unwrap();
    let mut high = src;
    let highs = std::array::from_fn(|_| {
        high = b.ins().iadd(high, bytes);
        high
    });
    let mut next = dst;
    let outputs = std::array::from_fn(|_| {
        let out = next;
        next = b.ins().iadd(next, bytes);
        out
    });
    emit_complete_ranges::<N>(&mut b, IntCC::SignedLessThan, src, highs, outputs);''')
p=p.replace('fn(*const i64, *const i64, *const i64, *mut i64, *mut i64)','fn(*const i64, *mut i64, usize)')
p=p.replace('len * 2 + 2','len * N + 2').replace('if i <= len {','if (i.saturating_sub(1) / len).is_multiple_of(2) {')
p=p.replace('for start in [1, 1 + len] {','for start in (1..=len * N).step_by(len) {')
p=p.replace('have two adjacent ranges','have N adjacent ranges').replace('Neither range is empty.', 'Each range is nonempty.')
p=p.replace('apply(src, src.add(len), src.add(2 * len), dst, dst.add(len));', 'apply(src, dst, len * 8);')
Path('four-complete-ranges-src.rs').write_text(a+'fn check_range_group<const N: usize>() {'+p)
