//! Direct finite publication of a proved row prefix reduction.
use super::{numeric_dot_core, numeric_map_dots::cells::ResultMasks};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::prepare::numeric_maps::dots::RowPrefix;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    proof: &RowPrefix,
    pointer: Value,
    pivot: Value,
    miss: Block,
) {
    let masks = ResultMasks::new(b);
    let ordinal = b.ins().iadd_imm(pivot, -1);
    let active = b.ins().icmp_imm(
        IntCC::UnsignedLessThan,
        ordinal,
        proof.rows.min(proof.columns) as i64,
    );
    let prepare = b.create_block();
    let done = b.create_block();
    b.ins().brif(active, prepare, &[], done, &[]);
    b.switch_to_block(prepare);
    let pitch = (proof.columns * 8) as i64;
    let row_offset = b.ins().imul_imm(ordinal, pitch);
    let row = b.ins().iadd(pointer, row_offset);
    let column_offset = b.ins().ishl_imm(ordinal, 3);
    let first = b.ins().iadd(pointer, column_offset);
    let columns = b.ins().irsub_imm(ordinal, proof.columns as i64);
    // Four vector sums and two paired loads fit the AArch64 register tile.
    // Shorter rows keep the two-pair tile and its existing remainder.
    let wide = cfg!(target_arch = "aarch64") && proof.columns >= 8;
    let groups = b.ins().ushr_imm(columns, if wide { 3 } else { 2 });
    let body = b.create_block();
    let current = b.append_block_param(body, types::I64);
    let remaining = b.append_block_param(body, types::I64);
    let tail = b.create_block();
    let next = b.append_block_param(tail, types::I64);
    b.ins().brif(
        groups,
        body,
        &[first.into(), groups.into()],
        tail,
        &[first.into()],
    );
    b.switch_to_block(body);

    let tile = |b: &mut FunctionBuilder<'_>, source: Value, packs: usize, vector: bool| {
        let pitch = b.ins().iconst(types::I64, pitch);
        let lane = b.ins().iconst(types::I64, 8);
        let left = numeric_dot_core::Stream {
            pointer: row,
            step: lane,
            vector: false,
        };
        let right = numeric_dot_core::Stream {
            pointer: source,
            step: pitch,
            vector,
        };
        let sums = if proof.term.is_ordered_product() {
            numeric_dot_core::emit_register_tile(
                b,
                left,
                pitch,
                1,
                right,
                packs,
                ordinal,
                cfg!(target_arch = "aarch64"),
            )
        } else {
            // Every lane is an independent column. Add one complete source
            // term at a time, starting from positive zero on an empty prefix.
            let kind = if vector { types::F64X2 } else { types::F64 };
            let loop_body = b.create_block();
            let exit = b.create_block();
            let x = b.append_block_param(loop_body, types::I64);
            let y = b.append_block_param(loop_body, types::I64);
            let count = b.append_block_param(loop_body, types::I64);
            let accum: Vec<_> = (0..packs)
                .map(|_| b.append_block_param(loop_body, kind))
                .collect();
            let results: Vec<_> = (0..packs)
                .map(|_| b.append_block_param(exit, kind))
                .collect();
            let zero = b.ins().f64const(0.0);
            let zero = if vector {
                b.ins().splat(kind, zero)
            } else {
                zero
            };
            let initial = vec![zero.into(); packs];
            let mut begin = vec![row.into(), source.into(), ordinal.into()];
            begin.extend_from_slice(&initial);
            b.ins().brif(ordinal, loop_body, &begin, exit, &initial);
            b.switch_to_block(loop_body);
            let shared = b.ins().load(types::F64, MemFlags::new(), x, 0);
            let shared = if vector {
                b.ins().splat(kind, shared)
            } else {
                shared
            };
            let totals: Vec<_> = accum
                .into_iter()
                .enumerate()
                .map(|(i, sum)| {
                    let other = b.ins().load(kind, MemFlags::new(), y, 16 * i as i32);
                    let term = proof
                        .term
                        .lower([shared, other], |op, a, c| f64_arithmetic(b, op, a, c));
                    f64_arithmetic(
                        b,
                        mech_engine::native_artifact::NativeScalarOp::F64Add,
                        sum,
                        term,
                    )
                    .into()
                })
                .collect();
            let x = b.ins().iadd_imm(x, 8);
            let y = b.ins().iadd(y, pitch);
            let count = b.ins().iadd_imm(count, -1);
            let mut next = vec![x.into(), y.into(), count.into()];
            next.extend_from_slice(&totals);
            b.ins().brif(count, loop_body, &next, exit, &totals);
            b.switch_to_block(exit);
            results
        };
        let out = b.ins().iadd(source, row_offset);
        let kind = if vector { types::F64X2 } else { types::F64 };
        for (i, sum) in sums.into_iter().enumerate() {
            let displacement = i as i32 * 16;
            let old = b.ins().load(kind, MemFlags::new(), out, displacement);
            let result = proof
                .epilogue
                .lower([old, sum], |op, a, c| f64_arithmetic(b, op, a, c));
            // Prefix reads and selected output cells are disjoint. Accumulate
            // failures through the entire private row, then reject before a
            // later source state can read it.
            masks.push(b, result, vector);
            b.ins().store(MemFlags::new(), result, out, displacement);
        }
    };
    tile(b, current, if wide { 4 } else { 2 }, true);
    let column = b.ins().iadd_imm(current, if wide { 64 } else { 32 });
    let remaining = b.ins().iadd_imm(remaining, -1);
    b.ins().brif(
        remaining,
        body,
        &[column.into(), remaining.into()],
        tail,
        &[column.into()],
    );

    b.switch_to_block(tail);
    let next = if wide {
        let group = b.create_block();
        let remainder = b.create_block();
        let current = b.append_block_param(remainder, types::I64);
        let four = b.ins().band_imm(columns, 4);
        b.ins().brif(four, group, &[], remainder, &[next.into()]);
        b.switch_to_block(group);
        tile(b, next, 2, true);
        let next = b.ins().iadd_imm(next, 32);
        b.ins().jump(remainder, &[next.into()]);
        b.switch_to_block(remainder);
        current
    } else {
        next
    };
    let pair = b.create_block();
    let odd = b.create_block();
    let last = b.append_block_param(odd, types::I64);
    let two = b.ins().band_imm(columns, 2);
    b.ins().brif(two, pair, &[], odd, &[next.into()]);
    b.switch_to_block(pair);
    tile(b, next, 1, true);
    let next = b.ins().iadd_imm(next, 16);
    b.ins().jump(odd, &[next.into()]);
    b.switch_to_block(odd);
    let single = b.create_block();
    let one = b.ins().band_imm(columns, 1);
    b.ins().brif(one, single, &[], done, &[]);
    b.switch_to_block(single);
    tile(b, last, 1, false);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    masks.validate(b, miss);
}
