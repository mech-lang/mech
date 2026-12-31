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

    fn nonfinite(&mut self, ty: Type, v: Value) -> Value {
        let mask = self.f.ins().iconst(I32, 0x7f80_0000);
        let (bits, mask) = if ty == F32 {
            (self.f.ins().bitcast(I32, MemFlags::new(), v), mask)
        } else {
            (
                self.f.ins().bitcast(I32X4, MemFlags::new(), v),
                self.f.ins().splat(I32X4, mask),
            )
        };
        let exponent = self.f.ins().band(bits, mask);
        self.f.ins().icmp(IntCC::Equal, exponent, mask)
    }

    fn check_value(&mut self, ty: Type, v: Value) {
        let bad = self.nonfinite(ty, v);
        let bad = if ty == F32 {
            bad
        } else {
            self.f.ins().vany_true(bad)
        };
        self.guard(bad, IntCC::Equal, 0);
    }

    // All numeric exits occur after the final worker barrier.
    pub(super) fn check_words(&mut self, base: Value, n: usize) {
        // Combine eight independent exception masks before branching.
        // Integer comparisons detect all NaN payloads as well as infinities.
        let blocks = n / 32;
        if blocks > 0 {
            self.repeat(blocks, |c, i| {
                let p = c.at(base, i, 128);
                let bits = (0..8)
                    .map(|j| {
                        let v = c.load(F32X4, p, 16 * j);
                        c.nonfinite(F32X4, v)
                    })
                    .collect::<Vec<_>>();
                let bad = bits.into_iter().reduce(|x, y| c.f.ins().bor(x, y)).unwrap();
                let any = c.f.ins().vany_true(bad);
                c.guard(any, IntCC::Equal, 0);
            });
        }
        for j in blocks * 8..n / 4 {
            let v = self.load(F32X4, base, 16 * j);
            self.check_value(F32X4, v);
        }
        for j in n / 4 * 4..n {
            let v = self.load(F32, base, 4 * j);
            self.check_value(F32, v);
        }
    }

    pub(super) fn bounded_panels(&mut self, base: Value, n: usize) -> Value {
        // One contiguous SIMD scan covers all elements of both panels.
        assert_eq!(n % TILE, 0);
        let miss = self.f.create_block();
        let done = self.f.create_block();
        let result = self.f.append_block_param(done, I8);
        let mag = self.f.ins().iconst(I32, 0x7fff_ffff);
        let mag = self.f.ins().splat(I32X4, mag);
        let limit = self.f.ins().iconst(I32, i64::from(bounds::LIMIT_BITS));
        let limit = self.f.ins().splat(I32X4, limit);
        self.repeat(n / TILE, |c, i| {
            let at = c.at(base, i, 4 * TILE);
            let valid = c.f.create_block();
            let bad = [0, 16].map(|off| {
                let bits = c.load(I32X4, at, off);
                let abs = c.f.ins().band(bits, mag);
                c.f.ins().icmp(IntCC::SignedGreaterThan, abs, limit)
            });
            let either = c.f.ins().bor(bad[0], bad[1]);
            let any = c.f.ins().vany_true(either);
            c.f.ins().brif(any, miss, &[], valid, &[]);
            c.f.switch_to_block(valid);
        });
        let yes = self.f.ins().iconst(I8, 1);
        self.f.ins().jump(done, &[yes.into()]);
        self.f.switch_to_block(miss);
        let no = self.f.ins().iconst(I8, 0);
        self.f.ins().jump(done, &[no.into()]);
        self.f.switch_to_block(done);
        result
    }

    pub(super) fn transform<const N: usize>(
        &mut self,
        p: &Products,
        panel: Value,
        ty: Type,
        bounded: Option<Value>,
    ) {
        let width = ty.bytes() as usize;
        for step in &p.steps {
            match step {
                Step::Map(symbol) => {
                    // Independent maps can visit the entire contiguous panel.
                    let n = self.constant(p.depth * N * width / 4);
                    let unused = self.f.ins().f32const(0.0);
                    self.call(symbol, &[panel, n, unused, panel]);
                }
                Step::Check => {
                    let skip = bounded.map(|ok| {
                        let skip = self.f.create_block();
                        let check = self.f.create_block();
                        self.f.ins().brif(ok, skip, &[], check, &[]);
                        self.f.switch_to_block(check);
                        skip
                    });
                    self.check_words(panel, p.depth * N * width / 4);
                    if let Some(skip) = skip {
                        self.f.ins().jump(skip, &[]);
                        self.f.switch_to_block(skip);
                    }
                }
                Step::Broadcast(fold, op, check_sum) => {
                    let scalars = self.panel_fold::<N>(panel, p.depth, *fold, ty);
                    if *check_sum {
                        for v in scalars {
                            self.check_value(ty, v);
                        }
                    }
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
