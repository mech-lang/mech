//! Local numerical pivot for the admitted compact projection. The parent owns
//! descriptors, disjointness, scratch, source observers and publication.
use super::*;
use crate::native_artifact::compiler::backend;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{FuncId, Linkage};

pub(super) struct Pivot {
    pub(super) function: FuncId,
    pub(super) uses_journal: bool,
}

impl Pivot {
    pub(super) fn define<M: Module>(
        module: &mut M,
        group: &ProjectionConsumers,
        entry: usize,
    ) -> Result<Self, NativeCompileError> {
        let mut ctx = module.make_context();
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 5];
        sig.params.push(AbiParam::new(types::F64));
        sig.returns.push(AbiParam::new(types::I64));
        // Transitions are admitted only in the single, unpartitioned closed entry.
        let symbol = format!("mech_compact_projection_pivot_{entry}");
        let function = module
            .declare_function(&symbol, Linkage::Local, &sig)
            .map_err(backend)?;
        ctx.func.signature = sig;
        let mut fc = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fc);
        let start = b.create_block();
        b.append_block_params_for_function_params(start);
        b.switch_to_block(start);
        let [q, data, scratch, upper, pivot, norm]: [Value; 6] =
            b.block_params(start).try_into().expect("checked pivot ABI");
        let miss = b.create_block();
        b.set_cold_block(miss);
        // A staged streaming miss does not mutate the matrix; the one-based
        // pivot marks failure. Fixed-row rollback supplies its completed end.
        let restored = b.declare_var(types::I64);
        b.def_var(restored, pivot);
        let uses_journal = emit_compact_projection_consumers(
            &mut b,
            group,
            q,
            data,
            scratch,
            upper,
            pivot,
            norm,
            miss,
            |b, end, rollback| {
                if rollback {
                    b.def_var(restored, end);
                }
            },
        );
        let success = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[success]);
        b.switch_to_block(miss);
        let end = b.use_var(restored);
        b.ins().return_(&[end]);
        b.seal_all_blocks();
        b.finalize();
        module
            .define_function(function, &mut ctx)
            .map_err(backend)?;
        Ok(Self {
            function,
            uses_journal,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    type Kernel = unsafe extern "C" fn(*const f64, *mut f64, *mut f64, *mut f64, u64, f64) -> u64;

    #[test]
    fn outlined_pivot_returns_the_restored_exclusive_end_before_replay() {
        for (rows, fixed) in [(3usize, true), (25, false)] {
            let columns = 8;
            let group = ProjectionConsumers {
                producer: 0,
                row_store: 1,
                column_update: 2,
                normalized: 0,
                data: 1,
                upper: 2,
                pivot: 0,
                norm: 1,
                rows: rows as u64,
                columns: columns as u64,
                normalized_is_left_operand: true,
            };
            let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
            let routine = Pivot::define(&mut module, &group, 7).unwrap();
            assert_eq!(routine.uses_journal, fixed);
            module.finalize_definitions().unwrap();
            // SAFETY: Pivot::define declares five 64-bit integer/pointer arguments,
            // one F64 argument and one 64-bit result. The module outlives every call.
            let kernel = unsafe {
                core::mem::transmute::<*const u8, Kernel>(
                    module.get_finalized_function(routine.function),
                )
            };
            let q = vec![0.5; rows];
            for invalid in [None, Some(1), Some(3), Some(7)] {
                let mut source = (0..rows * columns)
                    .map(|i| i as f64 - 13.)
                    .collect::<Vec<_>>();
                if let Some(column) = invalid {
                    source[column] = f64::from_bits(0x7ff8_0000_0000_0041);
                }
                let mut a = source.clone();
                let mut scratch = vec![-19.; rows * columns];
                let mut upper = vec![-31.; columns * columns];
                // SAFETY: all four buffers are live, disjoint, aligned, and sized for this
                // function's proved geometry, and pivot 1 is within the declared axes.
                let result = unsafe {
                    kernel(
                        q.as_ptr(),
                        a.as_mut_ptr(),
                        scratch.as_mut_ptr(),
                        upper.as_mut_ptr(),
                        1,
                        7.,
                    )
                };
                let raw = |cells: &[f64]| cells.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                if let Some(column) = invalid {
                    assert_eq!(result, if fixed { column as u64 } else { 1 });
                    assert_eq!(raw(&a), raw(&source));
                    continue;
                }
                assert_eq!(result, 0);
                assert_eq!(upper[0], 7.);
                for column in 1..columns {
                    let value = (0..rows)
                        .fold(0., |sum, row| sum + q[row] * source[row * columns + column]);
                    assert_eq!(upper[column].to_bits(), value.to_bits());
                    for row in 0..rows {
                        let i = row * columns + column;
                        let cell = if fixed { a[i] } else { scratch[i] };
                        assert_eq!(cell.to_bits(), (source[i] - q[row] * value).to_bits());
                    }
                }
                if !fixed {
                    assert_eq!(raw(&a), raw(&source));
                }
            }
        }
    }
}
