//! Bind a proven borrowed prefix and leave the checked source frame on replay.
use super::shadow_phase::require;
use super::shadow_return::{ShadowReturn, Source, copy_recipe, copy_words};
use super::{
    Arrays, InstBuilder, MemFlags, Module, NativeCompileError, Phase, backend,
    compiled_stack_bytes, offset, phase_storage, types,
};
use crate::native_artifact::program::compact::{
    constants::Initial,
    flow::Flow,
    layout::{ARRAY_WORDS, Layout},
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
    terminal: ShadowReturn,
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
        if !phase.supports_terminal_group()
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
        Some(Self {
            phase,
            bindings,
            input_owners,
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
        let phase = self.phase;
        let private = phase.private.as_ref().expect("proved private phase");
        let shadow = private.shadow.as_ref().expect("proved staged banks");
        let terminal = private.handoffs[0].site;
        let entry = module
            .declare_function(symbol, Linkage::Export, signature)
            .map_err(backend)?;
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        {
            let mut builder = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let start = b.create_block();
            b.append_block_params_for_function_params(start);
            b.switch_to_block(start);
            let [heap, input, output] = b.block_params(start) else {
                return Err(backend("invalid shadow entry signature"));
            };
            let [heap, input, output] = [*heap, *input, *output];
            let fallback = b.create_block();
            let error = b.create_block();
            b.append_block_param(error, types::I64);
            b.set_cold_block(fallback);
            b.set_cold_block(error);
            let zero = b.ins().iconst(types::I64, 0);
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
            let replayed = b.declare_var(types::I64);
            b.def_var(replayed, zero);
            // The checked three-result allocator already rejects a bounded
            // workspace. The prefix leaves every temporary collection empty.
            let stage = shadow.stage(
                module,
                &mut b,
                read,
                &storage,
                &phase.arrays,
                replayed,
                fallback,
                error,
                phase.projection_seed.as_ref(),
            )?;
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
            let packet = b.ins().stack_addr(types::I64, packet, 0);
            let phase_output = packets.output_address(&mut b, input_words, output_words)?;
            let function = module.declare_func_in_func(phase.function, b.func);
            let call = b.ins().call(function, &[heap, packet, phase_output]);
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
            self.terminal.emit(&mut b, &stage, output)?;

            b.switch_to_block(fallback);
            let replay = module.declare_func_in_func(replay, b.func);
            let call = b.ins().call(replay, &[heap, input, output]);
            let result = b.inst_results(call).to_vec();
            b.ins().return_(&result);

            b.switch_to_block(error);
            let status = b.block_params(error)[0];
            let origin = b.ins().iconst(types::I64, phase.header as i64);
            b.ins().return_(&[status, origin]);
            b.seal_all_blocks();
            b.finalize();
        }
        module
            .define_function(entry, &mut context)
            .map_err(backend)?;
        let compiled = context
            .compiled_code()
            .ok_or_else(|| backend("shadow entry lacks machine code"))?;
        Ok(serde_json::json!({
            "header": phase.header, "terminal": terminal, "symbol": symbol,
            "code_bytes": compiled.code_info().total_size,
            "stack_bytes": compiled_stack_bytes(&compiled.buffer)?,
        }))
    }
}
