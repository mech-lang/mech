//! Register tiles for pure, dense products in the fixed-shape FP32 backend.
//! Check the ordered scalar IR, including the physical publication, before
//! replacing any of its sums. Other kernels keep their normal entry point.
use super::*;
use cranelift_codegen::ir::{AbiParam, Endianness, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{Linkage, Module};

pub struct PackedProduct {
    pub rows: usize,
    pub depth: usize,
    pub columns: usize,
    pub left: String,
    pub right: String,
    pub object: Vec<u8>,
}

impl FixedShapeKernel {
    /// Emit a single register tile from the fixed-shape program. The caller
    /// provides non-overlapping input and output panels, with the *right*
    /// panel packed in row order. Left and result use Mech's column order.
    /// The exported C ABI is (left: *const f32, right: *const f32, out: *mut f32).
    pub fn aot_packed_product(&self) -> Result<PackedProduct, String> {
        let [a, b] = self.inputs.as_slice() else {
            return Err("expected two inputs".into());
        };
        let [out] = self.states.as_slice() else {
            return Err("expected one publication".into());
        };
        if self.instances != 1 || out.recurrence || !self.constraints.is_empty() {
            return Err("expected a pure single-instance product".into());
        }
        let rows = out.shape.rows;
        let columns = out.shape.columns;
        if rows == 0
            || rows % SIMD_LANES != 0
            || columns == 0
            || columns > 8
            || rows > 16
            || rows * columns > 64
        {
            return Err("output does not fit a SIMD register tile".into());
        }
        let ops = &self.fixed_ir().instructions;
        let mut products = BTreeMap::new();
        for op in ops {
            let ScalarComputation::SumProducts(terms) = &op.computation else {
                return Err("non-product instruction".into());
            };
            if products.insert(op.output, terms).is_some() {
                return Err("redefined product".into());
            }
        }
        let (left, right) = [(a, b), (b, a)]
            .into_iter()
            .find(|(l, r)| {
                let k = l.shape.columns;
                if l.shape.rows != rows
                    || r.shape.columns != columns
                    || r.shape.rows != k
                    || k == 0
                    || k > i32::MAX as usize / (4 * rows.max(columns))
                {
                    return false;
                }
                let (Some(&x), Some(&y)) = (
                    self.register_offsets.get(&l.slot),
                    self.register_offsets.get(&r.slot),
                ) else {
                    return false;
                };
                out.update.iter().enumerate().all(|(cell, value)| {
                    let ScalarOperand::Register(id) = value else {
                        return false;
                    };
                    let Some(terms) = products.get(id) else {
                        return false;
                    };
                    terms.len() == k
                        && terms.iter().enumerate().all(|(j, term)| {
                            matches!(term, (ScalarOperand::Register(u), ScalarOperand::Register(v))
                            if *u == x + l.shape.index(cell % rows, j)
                                && *v == y + r.shape.index(j, cell / rows))
                        })
                })
            })
            .ok_or("unproved dense product or operand order")?;
        let depth = left.shape.columns;
        let object = emit_product(rows, depth, columns)?;
        Ok(PackedProduct {
            rows,
            depth,
            columns,
            left: left.name.clone(),
            right: right.name.clone(),
            object,
        })
    }
}

// The array planner has already proved the two matrix shapes and the
// ordered contraction at the tensor level. Do not expand a long reduction
// to millions of scalar operands just to rediscover its induction variable.
pub(crate) fn emit_product(rows: usize, depth: usize, columns: usize) -> Result<Vec<u8>, String> {
    let symbol = format!("mech_product_{rows}_{depth}_{columns}");
    let object = aot::emit_native_object(&symbol, |module| {
        let error = |e: cranelift_module::ModuleError| BatchedExecutionError::Native(e.to_string());
        let ptr = module.target_config().pointer_type();
        let mut ctx = module.make_context();
        ctx.func.signature = module.make_signature();
        ctx.func
            .signature
            .params
            .extend((0..3).map(|_| AbiParam::new(ptr)));
        let entry_id = module
            .declare_function(&symbol, Linkage::Export, &ctx.func.signature)
            .map_err(error)?;
        let mut fctx = FunctionBuilderContext::new();
        let mut f = FunctionBuilder::new(&mut ctx.func, &mut fctx);
        let entry = f.create_block();
        let body = f.create_block();
        let exit = f.create_block();
        f.append_block_params_for_function_params(entry);
        f.append_block_param(body, ptr);
        let groups = rows / SIMD_LANES;
        for _ in 0..groups * columns {
            f.append_block_param(body, types::F32X4);
        }
        f.switch_to_block(entry);
        let [lhs, rhs, dst] = f.block_params(entry) else {
            unreachable!()
        };
        let (lhs, rhs, dst) = (*lhs, *rhs, *dst);
        let start = f.ins().iconst(ptr, 0);
        let zero = f.ins().f32const(0.0);
        let zero = f.ins().splat(types::F32X4, zero);
        let mut args = vec![zero.into(); 1 + groups * columns];
        args[0] = start.into();
        f.ins().jump(body, &args);
        f.switch_to_block(body);
        let k = f.block_params(body)[0];
        let x = f.ins().imul_imm(k, (4 * rows) as i64);
        let y = f.ins().imul_imm(k, (4 * columns) as i64);
        let x = f.ins().iadd(lhs, x);
        let y = f.ins().iadd(rhs, y);
        let xs = (0..groups)
            .map(|g| {
                f.ins()
                    .load(types::F32X4, MemFlags::new(), x, (16 * g) as i32)
            })
            .collect::<Vec<_>>();
        // AArch64 can take a broadcast directly from any SIMD lane in
        // FMLA. Load each full group of right-hand values once. Narrow
        // tiles keep scalar loads for the last one to three columns.
        let packed = if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            columns / SIMD_LANES
        } else {
            0
        };
        let ys = (0..packed)
            .map(|g| {
                f.ins()
                    .load(types::I8X16, MemFlags::new(), y, (16 * g) as i32)
            })
            .collect::<Vec<_>>();
        let mut acc = Vec::with_capacity(groups * columns);
        for j in 0..columns {
            let v = if let Some(&block) = ys.get(j / SIMD_LANES) {
                let first = (j % SIMD_LANES * 4) as u8;
                let bytes: [u8; 16] = std::array::from_fn(|i| first + (i % 4) as u8);
                let mask = f.func.dfg.immediates.push(bytes.as_slice().into());
                let lanes = f.ins().shuffle(block, block, mask);
                let little = MemFlags::new().with_endianness(Endianness::Little);
                f.ins().bitcast(types::F32X4, little, lanes)
            } else {
                let v = f.ins().load(types::F32, MemFlags::new(), y, (4 * j) as i32);
                f.ins().splat(types::F32X4, v)
            };
            for &u in &xs {
                let old = f.block_params(body)[1 + acc.len()];
                // Match the fixed-shape native SumProducts contract.
                let sum = f.ins().fma(u, v, old);
                args[1 + acc.len()] = sum.into();
                acc.push(sum);
            }
        }
        let next = f.ins().iadd_imm(k, 1);
        args[0] = next.into();
        let more = f
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, depth as i64);
        f.ins().brif(more, body, &args, exit, &[]);
        f.switch_to_block(exit);
        for (i, v) in acc.into_iter().enumerate() {
            f.ins().store(MemFlags::new(), v, dst, (i * 16) as i32);
        }
        f.ins().return_(&[]);
        f.seal_all_blocks();
        f.finalize();
        module.define_function(entry_id, &mut ctx).map_err(error)?;
        Ok(())
    })
    .map_err(|e| format!("{e:?}"))?;
    Ok(object)
}
