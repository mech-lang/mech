//! Bind a proven borrowed prefix and leave the checked source frame on replay.
use super::shadow_phase::{ProjectionSeed, require};
use super::shadow_return::{ShadowReturn, Source, copy_recipe, copy_words};
use super::{
    Arrays, InstBuilder, MemFlags, Module, NativeCompileError, Phase, backend,
    compiled_stack_bytes, offset, phase_storage, types,
};
use crate::native_artifact::program::codegen::numeric_compact::StencilSeeds;
use crate::native_artifact::program::compact::{
    caller_output,
    constants::Initial,
    flow::Flow,
    layout::{ARRAY_WORDS, Layout, LayoutKind},
    recipes::Recipe,
};
use cranelift_codegen::ir::{Signature, condcodes::IntCC};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage};
use mech_engine::native_artifact::{
    NativeControlLoop as Loop, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch,
    NativeProgramArtifactPlan as Plan,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct ShadowEntry<'a> {
    phase: &'a Phase,
    bindings: BTreeMap<usize, Source>,
    input_owners: Vec<usize>,
    borrowed_f64_fields: Option<u64>,
    input_words: usize,
    terminal: ShadowReturn,
}

#[derive(Clone, Copy)]
enum DirectResult<'a> {
    Projection(&'a ProjectionSeed),
    VectorStencil(StencilSeeds),
    CopiedSeeds { loans: u64 },
}

impl<'a> ShadowEntry<'a> {
    pub(in crate::native_artifact::program::compact) fn derive(
        phase: &'a Phase,
        plan: &Plan,
        flow: &Flow,
        recipes: &[Recipe],
        layout: &Layout,
        input_offsets: &BTreeMap<usize, usize>,
        initial: &BTreeMap<usize, Initial>,
    ) -> Option<Self> {
        let private = phase.private.as_ref()?;
        let shadow = private.shadow.as_ref()?;
        if phase.observe
            || shadow.direct_result.is_some()
                && phase
                    .compiler_inputs
                    .var_os("MECH_COMPACT_SOURCE_WORK")
                    .is_some()
            || !private.compact_packet()
            || private.reflected.is_some()
            || phase.vector.is_some()
            || phase.no_growth.is_some()
            || phase.fixed_transform_scalars.is_some()
            || phase.arrays.iter().any(|&(_, writable)| writable)
            || !phase.fixed_arrays.is_empty()
            || !phase.entry_bounds.is_empty()
            || !phase.entry_spans.is_empty()
            || !phase.entry_halfwords.is_empty()
        {
            return None;
        }

        let terminal = ShadowReturn::derive(phase, plan, flow, recipes, layout)?;
        let mut words: BTreeMap<_, _> = initial
            .iter()
            .filter_map(|(&slot, initial)| match *initial {
                Initial::Bits(bits) => Some((slot, Source::Constant(bits))),
                Initial::Table(_) => None,
            })
            .collect();
        words.extend(
            input_offsets
                .iter()
                .map(|(&slot, &at)| (slot, Source::Packet(at))),
        );
        let mut site = flow.entry;
        let mut visited = BTreeSet::new();
        while site != phase.header {
            if !visited.insert(site) || flow.skip_action[site] {
                return None;
            }
            let block = plan.blocks().get(site)?;
            if !copy_recipe(&recipes[site], layout, &mut words)? {
                match block.action() {
                    Action::Scalar(Scalar::None) => {}
                    Action::Initialize { iteration } => {
                        let Loop::Tail(tail) = plan.iterations().get(*iteration as usize)? else {
                            return None;
                        };
                        copy_words(layout, &mut words, tail.seed(), 0, tail.carrier());
                    }
                    _ => return None,
                }
            }
            let Term::Scalar(Branch::Jump(next)) = block.terminator() else {
                return None;
            };
            site = next as usize;
        }
        if let Some((tag, ordinal)) = phase.entry_tag
            && words.get(&tag) != Some(&Source::Constant(u64::from(ordinal)))
        {
            return None;
        }

        // These are the only ordinary words read by geometry admission,
        // phase packet assembly and the selected initial-bank proof.
        let mut needed: BTreeSet<_> = shadow
            .banks
            .iter()
            .filter(|bank| bank.local_offset.is_none())
            .flat_map(|bank| {
                let base = phase.arrays[bank.array].0;
                base..base + ARRAY_WORDS - 1
            })
            .collect();
        needed.extend(phase.inputs.iter().copied());
        if let Some((counter, limit, _)) = phase
            .projection_seed
            .as_ref()
            .and_then(|seed| seed.complete)
        {
            needed.extend([counter, limit]);
        }
        let bindings = needed
            .into_iter()
            .map(|word| {
                let source @ (Source::Packet(_) | Source::Constant(_)) = *words.get(&word)? else {
                    return None;
                };
                Some((word, source))
            })
            .collect::<Option<_>>()?;
        let input_owners = flow
            .inputs
            .iter()
            .flat_map(|&value| {
                layout
                    .ty(value)
                    .owners
                    .iter()
                    .map(move |&lane| input_offsets[&(layout.slot(value) + lane)])
            })
            .collect();
        // Record every borrowed F64 descriptor in the raw input packet.
        let borrowed_f64_fields = if phase
            .compiler_inputs
            .var_os("MECH_COMPACT_SOURCE_WORK")
            .is_none()
        {
            flow.inputs
                .iter()
                .try_fold(0u64, |fields, &value| match &layout.ty(value).kind {
                    LayoutKind::Scalar { .. } => Some(fields),
                    LayoutKind::Array { element }
                        if matches!(
                            element.kind,
                            LayoutKind::Scalar {
                                bytes: 8,
                                float: true,
                                ..
                            }
                        ) =>
                    {
                        let at = *input_offsets.get(&layout.slot(value))?;
                        let mask = 1u64.checked_shl(u32::try_from(at).ok()?)?;
                        Some(fields | mask)
                    }
                    _ => None,
                })
                .filter(|&fields| fields != 0)
        } else {
            None
        };
        Some(Self {
            phase,
            bindings,
            input_owners,
            borrowed_f64_fields,
            input_words: input_offsets.values().copied().max()?.checked_add(1)?,
            terminal,
        })
    }

    pub(in crate::native_artifact::program::compact) fn header(&self) -> usize {
        self.phase.header
    }

    pub(in crate::native_artifact::program::compact) fn define<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
        signature: &Signature,
        replay: FuncId,
    ) -> Result<serde_json::Value, NativeCompileError> {
        let mut report = self.define_entry(module, symbol, signature, replay, None)?;
        if let Some(result) = self.direct_result() {
            let direct = caller_output::signature(signature);
            report["direct_results"] =
                self.define_entry(module, caller_output::SYMBOL, &direct, replay, Some(result))?;
            // The caller packs exactly the terminal's published field
            // order, including any permutation of the private bank order.
            let shadow = self
                .phase
                .private
                .as_ref()
                .and_then(|v| v.shadow.as_ref())
                .ok_or_else(|| backend("direct terminal lost its shadow"))?;
            let shapes = self
                .terminal
                .banks()
                .iter()
                .map(|&base| {
                    shadow
                        .banks
                        .iter()
                        .find(|bank| {
                            bank.local_offset.is_none() && self.phase.arrays[bank.array].0 == base
                        })
                        .map(|b| b.shape)
                        .ok_or_else(|| backend("missing direct terminal bank"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            report["direct_results"]["shapes"] = serde_json::json!(shapes);
            report["direct_results"]["cells"] = result.0.into();
        }
        Ok(report)
    }

    fn direct_result(&self) -> Option<(u64, DirectResult<'_>)> {
        if !self.phase.heap_independent {
            return None;
        }
        let shadow = self.phase.private.as_ref()?.shadow.as_ref()?;
        if self.phase.copies_seed_group {
            // The numerical phase copies every seed before an initialized
            // view can escape. ShadowReturn proves a complete permutation
            // of the banks, including on a zero-iteration return.
            let loans = self.borrowed_f64_fields?;
            if shadow.direct_result.is_some()
                || shadow.local_bytes != 0
                || self.terminal.banks().len() != shadow.banks.len()
            {
                return None;
            }
            let cells = shadow
                .banks
                .iter()
                .try_fold(0u64, |sum, bank| sum.checked_add(bank.elements))?;
            // Avoid another ABI entry if the destination alone exceeds
            // the caller budget. The public build checks the final frame
            // plus destination against the configured stack limit.
            return (cells.checked_mul(8)? <= u64::from(super::shadow_phase::PHASE_FRAME_BUDGET))
                .then_some((cells, DirectResult::CopiedSeeds { loans }));
        }
        if let Some(stencil) = self.phase.stencil_seeds.filter(|plan| plan.borrowed_vector) {
            if shadow.direct_result != Some(stencil.returned)
                || shadow.banks.len() != 2
                || shadow.banks.iter().any(|bank| {
                    bank.local_offset.is_some()
                        || ![stencil.returned, stencil.temporary].contains(&bank.array)
                })
            {
                return None;
            }
            // The destination disjointness check must cover every raw loan.
            let fields = shadow.banks.iter().try_fold(0u64, |fields, bank| {
                let base = self.phase.arrays[bank.array].0;
                let Source::Packet(at) = *self.bindings.get(&base)? else {
                    return None;
                };
                let complete = (0..ARRAY_WORDS - 1)
                    .all(|i| self.bindings.get(&(base + i)) == Some(&Source::Packet(at + i)));
                let bit = 1u64.checked_shl(u32::try_from(at).ok()?)?;
                complete.then_some(fields | bit)
            })?;
            if Some(fields) != self.borrowed_f64_fields {
                return None;
            }
            let result = shadow
                .banks
                .iter()
                .find(|bank| bank.array == stencil.returned)?;
            return (result.elements <= isize::MAX as u64 / 8)
                .then_some((result.elements, DirectResult::VectorStencil(stencil)));
        }
        let seed = self.phase.projection_seed.as_ref()?;
        seed.complete?;
        let upper = seed.upper?;
        if !seed.validates_residual {
            return None;
        }
        let written = BTreeSet::from([seed.residual, seed.orthogonal, upper]);
        let mut results = shadow
            .banks
            .iter()
            .filter(|bank| bank.local_offset.is_none());
        if results
            .clone()
            .map(|bank| bank.array)
            .collect::<BTreeSet<_>>()
            != written
        {
            return None;
        }
        results
            .try_fold(0u64, |count, bank| count.checked_add(bank.elements))
            .filter(|&count| count <= isize::MAX as u64 / 8)
            .map(|cells| (cells, DirectResult::Projection(seed)))
    }

    fn define_entry<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
        signature: &Signature,
        replay: FuncId,
        direct_result: Option<(u64, DirectResult<'_>)>,
    ) -> Result<serde_json::Value, NativeCompileError> {
        let direct = direct_result.is_some();
        let phase = self.phase;
        let private = phase.private.as_ref().expect("proved private phase");
        let shadow = private.shadow.as_ref().expect("proved staged banks");
        let terminal = private.handoffs[0].site;
        let entry = module
            .declare_function(symbol, Linkage::Export, signature)
            .map_err(backend)?;
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        let input_packet;
        {
            let mut builder = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let start = b.create_block();
            b.append_block_params_for_function_params(start);
            b.switch_to_block(start);
            let zero = b.ins().iconst(types::I64, 0);
            let (heap, input, output, destination) = match *b.block_params(start) {
                [heap, input, output] if !direct => (heap, input, output, None),
                [input, data, cells] if direct => (zero, input, zero, Some((data, cells))),
                _ => return Err(backend("invalid shadow entry signature")),
            };
            let fallback = b.create_block();
            let error = b.create_block();
            b.append_block_param(error, types::I64);
            b.set_cold_block(fallback);
            b.set_cold_block(error);
            let mut held = zero;
            for &at in &self.input_owners {
                let owner = b
                    .ins()
                    .load(types::I64, MemFlags::new(), input, offset(at)?);
                held = b.ins().bor(held, owner);
            }
            // The prefix only moves views and constants. With borrowed input
            // there are no counts or collection owners to materialize there.
            let borrowed = b.ins().icmp_imm(IntCC::Equal, held, 0);
            require(&mut b, borrowed, fallback);
            let mut bound = BTreeMap::new();
            for (&slot, &source) in &self.bindings {
                let value = match source {
                    Source::Packet(at) => {
                        b.ins()
                            .load(types::I64, MemFlags::new(), input, offset(at)?)
                    }
                    Source::Constant(bits) => b.ins().iconst(types::I64, bits as i64),
                    Source::Staged(_) => unreachable!("entry bindings precede staging"),
                };
                bound.insert(slot, value);
            }
            let read = |_: &mut FunctionBuilder<'_>, slot| bound[&slot];
            shadow.guard_geometry(&mut b, read, &phase.arrays, fallback);
            let storage = Arrays::new(&phase.compiler_inputs, module, &mut b, heap, false)?;
            let inline_fields = self.borrowed_f64_fields.filter(|_| {
                cfg!(all(target_arch = "aarch64", target_os = "macos"))
                    && module.isa().name() == "aarch64"
            });
            let checked_inline = inline_fields.is_some()
                && shadow
                    .checked_inline_result(phase.projection_seed.as_ref())
                    .is_some();
            let checked_pair = !phase.stencil_seeds.is_some_and(|plan| plan.borrowed_vector)
                && shadow
                    .private_pair(
                        phase.projection_seed.as_ref(),
                        storage.observes_source_work(),
                    )
                    .is_some();
            // Both allocator paths refuse a bounded heap before any
            // reservation or numerical work. Their refusal replays the source.
            if !direct && shadow.direct_result.is_some() && !checked_inline && !checked_pair {
                shadow.guard_automatic(module, &mut b, &storage, fallback)?;
            }
            let replayed = b.declare_var(types::I64);
            b.def_var(replayed, zero);
            let stage = if let Some((data, cells)) = destination {
                let (total, result) = direct_result.expect("proved direct result");
                let complete = if let DirectResult::Projection(seed) = result {
                    let (counter, limit, columns) =
                        seed.complete.expect("complete projection binding");
                    let first = read(&mut b, counter);
                    let count = read(&mut b, limit);
                    let first = b.ins().icmp_imm(IntCC::Equal, first, 1);
                    let full = b.ins().icmp_imm(IntCC::Equal, count, columns as i64);
                    b.ins().band(first, full)
                } else {
                    b.ins().iconst(types::I8, 1)
                };
                let banks = shadow
                    .banks
                    .iter()
                    .filter(|bank| bank.local_offset.is_none());
                let (end, good) = caller_output::extent_guard(&mut b, data, cells, total);
                let mut good = b.ins().band(good, complete);
                for bank in banks {
                    let source = read(&mut b, phase.arrays[bank.array].0);
                    // Geometry admission already checked these source spans.
                    let limit = b.ins().iadd_imm(source, (bank.elements * 8) as i64);
                    let separate = caller_output::disjoint(&mut b, data, end, source, limit);
                    good = b.ins().band(good, separate);
                }
                let separate =
                    caller_output::packet_disjoint(&mut b, data, end, input, self.input_words);
                good = b.ins().band(good, separate);
                if let DirectResult::CopiedSeeds { mut loans } = result {
                    // Immutable captures can occur outside the returned
                    // banks. Cover every borrowed span before any seed copy.
                    while loans != 0 {
                        let at = loans.trailing_zeros() as usize;
                        loans &= loans - 1;
                        let source = b
                            .ins()
                            .load(types::I64, MemFlags::new(), input, offset(at)?);
                        let count =
                            b.ins()
                                .load(types::I64, MemFlags::new(), input, offset(at + 1)?);
                        let capacity =
                            b.ins()
                                .load(types::I64, MemFlags::new(), input, offset(at + 2)?);
                        let enough = b
                            .ins()
                            .icmp(IntCC::UnsignedLessThanOrEqual, count, capacity);
                        let fits = b.ins().icmp_imm(
                            IntCC::UnsignedLessThanOrEqual,
                            capacity,
                            i64::MAX / 8,
                        );
                        let bytes = b.ins().ishl_imm(capacity, 3);
                        let (limit, overflow) = b.ins().uadd_overflow(source, bytes);
                        let span = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                        let separate = caller_output::disjoint(&mut b, data, end, source, limit);
                        let valid = b.ins().band(enough, fits);
                        let disjoint = b.ins().band(span, separate);
                        let safe = b.ins().band(valid, disjoint);
                        good = b.ins().band(good, safe);
                    }
                }
                require(&mut b, good, fallback);
                match result {
                    DirectResult::Projection(_) | DirectResult::CopiedSeeds { .. } => {
                        let seed = match result {
                            DirectResult::Projection(seed) => Some(seed),
                            _ => None,
                        };
                        shadow.stage_into(
                            &mut b,
                            read,
                            &storage,
                            &phase.arrays,
                            data,
                            self.terminal.banks(),
                            seed,
                        )
                    }
                    DirectResult::VectorStencil(stencil) => {
                        shadow.stage_stencil_into(&mut b, read, &phase.arrays, data, stencil)
                    }
                }
            } else {
                let inline =
                    inline_fields.map(|fields| [input, b.ins().iconst(types::I64, fields as i64)]);
                shadow.stage(
                    module,
                    &mut b,
                    read,
                    &storage,
                    &phase.arrays,
                    replayed,
                    fallback,
                    error,
                    phase.projection_seed.as_ref(),
                    phase.stencil_seeds,
                    phase.copies_seed_group,
                    inline,
                )?
            };
            let (input_words, output_words) = phase.packet_words();
            let packets = phase_storage::Geometry::derive([(input_words, output_words)])?
                .expect("one shadow call")
                .reserve(&mut b)?;
            let packet = packets.input_for_call(input_words, output_words)?;
            for (at, &slot) in phase.inputs.iter().enumerate() {
                let value = stage.word(&mut b, read, slot);
                b.ins().stack_store(value, packet, offset(at)?);
            }
            stage.write_suffix(&mut b, packet, phase.inputs.len())?;
            let address = b.ins().stack_addr(types::I64, packet, 0);
            input_packet = (packet, address);
            let phase_output = packets.output_address(&mut b, input_words, output_words)?;
            let function = module.declare_func_in_func(phase.function, b.func);
            let call = b.ins().call(function, &[heap, address, phase_output]);
            let [status, at] = b.inst_results(call) else {
                unreachable!("phase return ABI")
            };
            let [status, at] = [*status, *at];
            let success = b.create_block();
            let discard = b.create_block();
            b.set_cold_block(discard);
            let returned = b
                .ins()
                .icmp_imm(IntCC::Equal, status, super::PRIVATE_HANDOFF as i64);
            let site = b.ins().icmp_imm(IntCC::Equal, at, terminal as i64);
            let valid = b.ins().band(returned, site);
            b.ins().brif(valid, success, &[], discard, &[]);
            b.switch_to_block(discard);
            stage.abandon(&mut b, &storage, replayed, fallback, error);
            b.switch_to_block(success);
            stage.finish_seed(&mut b, &storage);
            if direct {
                b.ins().return_(&[zero, zero]);
            } else {
                shadow.release_unreturned(&mut b, &storage, &phase.arrays, &stage, error);
                self.terminal.emit(&mut b, &stage, output)?;
            }

            b.switch_to_block(fallback);
            if direct {
                let refusal = b.ins().iconst(
                    types::I64,
                    crate::native_artifact::compact_runtime::INVALID as i64,
                );
                b.ins().return_(&[refusal, zero]);
            } else {
                let replay = module.declare_func_in_func(replay, b.func);
                let call = b.ins().call(replay, &[heap, input, output]);
                let result = b.inst_results(call).to_vec();
                b.ins().return_(&result);
            }

            b.switch_to_block(error);
            let status = b.block_params(error)[0];
            let origin = b.ins().iconst(types::I64, phase.header as i64);
            b.ins().return_(&[status, origin]);
            b.seal_all_blocks();
            b.finalize();
        }
        let inlined = if let Some(body) = phase.inline_body.as_deref() {
            let bodies = BTreeMap::from([(phase.function, body)]);
            context
                .inline(super::super::inlining::OnceCalled(&bodies))
                .map_err(backend)?
        } else {
            false
        };
        let forwarded = if inlined {
            phase_storage::forward_inlined_input(
                &mut context,
                module.isa(),
                input_packet.0,
                input_packet.1,
            )?
        } else {
            0
        };
        let threaded = if forwarded != 0 {
            use crate::native_artifact::codegen::options::{
                CompilationControls, OptimizationOptions,
            };
            let controls = CompilationControls::with_inputs(
                OptimizationOptions::default(),
                &phase.compiler_inputs,
            );
            crate::native_artifact::program::codegen::cfg_cleanup::thread_loop_edges(
                &controls,
                &mut context,
                module.isa(),
            )?
            .threaded_edges
        } else {
            0
        };
        module
            .define_function(entry, &mut context)
            .map_err(backend)?;
        let compiled = context
            .compiled_code()
            .ok_or_else(|| backend("shadow entry lacks machine code"))?;
        let mut report = serde_json::json!({
            "header": phase.header, "terminal": terminal, "symbol": symbol,
            "code_bytes": compiled.code_info().total_size,
            "stack_bytes": compiled_stack_bytes(&compiled.buffer)?,
        });
        if inlined {
            report["inlined_private_phase"] = true.into();
            report["forwarded_phase_input_words"] = forwarded.into();
            report["threaded_inlined_phase_edges"] = threaded.into();
        }
        Ok(report)
    }
}
