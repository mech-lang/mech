//! A packed panel holds eight independent rows in two SIMD vectors.
//! A partial panel visits one scalar row at a time, without any padding.
//! Both forms walk the same sequence of maps and ordered folds.
use super::*;
use crate::batched::jit::{binary_arithmetic, comparison_code};
use cranelift_codegen::ir::BlockArg;
use products::{Products, Step};
use rows::Fold;

const _: () = assert!(TILE == 8);

impl Code<'_> {
    fn panel_fold<const N: usize>(
        &mut self,
        panel: Value,
        depth: usize,
        fold: Fold,
        ty: Type,
    ) -> [Value; N] {
        let width = ty.bytes() as usize;
        let zero = self.constant(0);
        let seed = self.f.ins().f32const(0.0);
        let seed = if ty == F32 {
            seed
        } else {
            self.f.ins().splat(ty, seed)
        };
        let init: [_; N] = std::array::from_fn(|j| match fold {
            Fold::Select(_) => self.load(ty, panel, width * j),
            Fold::Sum => seed,
        });
        let body = self.f.create_block();
        let done = self.f.create_block();
        let i = self.f.append_block_param(body, I64);
        let prev: [_; N] = std::array::from_fn(|_| self.f.append_block_param(body, ty));
        let mut args = vec![zero.into()];
        args.extend(init.map(BlockArg::from));
        self.f.ins().jump(body, &args);
        self.f.switch_to_block(body);
        let base = self.at(panel, i, N * width);
        let result: [_; N] = std::array::from_fn(|j| {
            let item = self.load(ty, base, width * j);
            let old = prev[j];
            if let Fold::Select(compare) = fold {
                // Preserve operand bits even for ties and unordered comparisons.
                let mask = self.f.ins().fcmp(comparison_code(compare), old, item);
                if ty == F32 {
                    return self.f.ins().select(mask, old, item);
                }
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
        args.clear();
        args.push(next.into());
        args.extend(result.map(BlockArg::from));
        self.f.ins().brif(more, body, &args, done, &[]);
        self.f.switch_to_block(done);
        result
    }

    pub(super) fn transform<const N: usize>(&mut self, p: &Products, panel: Value, ty: Type) {
        let width = ty.bytes() as usize;
        for step in &p.steps {
            match step {
                Step::Map(symbol) => {
                    // Independent maps can visit the entire contiguous panel.
                    let n = self.constant(p.depth * N * width / 4);
                    let unused = self.f.ins().f32const(0.0);
                    self.call(symbol, &[panel, n, unused, panel]);
                }
                Step::Broadcast(fold, op) => {
                    let scalars = self.panel_fold::<N>(panel, p.depth, *fold, ty);
                    self.repeat(p.depth, |c, i| {
                        let base = c.at(panel, i, N * width);
                        for (j, scalar) in scalars.into_iter().enumerate() {
                            let x = c.load(ty, base, width * j);
                            let y = binary_arithmetic(&mut c.f, *op, x, scalar)
                                .expect("proved row arithmetic");
                            c.store(y, base, width * j);
                        }
                    });
                }
            }
        }
    }
}
