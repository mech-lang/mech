//! Keep independent rows in SIMD lanes between two packed products.
//! The first product's column-major output is already the second
//! product's left packing. Each lane follows the original fold order.
use super::*;
use crate::batched::jit::{binary_arithmetic, comparison_code};
use mech_compute::{BinaryOperation as B, ComparisonOperation as C};

// Each score column occupies exactly two vectors of four independent rows.
const _: () = assert!(TILE == 8);

#[derive(Clone, Copy)]
enum Fold {
    Select(C),
    Sum,
}

impl Code<'_> {
    fn panel_fold(&mut self, panel: Value, depth: usize, fold: Fold) -> [Value; 2] {
        let zero = self.constant(0);
        let seed = self.f.ins().f32const(0.0);
        let seed = self.f.ins().splat(F32X4, seed);
        let [a, b] = if matches!(fold, Fold::Select(_)) {
            [self.load(F32X4, panel, 0), self.load(F32X4, panel, 16)]
        } else {
            [seed, seed]
        };
        let body = self.f.create_block();
        let done = self.f.create_block();
        let i = self.f.append_block_param(body, I64);
        let prev = [0, 1].map(|_| self.f.append_block_param(body, F32X4));
        self.f.ins().jump(body, &[zero.into(), a.into(), b.into()]);
        self.f.switch_to_block(body);
        let base = self.at(panel, i, TILE * 4);
        let [x, y] = [0, 1].map(|j| {
            let item = self.load(F32X4, base, 16 * j);
            let old = prev[j];
            if let Fold::Select(compare) = fold {
                // Select the actual operand bits, including ties and unordered
                // comparisons, exactly as in the scalar source predicate.
                let mask = self.f.ins().fcmp(comparison_code(compare), old, item);
                let yes = self.f.ins().bitcast(I32X4, MemFlags::new(), old);
                let no = self.f.ins().bitcast(I32X4, MemFlags::new(), item);
                let bits = self.f.ins().bitselect(mask, yes, no);
                self.f.ins().bitcast(F32X4, MemFlags::new(), bits)
            } else {
                self.f.ins().fadd(old, item)
            }
        });
        let next = self.offset(i, 1);
        let more = self
            .f
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, depth as i64);
        self.f
            .ins()
            .brif(more, body, &[next.into(), x.into(), y.into()], done, &[]);
        self.f.switch_to_block(done);
        [x, y]
    }
    fn panel_map(&mut self, panel: Value, depth: usize, scalars: [Value; 2], op: B) {
        self.repeat(depth, |c, i| {
            let base = c.at(panel, i, TILE * 4);
            for (j, scalar) in scalars.into_iter().enumerate() {
                let x = c.load(F32X4, base, 16 * j);
                let y = binary_arithmetic(&mut c.f, op, x, scalar).expect("proved row arithmetic");
                c.store(y, base, 16 * j);
            }
        })
    }
    pub(super) fn transform_panel(
        &mut self,
        p: &products::Products,
        plan: products::Panel,
        left: Value,
        right: Value,
        panel: Value,
    ) {
        self.repeat(p.depth / TILE, |c, j| {
            let source = c.at(right, j, 4 * TILE * p.inner);
            let dest = c.at(panel, j, 4 * TILE * TILE);
            c.call(&symbol(p.inner), &[left, source, dest]);
        });
        let selected = self.panel_fold(panel, p.depth, Fold::Select(plan.compare));
        self.panel_map(panel, p.depth, selected, plan.before);
        // The unary operation reads no row-specific scalar after the
        // preceding map. It can visit the whole contiguous panel in place
        // using the existing row entry and the same scalar libm function.
        let n = self.constant(p.depth * TILE);
        let unused = self.f.ins().f32const(0.0);
        self.call("mech_transform", &[panel, n, unused, panel]);
        let sums = self.panel_fold(panel, p.depth, Fold::Sum);
        self.panel_map(panel, p.depth, sums, plan.after);
    }
}
