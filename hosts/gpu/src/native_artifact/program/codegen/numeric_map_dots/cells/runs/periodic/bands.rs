//! Walk a band of complete rows through successive planes. Two alternating
//! banks store the youngest and next-oldest results. At plane z the old bank
//! contains the z-1 expression produced at z-2. Load that pair before
//! replacing it with the z+1 expression. Restart at each band boundary.
use super::*;
use cranelift_codegen::ir::{StackSlotData, StackSlotKind};

const MIN_ROWS: i64 = 4;

pub(in crate::native_artifact::program) struct Band<'a, T: ?Sized> {
    pub plan: &'a T,
    pub slots: Vec<[Value; 2]>,
    pub steady: bool,
}

pub(in crate::native_artifact::program) fn emit<T: ?Sized>(
    b: &mut FunctionBuilder<'_>,
    plan: Option<(&T, usize)>,
    n: Value,
    plane: Value,
    size: Value,
    window: Option<[Value; 4]>,
    mut emit_row: impl FnMut(&mut FunctionBuilder<'_>, Value, Value, Option<Band<'_, T>>),
) {
    let zero = b.ins().iconst(types::I64, 0);
    let [yb, ye, zb, ze] = window.unwrap_or([zero, plane, zero, size]);
    let done = b.create_block();
    let ordinary = b.create_block();
    if let Some((plan, slots)) = plan {
        let slots = slots as u32;
        assert!((1..=2).contains(&slots));
        let capacity = i64::from(SCRATCH_BYTES / (16 * slots));
        let start = b.create_block();
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, n, capacity / MIN_ROWS);
        b.ins().brif(fits, start, &[], ordinary, &[]);
        b.switch_to_block(start);
        let slot = b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            SCRATCH_BYTES,
            4,
        ));
        let scratch = b.ins().stack_addr(types::I64, slot, 0);
        let cells = b.ins().iconst(types::I64, capacity);
        let rows = b.ins().udiv(cells, n);
        let rows = b.ins().umin(rows, n);
        let span = b.ins().imul(rows, n);
        let pitch = b.ins().ishl_imm(span, 3);
        // Shorter bands have more halo traffic. Bound the depth in that
        // case to visit neighboring bands while the input is still hot.
        let shallow = b.ins().icmp_imm(IntCC::UnsignedLessThan, rows, 8);
        let small = b.ins().imul_imm(plane, 16);
        let depth = b.ins().select(shallow, small, size);
        let tiles = b.create_block();
        let tile = b.append_block_param(tiles, types::I64);
        let bands = b.create_block();
        let base = b.append_block_param(bands, types::I64);
        let planes = b.create_block();
        let z = b.append_block_param(planes, types::I64);
        let lines = b.create_block();
        let y = b.append_block_param(lines, types::I64);
        b.ins().jump(tiles, &[zb.into()]);
        b.switch_to_block(tiles);
        let end = b.ins().iadd(tile, depth);
        let end = b.ins().umin(end, ze);
        let two = b.ins().imul_imm(plane, 2);
        let ready = b.ins().iadd(tile, two);
        b.ins().jump(bands, &[yb.into()]);
        b.switch_to_block(bands);
        let until = b.ins().iadd(base, span);
        let until = b.ins().umin(until, ye);
        b.ins().jump(planes, &[tile.into()]);
        b.switch_to_block(planes);
        let level = b.ins().udiv(z, plane);
        let parity = b.ins().band_imm(level, 1);
        let even = b.ins().icmp_imm(IntCC::Equal, parity, 0);
        let primed = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, z, ready);
        b.ins().jump(lines, &[base.into()]);
        b.switch_to_block(lines);
        let offset = b.ins().isub(y, base);
        let offset = b.ins().ishl_imm(offset, 3);
        let mut address = b.ins().iadd(scratch, offset);
        let mut buffers = Vec::new();
        for _ in 0..slots {
            let next = b.ins().iadd(address, pitch);
            let old = b.ins().select(even, address, next);
            let recent = b.ins().select(even, next, address);
            buffers.push([old, recent]);
            address = b.ins().iadd(next, pitch);
        }
        let warm = b.create_block();
        let hot = b.create_block();
        let advance = b.create_block();
        b.ins().brif(primed, hot, &[], warm, &[]);
        for (block, steady) in [(warm, false), (hot, true)] {
            b.switch_to_block(block);
            emit_row(
                b,
                y,
                z,
                Some(Band {
                    plan,
                    slots: buffers.clone(),
                    steady,
                }),
            );
            b.ins().jump(advance, &[]);
        }
        b.switch_to_block(advance);
        let next_plane = b.create_block();
        let next_band = b.create_block();
        let next_tile = b.create_block();
        let row = b.ins().iadd(y, n);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, row, until);
        b.ins().brif(more, lines, &[row.into()], next_plane, &[]);
        b.switch_to_block(next_plane);
        let z = b.ins().iadd(z, plane);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, z, end);
        b.ins().brif(more, planes, &[z.into()], next_band, &[]);
        b.switch_to_block(next_band);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, until, ye);
        b.ins().brif(more, bands, &[until.into()], next_tile, &[]);
        b.switch_to_block(next_tile);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, end, ze);
        b.ins().brif(more, tiles, &[end.into()], done, &[]);
    } else {
        b.ins().jump(ordinary, &[]);
    }
    b.switch_to_block(ordinary);
    let rows = b.create_block();
    let y = b.append_block_param(rows, types::I64);
    let z = b.append_block_param(rows, types::I64);
    b.ins().jump(rows, &[yb.into(), zb.into()]);
    b.switch_to_block(rows);
    emit_row(b, y, z, None);
    let next = b.ins().iadd(y, n);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, ye);
    let advance = b.create_block();
    b.ins()
        .brif(more, rows, &[next.into(), z.into()], advance, &[]);
    b.switch_to_block(advance);
    let next = b.ins().iadd(z, plane);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, ze);
    b.ins()
        .brif(more, rows, &[yb.into(), next.into()], done, &[]);
    b.switch_to_block(done);
}
