//! Ordered product epilogues keep each complete output rectangle private.
//! A small tile reuses left and right inputs across independent sums in SSA.
use super::super::numeric_dot_core::{self, Stream};
use super::chains::{indices, pairs_and_tail};
use super::{ProductCell, address};
use cranelift_codegen::ir::{BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

struct Product<'a> {
    left: Value,
    right: Value,
    output: Value,
    columns: Value,
    inner: Value,
    epilogue: &'a dyn ProductCell,
    packs: usize,
    combine_loads: bool,
    band: Option<TermBand>,
}

#[derive(Clone, Copy)]
struct TermBand {
    terms: Value,
    resume: Value,
    more: Value,
}

struct Rows<'a> {
    product: &'a Product<'a>,
    first: Value,
    start: Value,
    left: Value,
    height: usize,
}

impl Rows<'_> {
    /// Each earlier band has initialized the entire private destination.
    /// A first band starts at positive zero and never loads uninitialized
    /// memory. Preserve the register tile's pack-major accumulator order.
    fn resume(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        packs: usize,
        left: Stream,
        right: Stream,
        pitch: Value,
        band: TermBand,
    ) {
        let p = self.product;
        let flags = MemFlags::new();
        let kind = if right.vector {
            types::F64X2
        } else {
            types::F64
        };
        let mut positions = Vec::with_capacity(packs * self.height);
        for pack in 0..packs {
            let cell = b.ins().iadd_imm(column, 2 * pack as i64);
            let mut index = b.ins().iadd(self.start, cell);
            for _ in 0..self.height {
                positions.push(index);
                index = b.ins().iadd(index, p.columns);
            }
        }
        let restore = b.create_block();
        let ready = b.create_block();
        for _ in &positions {
            b.append_block_param(ready, kind);
        }
        let zero = b.ins().f64const(0.0);
        let initial = if right.vector {
            b.ins().splat(kind, zero)
        } else {
            zero
        };
        b.ins().brif(
            band.resume,
            restore,
            &[],
            ready,
            &vec![initial.into(); positions.len()],
        );
        b.switch_to_block(restore);
        let saved: Vec<BlockArg> = positions
            .iter()
            .map(|&index| {
                let ptr = address(b, p.output, index);
                b.ins().load(kind, flags, ptr, 0).into()
            })
            .collect();
        b.ins().jump(ready, &saved);
        b.switch_to_block(ready);
        let seed = b.block_params(ready).to_vec();
        let sums = numeric_dot_core::emit_register_tile_from(
            b,
            left,
            pitch,
            self.height,
            right,
            band.terms,
            &seed,
            false,
        );
        let save = b.create_block();
        let finish = b.create_block();
        let done = b.create_block();
        b.ins().brif(band.more, save, &[], finish, &[]);
        b.switch_to_block(save);
        for (&index, &sum) in positions.iter().zip(&sums) {
            let ptr = address(b, p.output, index);
            b.ins().store(flags, sum, ptr, 0);
        }
        b.ins().jump(done, &[]);
        b.switch_to_block(finish);
        self.store(b, column, right.vector, &sums);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }

    fn tile(&self, b: &mut FunctionBuilder<'_>, column: Value, vector: bool, packs: usize) {
        let p = self.product;
        let row_pitch = b.ins().imul_imm(p.inner, 8);
        let left = Stream {
            pointer: self.left,
            step: b.ins().iconst(types::I64, 8),
            vector: false,
        };
        let right = Stream {
            pointer: address(b, p.right, column),
            step: b.ins().imul_imm(p.columns, 8),
            vector,
        };
        if let Some(band) = p.band {
            self.resume(b, column, packs, left, right, row_pitch, band);
            return;
        }
        let sums = numeric_dot_core::emit_register_tile(
            b,
            left,
            row_pitch,
            self.height,
            right,
            packs,
            p.inner,
            p.combine_loads,
        );
        self.store(b, column, vector, &sums);
    }

    fn store(&self, b: &mut FunctionBuilder<'_>, column: Value, vector: bool, sums: &[Value]) {
        let p = self.product;
        for (pack, sums) in sums.chunks_exact(self.height).enumerate() {
            let cell = b.ins().iadd_imm(column, 2 * pack as i64);
            let mut index = b.ins().iadd(self.start, cell);
            for (offset, &sum) in sums.iter().enumerate() {
                let row = b.ins().iadd_imm(self.first, offset as i64);
                let value = p.epilogue.apply(b, sum, row, cell, index, vector);
                let dest = address(b, p.output, index);
                b.ins().store(MemFlags::new(), value, dest, 0);
                index = b.ins().iadd(index, p.columns);
            }
        }
    }
}

impl Product<'_> {
    fn row_band(&self, b: &mut FunctionBuilder<'_>, first: Value, height: usize) {
        let start = b.ins().imul(first, self.columns);
        let left_start = b.ins().imul(first, self.inner);
        let rows = Rows {
            product: self,
            first,
            start,
            left: address(b, self.left, left_start),
            height,
        };
        let width = self.packs * 2;
        debug_assert!(width.is_power_of_two());
        let tiles = b
            .ins()
            .ushr_imm(self.columns, width.trailing_zeros() as i64);
        indices(b, tiles, |b, t| {
            let column = b.ins().imul_imm(t, width as i64);
            rows.tile(b, column, true, self.packs);
        });
        let full = b.ins().imul_imm(tiles, width as i64);
        let rest = b.ins().isub(self.columns, full);
        pairs_and_tail(b, rest, |b, offset, vector| {
            let column = b.ins().iadd(full, offset);
            rows.tile(b, column, vector, 1);
        });
    }
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    epilogue: &dyn ProductCell,
    packs: usize,
    combine_loads: bool,
    term_band: Option<u64>,
) {
    // The wide-path test proves nonzero columns before entry.
    let rows = b.ins().udiv(count, columns);
    let mut backedge = None;
    let (left, right, band) = if let Some(depth) = term_band {
        // Each band begins immediately after the previous term. The final
        // band can be short. An empty dot still reaches the epilogue once.
        let head = b.create_block();
        let done = b.create_block();
        let first = b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        let any = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
        b.ins().brif(any, head, &[zero.into()], done, &[]);
        b.switch_to_block(head);
        let limit = b.ins().iconst(types::I64, depth as i64);
        let remaining = b.ins().isub(inner, first);
        let terms = b.ins().umin(remaining, limit);
        let next = b.ins().iadd(first, terms);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, inner);
        let resume = b.ins().icmp_imm(IntCC::NotEqual, first, 0);
        backedge = Some((head, done, more, next));
        let skip = b.ins().imul(first, columns);
        (
            address(b, left, first),
            address(b, right, skip),
            Some(TermBand {
                terms,
                resume,
                more,
            }),
        )
    } else {
        (left, right, None)
    };
    let product = Product {
        left,
        right,
        output,
        columns,
        inner,
        epilogue,
        packs,
        combine_loads,
        band,
    };
    let quartets = b.ins().ushr_imm(rows, 2);
    indices(b, quartets, |b, quartet| {
        let first = b.ins().ishl_imm(quartet, 2);
        product.row_band(b, first, 4);
    });
    let full = b.ins().ishl_imm(quartets, 2);
    let remaining = b.ins().isub(rows, full);
    indices(b, remaining, |b, offset| {
        let first = b.ins().iadd(full, offset);
        product.row_band(b, first, 1);
    });
    if let Some((head, done, more, next)) = backedge {
        b.ins().brif(more, head, &[next.into()], done, &[]);
        b.switch_to_block(done);
    }
}
