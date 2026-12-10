//! Specialize a byte histogram only under the existing numeric caller's
//! ownership/current-view gates and a new whole-span guard before source work.
use super::*;
use super::super::super::{
    checked_entry::resources::{FixedLoop, HistogramCall, LoopAnchor, PhaseAccess, PhaseAccessAnchor},
    phase_bodies::prepare_definition_context,
};
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use cfg_cleanup::bounded_byte_histogram::{self, Admission, ByteGrouping};

pub(super) struct SelectedPhase<'a> {
    pub header: usize,
    pub loops: &'a mut Vec<LoopAnchor>,
    pub accesses: &'a mut Vec<PhaseAccess>,
    pub calls: &'a mut Vec<HistogramCall>,
}

pub(super) fn packed_variant(
    function: FuncId,
    mut context: Context,
    source: u32,
    site: u32,
    first_lane: usize,
    base_loops: &[LoopAnchor],
    base_accesses: &[PhaseAccess],
    variant: cfg_cleanup::grouped_histogram::Variant,
) -> Result<ReadyFunction, NativeCompileError> {
    let mut loops = base_loops.to_vec();
    let mut accesses = base_accesses.to_vec();
    for latch in variant.backedges {
        context.observe_pruning(latch);
        loops.push(LoopAnchor {
            source, header: variant.header, latch, segment: false, fixed_visits: None,
        });
    }
    if let Some((header, latch)) = variant.segment {
        context.observe_pruning(latch);
        loops.push(LoopAnchor { source, header, latch, segment: true, fixed_visits: None });
    }
    for (lane, instruction) in (first_lane..).zip(variant.accesses) {
        let access = PhaseAccessAnchor::grouped(&context.func, site, Some(source), lane, instruction)?;
        accesses.push(access.observe(&mut context));
    }
    Ok(ReadyFunction::new(function, context).with_loops(loops).with_phase_accesses(accesses))
}

pub(super) fn prepare<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    context: &mut Context,
    proof: &Proof,
    region: &Region,
    header: Block,
    input_words: usize,
    symbol: &str,
    signature: &Signature,
    bodies: Option<&mut PhaseBodies>,
    selected: Option<SelectedPhase<'_>>,
) -> Result<Option<(Option<Admission>, serde_json::Value)>, NativeCompileError> {
    let Some(loads) = phase_storage::input_word_loads(&context.func, input_words) else {
        return Ok(None);
    };
    let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
    let word_at = |word| packet.iter().position(|&at| at == word);
    let mut inputs = Vec::new();
    let mut bins = Vec::new();
    for (array, definition) in proof.arrays.iter().enumerate() {
        let destination = match (definition.width, definition.writable) {
            (1, false) => &mut inputs,
            (4, true) => &mut bins,
            _ => continue,
        };
        if let (Some(pointer_word), Some(length_word)) =
            (word_at(proof.view(array)), word_at(proof.view(array) + 1))
        {
            destination.push(View {
                array,
                pointer_word,
                length_word,
                width: definition.width,
                literal: None,
            });
        }
    }
    if inputs.is_empty() || bins.is_empty() {
        return Ok(None);
    }
    let mut specialized = if selected.is_some() {
        context.clone_for_recompile()
    } else {
        let mut specialized = module.make_context();
        specialized.func = context.func.clone();
        specialized
    };
    let mut group = None;
    let grouping = compiler_inputs
        .var_os("MECH_HISTOGRAM_GROUP_BYTE_VISITS")
        .map(|mode| {
            if mode == "addressed-eight" {
                ByteGrouping::AddressedEight
            } else if mode == "packed-eight" {
                ByteGrouping::PackedEight
            } else {
                ByteGrouping::Four
            }
        });
    let vector_scan = compiler_inputs
        .var_os("MECH_HISTOGRAM_VECTOR_COUNTER_SCAN")
        .is_some();
    let counter_capacity = compiler_inputs
        .var_os("MECH_HISTOGRAM_ENTRY_COUNTER_CAPACITY")
        .and_then(|_| {
            if let Some(grouping) = grouping {
                bounded_byte_histogram::optimize_grouped_counter_capacity(
                    &mut specialized,
                    header,
                    &loads,
                    &inputs,
                    &bins,
                    grouping,
                    |selection| group = Some(selection),
                )
            } else {
                bounded_byte_histogram::optimize_counter_capacity(
                    &mut specialized,
                    header,
                    &loads,
                    &inputs,
                    &bins,
                )
            }
        });
    let bounded_counters = counter_capacity.is_some();
    let Some(admission) = counter_capacity.or_else(|| {
        bounded_byte_histogram::optimize(&mut specialized, header, &loads, &inputs, &bins)
    }) else {
        return Ok(None);
    };
    specialized.verify(module.isa()).map_err(backend)?;
    let name = format!("{symbol}_bounded_byte_histogram");
    let id = module
        .declare_function(&name, Linkage::Local, signature)
        .map_err(backend)?;
    let inspection = compiler_inputs
        .var_os("MECH_INSPECT_PHASE_CLIF")
        .map(std::path::PathBuf::from)
        .filter(|path| path.file_stem().is_some_and(|stem| stem == name.as_str()));
    if let Some(path) = &inspection {
        std::fs::write(path, specialized.func.display().to_string()).map_err(backend)?;
        specialized.set_disasm(true);
    }
    let selected = selected.map(|phase| {
        let site = u32::try_from(phase.header).map_err(|_| backend("histogram source site overflow"))?;
        let source = phase.loops.iter().find(|anchor| anchor.header == header)
            .ok_or_else(|| backend("guarded histogram lacks its certified source loop"))?.source;
        Ok::<_, NativeCompileError>((phase, site, source))
    }).transpose()?;
    let (definition, target) = if let Some((phase, site, source)) = &selected {
        let mut loops = phase.loops.clone();
        let mut accesses = phase.accesses.clone();
        if let Some(group) = group {
            for (lane, instruction) in group.accesses.into_iter().enumerate() {
                let access = PhaseAccessAnchor::grouped(
                    &specialized.func, *site, Some(*source), lane, instruction,
                )?;
                accesses.push(access.observe(&mut specialized));
            }
            specialized.observe_pruning(group.latch);
            loops.push(LoopAnchor {
                source: *source,
                header: group.header,
                latch: group.latch,
                segment: group.returns_to_source,
                fixed_visits: None,
            });
            if group.returns_to_source {
                loops.push(LoopAnchor {
                    source: *source,
                    header,
                    latch: group.latch,
                    segment: false,
                    fixed_visits: None,
                });
            }
        }
        prepare_definition_context(compiler_inputs, module, &name, &mut specialized)?;
        let ready = ReadyFunction::new(id, specialized).with_loops(loops).with_phase_accesses(accesses);
        define_prepared_body(module, ready, &name, bodies)?
    } else {
        define_body(compiler_inputs, module, id, &name, specialized, bodies)?
    };
    let machine = definition
        .code()
        .ok_or_else(|| backend("bounded histogram lacks code"))?;
    if let Some(path) = inspection {
        let vcode = machine
            .vcode
            .as_ref()
            .ok_or_else(|| backend("bounded histogram lacks VCode"))?;
        std::fs::write(path.with_extension("vcode"), vcode).map_err(backend)?;
    }
    let mut result = serde_json::json!({
        "symbol": target,
        "admission": admission,
        "removed_bounds_per_visit": 4,
        "counter_overflow_retained": !bounded_counters,
        "code_bytes": machine.code_info().total_size,
        "stack_bytes": compiled_stack_bytes(&machine.buffer)?,
    });
    if let Some(grouping) = grouping.filter(|_| bounded_counters) {
        result["grouped_byte_visits"] = serde_json::json!(grouping.visits());
        if grouping == ByteGrouping::PackedEight {
            result["packed_byte_load"] = serde_json::json!(true);
        }
    }
    if bounded_counters && vector_scan {
        result["vector_counter_scan"] = serde_json::json!(true);
    }
    let fast = module.declare_func_in_func(definition.function(), &mut context.func);
    let dispatch = if bounded_counters && grouping == Some(ByteGrouping::PackedEight) {
        bounded_byte_histogram::guard_packed_counter_capacity(context, admission, fast, vector_scan)
    } else if bounded_counters && vector_scan {
        bounded_byte_histogram::guard_vector_counter_capacity(context, admission, fast)
    } else if bounded_counters {
        bounded_byte_histogram::guard_counter_capacity(context, admission, fast)
    } else {
        bounded_byte_histogram::guard_entry(context, admission, fast)
    };
    if let Some((phase, site, source)) = selected {
        phase.calls.push(HistogramCall::observe(
            context, dispatch.call, definition.function(), site, source, dispatch.span,
            dispatch.counter.as_ref().map(|check| ([check.empty, check.capacity], check.read)),
        ));
        if let Some(counter) = dispatch.counter {
            context.observe_pruning(counter.latch);
            phase.loops.push(LoopAnchor {
                source,
                header: counter.header,
                latch: counter.latch,
                segment: false,
                fixed_visits: Some(FixedLoop::Admission(counter.visits)),
            });
            let read = PhaseAccessAnchor::grouped(&context.func, site, Some(source), 192, counter.read)?;
            phase.accesses.push(read.observe(context));
        }
    }
    context.verify(module.isa()).map_err(backend)?;
    Ok(Some((bounded_counters.then_some(admission), result)))
}
