//! The projection returns the packed word and a copy descriptor. It accepts
//! lengths and spare capacity only. Neither addresses nor source bytes are
//! available to the generated code. Any open trace or width refusal returns
//! the zero descriptor and preserves the ordinary checked invocation.
use super::*;
use crate::native_artifact::program::compact_invocation::TERMINAL_SPAN;

impl TerminalAppends {
    pub(in crate::native_artifact::program::compact) fn project<M: Module>(
        &self,
        module: &mut M,
    ) -> Result<Option<(FuncId, usize)>, NativeCompileError> {
        let Some(first) = self.routes.first() else {
            return Ok(None);
        };
        let prefix = first.prefix;
        if self.inputs != 2 || !matches!(prefix, 0 | 6) {
            return Ok(None);
        }
        let other = 6 - prefix;
        let routes: Vec<_> = self
            .routes
            .iter()
            .filter(|r| {
                r.prefix == prefix
                    && r.lengths.port == other
                    && match &r.span {
                        None => true,
                        Some((source, Word::Length(length))) => {
                            *source == other && *length == other
                        }
                        _ => false,
                    }
            })
            .collect();
        if routes.is_empty() {
            return Ok(None);
        }
        eprintln!(
            "compact-stage: admitted {} scalar append intervals",
            routes.len()
        );
        let mut ctx = module.make_context();
        let sig = &mut ctx.func.signature;
        sig.params = vec![AbiParam::new(types::I64); 3];
        sig.returns = vec![AbiParam::new(types::I64); 2];
        let id = module.declare_anonymous_function(sig).map_err(backend)?;
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [n, used, space] = b.block_params(entry) else {
            unreachable!()
        };
        let (n, used, space) = (*n, *used, *space);
        let zero = b.ins().iconst(types::I64, 0);
        let failed = b.create_block();
        b.append_block_param(failed, types::I64);
        let decline = b.create_block();
        for route in routes {
            let Range(low, high) = route.lengths.range;
            // Modular subtraction tests the whole closed unsigned interval.
            let delta = b.ins().iadd_imm(n, low.wrapping_neg() as i64);
            let ok = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, delta, (high - low) as i64);
            let hit = b.create_block();
            let next = b.create_block();
            b.ins().brif(ok, hit, &[], next, &[]);
            b.switch_to_block(hit);
            // Seed every possible length from the same two scalar arguments.
            // No fallback packet load is valid in this function.
            let mut packet = Packet {
                base: zero,
                marks: None,
                lanes: BTreeMap::from([(prefix + 1, used), (other + 1, n)]),
                computed: BTreeMap::new(),
            };
            let reserve = packet.scalar(&mut b, &route.reserve, failed)?;
            let room = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, reserve, space);
            let write = b.create_block();
            b.ins().brif(room, write, &[], decline, &[]);
            b.switch_to_block(write);
            let (packed, width) = packet.pack(&mut b, &route.packed, failed)?;
            let descriptor = u64::from(width)
                | if route.span.is_some() {
                    TERMINAL_SPAN
                } else {
                    0
                };
            let desc = b.ins().iconst(types::I64, descriptor as i64);
            b.ins().return_(&[packed, desc]);
            b.switch_to_block(next);
        }
        b.ins().jump(decline, &[]);
        b.switch_to_block(failed);
        b.ins().jump(decline, &[]);
        b.switch_to_block(decline);
        b.ins().return_(&[zero, zero]);
        b.seal_all_blocks();
        b.finalize();
        // All projected operations must be register arithmetic or control.
        // Reject accidental packet loads or calls even before code selection.
        for block in ctx.func.layout.blocks() {
            for inst in ctx.func.layout.block_insts(block) {
                let op = ctx.func.dfg.insts[inst].opcode();
                if op.can_load() || op.can_store() || op.is_call() {
                    return Err(super::super::checked_entry::invalid(
                        "append projection touches memory or calls a helper",
                    ));
                }
            }
        }
        module.define_function(id, &mut ctx).map_err(backend)?;
        Ok(Some((id, prefix / 6)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_artifact::compact_runtime::NativeStatus;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    fn appends(prefix: usize) -> TerminalAppends {
        let other = 6 - prefix;
        let n = Word::Length(other);
        let used = Word::Length(prefix);
        let reserve = Word::Operation(
            Op::U64Add,
            vec![n.clone(), Word::Constant(3)].into(),
            Range(5, 24),
        );
        let routes = vec![Route {
            lengths: Lengths {
                port: other,
                range: Range(2, 21),
            },
            prefix,
            reserve,
            packed: vec![(n.clone(), 1), (used, 2)],
            span: Some((other, n)),
            origin: 1,
        }];
        TerminalAppends { routes, inputs: 2 }
    }

    #[test]
    fn projection_checks_current_span_interval_and_spare_capacity_in_both_port_orders() {
        for prefix in [0, 6] {
            let mut jit = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
            let appends = appends(prefix);
            let (id, port) = appends.project(&mut jit).unwrap().unwrap();
            assert_eq!(port, prefix / 6);
            jit.finalize_definitions().unwrap();
            // SAFETY: the selected ABI has three scalar inputs and two
            // result words, and the JIT module outlives all invocations.
            let project: extern "C" fn(u64, u64, u64) -> NativeStatus =
                unsafe { std::mem::transmute(jit.get_finalized_function(id)) };
            for n in (0..32).chain([u64::MAX]) {
                for used in [0, 4, 33] {
                    for room in 0..30 {
                        let actual = project(n, used, room);
                        let expected = if (2..=21).contains(&n) && room >= n + 3 {
                            (n | used << 8, TERMINAL_SPAN | 3)
                        } else {
                            (0, 0)
                        };
                        assert_eq!((actual.status, actual.origin), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn partial_or_misdirected_span_cannot_be_replaced_by_a_full_borrow() {
        let mut jit = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        let mut appends = appends(0);
        for bad in [
            (6, Word::Constant(2)),
            (6, Word::Length(0)),
            (0, Word::Length(0)),
        ] {
            appends.routes[0].span = Some(bad);
            assert!(appends.project(&mut jit).unwrap().is_none());
        }
    }
}
