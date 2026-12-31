//! Native typed CFG using the shared scalar, aggregate and branch emitters.
use super::checked_entry::{CheckedDefinition, Root, resources::ResourceModule};
use super::checked_entry::production_marks::{Role as ProductionRole, RowJoinMarks};
use super::checked_entry::production_reads::{ReadAnchor, ReadControl, ReadOperands, SourcePack};
use super::profile_inputs::SelectedProfiles;
use super::{
    arrays::{self, Arrays},
    checked_read_reuse, checked_traversals,
    collections::Collections,
    constants::{self, Initial},
    flow::Flow,
    guards::Guards,
    layout::{Layout, LayoutKind},
    numeric_matrices::{column_product, scalar_division},
    owner_flow::OwnerFlow,
    ordered_square_folds, private_indexed_runs, packed, phase_storage, phases,
    prepared_index::PreparedIndex,
    prepared_matches::PreparedMatches,
    recipes::{self, Recipe},
    terminal_appends::TerminalAppends,
    vector_guard_facts, widening_reduction, word_collections, word_packs,
};
use crate::native_artifact::codegen::route_work::RouteWorkCollector;
use crate::native_artifact::codegen::{
    common::{
        aggregates::{self, CheckedGuards},
        ssa_words::Words,
        terminators::emit_source_terminator,
        word_access::SsaWords,
    },
    compilation_inputs::CompilationInputs,
    compilation_policy::{FinalCleanupSchedule, PhaseBodySharing},
    control::plan::CodePlan,
    options::{CompilationControls, OptimizationOptions, OptimizationPass},
};
use crate::native_artifact::program::{codegen::cfg_cleanup, prepare::PreparedNativeProgram};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, compiled_stack_bytes, guard, offset, primitive},
};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{AbiParam, Block, InstBuilder, MemFlags, Value, ValueDef, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeControlLoop as Loop, NativeF64Math, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar, NativeMatchTerminator as Branch,
    NativeScalarAggregateAction as Aggregate,
};
use std::collections::{BTreeMap, BTreeSet};

const BOUNDS: u64 = arrays::BOUNDS;
// Seal a real join when all incoming edges are known. Delaying this across the
// entire function creates incomplete phis through every intervening block.
fn seal_auxiliary(
    b: &mut FunctionBuilder<'_>,
    source: &BTreeSet<Block>,
    entry: Block,
    sealed_error: Option<Block>,
    last: &mut Option<Block>,
) {
    let mut next = match *last {
        Some(block) => b.func.layout.next_block(block),
        None => b.func.layout.blocks().next(),
    };
    while let Some(block) = next {
        // Resolving phis can split an edge and insert an already sealed block
        // into the very layout we are traversing.
        if block != entry && Some(block) != sealed_error && !source.contains(&block)
            && !b.is_block_sealed(block)
        {
            b.seal_block(block);
        }
        *last = Some(block);
        next = b.func.layout.next_block(block);
    }
}
pub(super) struct Shared<'a> {
    compiler_inputs: &'a CompilationInputs,
    selected_profiles: &'a SelectedProfiles,
    route_work: Option<&'a RouteWorkCollector>,
    checked: bool,
    bounded: Option<super::checked_entry::provenance::LoopSites>,
    production: Option<RowJoinMarks>,
    production_publication: Option<usize>,
    pub layout: Layout,
    pub actions: Vec<Recipe>,
    pub phases: Vec<phases::Phase>,
    striped_index: Option<PreparedIndex>,
    prepared_matches: Option<PreparedMatches>,
    pub kernels: Vec<word_collections::Kernel>,
    pub initial: BTreeMap<usize, Initial>,
    pub histogram: Option<cranelift_module::FuncId>,
    pub classified_histogram: Option<cranelift_module::FuncId>,
    pub matrix_word: Option<FuncId>,
    pub classes: Vec<super::utf8_classes::Proof>,
    scalar_math: BTreeMap<NativeF64Math, FuncId>,
}

pub(in crate::native_artifact) fn define<M: ResourceModule>(
    module: &mut M,
    prepared: &PreparedNativeProgram,
    observe: bool,
    phase_body_sharing: PhaseBodySharing,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
) -> Result<serde_json::Value, NativeCompileError> {
    define_with_pool(
        module,
        prepared,
        observe,
        phase_body_sharing,
        None,
        false,
        prepared.compiler_inputs(),
        selected_profiles,
        route_work,
        None,
    )
}

pub(in crate::native_artifact::program) fn define_with_isa<M: ResourceModule>(
    module: &mut M,
    prepared: &PreparedNativeProgram,
    observe: bool,
    phase_body_sharing: PhaseBodySharing,
    isa: cranelift_codegen::isa::OwnedTargetIsa,
    threads: usize,
    direct_runtime_calls: super::object::DirectRuntimeCalls,
    direct_literals: bool,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
    checked: Option<&mut CheckedDefinition>,
) -> Result<serde_json::Value, NativeCompileError> {
    let compiler_inputs = prepared.compiler_inputs();
    let mut pool = (threads != 0)
        .then(|| {
            super::compile_jobs::Pool::new(
                isa,
                threads,
                direct_runtime_calls,
                compiler_inputs
                    .var_os("MECH_PROFILE_COMPILE_JOBS")
                    .is_some(),
            )
        })
        .transpose()?;
    if let Some(pool) = &mut pool {
        pool.checked = checked.is_some();
    }
    define_with_pool(
        module,
        prepared,
        observe,
        phase_body_sharing,
        pool.as_ref(),
        direct_literals,
        compiler_inputs,
        selected_profiles,
        route_work,
        checked,
    )
}

fn define_with_pool<M: ResourceModule>(
    module: &mut M,
    prepared: &PreparedNativeProgram,
    observe: bool,
    phase_body_sharing: PhaseBodySharing,
    pool: Option<&super::compile_jobs::Pool>,
    direct_literals: bool,
    compiler_inputs: &CompilationInputs,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
    mut checked: Option<&mut CheckedDefinition>,
) -> Result<serde_json::Value, NativeCompileError> {
    let plan = prepared.plan();
    let layout = Layout::derive_for_entry(prepared)?;
    #[cfg(feature = "early-region-planning")]
    if let Some(windows) = compiler_inputs.var_os("MECH_COMPACT_EARLY_REGION_PREVIEW") {
        let path = compiler_inputs
            .var_os("MECH_COMPACT_EARLY_REGION_REPORT")
            .ok_or_else(|| backend("early source preview requires an explicit report path"))?;
        super::early_regions::preview(
            plan,
            &layout,
            &windows.to_string_lossy(),
            std::path::Path::new(&path),
        )?;
    }
    let actions = (0..plan.blocks().len())
        .map(|site| recipes::derive(plan, &layout, site))
        .collect::<Result<Vec<_>, _>>()?;
    let bounded = checked
        .as_deref_mut()
        .map(|c| c.prepare(prepared, &layout, &actions))
        .transpose()?
        .flatten();
    let production = checked.as_deref().and_then(CheckedDefinition::production_marks);
    let production_publication = checked.as_deref().and_then(CheckedDefinition::production_publication);
    let literals = if compiler_inputs
        .var_os("MECH_COMPOSE_READONLY_LOOKUPS")
        .is_some()
    {
        let root_flow = Flow::derive(plan)?;
        super::immutable_arrays::LiteralViews::derive(
            compiler_inputs,
            plan,
            &layout,
            &root_flow,
            &actions,
        )
    } else {
        super::immutable_arrays::LiteralViews::default()
    };
    let source_work = observe && compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_some();
    // Reporting alone must never select observer code, change a phase gate,
    // alter the ABI, or request a second, differently optimized compilation.
    let explain = compiler_inputs.var_os("MECH_NUMERIC_DECISIONS").is_some();
    let mut decisions = (source_work || explain).then(BTreeMap::new);
    if source_work && !prepared.metadata().parallel.regions.is_empty() {
        return Err(backend("compact source-work attribution currently requires a serial program"));
    }
    let countdown = bounded.as_ref().is_some_and(|sites| sites.has_countdown());
    if let Some(sites) = bounded.as_ref().filter(|sites| sites.is_production()) {
        module.prepare_production_scopes();
        module.bind_production_sites(sites);
    }
    let history_packets = checked.as_deref()
        .map(CheckedDefinition::history_packets).unwrap_or_default();
    let phases = if countdown {
        Vec::new()
    } else {
        phases::define(
            module,
            compiler_inputs,
            selected_profiles,
            route_work,
            prepared,
            &layout,
            &literals,
            observe,
            phase_body_sharing,
            pool,
            decisions.as_mut(),
            bounded.as_ref().is_some_and(|sites| sites.is_production()),
            &history_packets,
        )?
    };
    let kernels = if bounded.as_ref().is_some_and(|sites| sites.is_collection()) {
        Vec::new()
    } else {
        word_collections::define(module, prepared, &layout, observe)?
    };
    let initial = constants::prepare(module, plan, &layout)?;
    let histogram = super::histogram::define(module, &actions)?;
    let classes = super::utf8_classes::Proof::derive(prepared, &layout);
    let classified_histogram = if classes.is_empty() {
        None
    } else {
        Some(
            crate::native_artifact::program::codegen::utf8_histogram::define(
                module,
                "mech_compact_classified_histogram",
                true,
                crate::native_artifact::program::codegen::utf8_histogram::Funding::Unmetered,
                true,
                true,
            )?
            .0,
        )
    };
    let matrix_word = (!observe
        && compiler_inputs
            .var_os("MECH_COMPACT_SHARE_MATRIX_WORDS")
            .is_some())
    .then(|| word_packs::define_matrix_word(module))
    .transpose()?;
    // Import only the platform math functions selected by exact source witnesses.
    let scalar_math = actions
        .iter()
        .filter_map(|recipe| match recipe {
            Recipe::F64Math { operation, .. } => Some(*operation),
            _ => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|operation| {
            let mut signature = module.make_signature();
            signature.params = vec![AbiParam::new(types::F64); operation.arity()];
            signature.returns = vec![AbiParam::new(types::F64)];
            let function = module
                .declare_function(operation.symbol(), Linkage::Import, &signature)
                .map_err(backend)?;
            Ok((operation, function))
        })
        .collect::<Result<_, NativeCompileError>>()?;
    let mut shared = Shared {
        bounded,
        production,
        production_publication,
        checked: checked.is_some(),
        compiler_inputs,
        selected_profiles,
        route_work,
        layout,
        actions,
        phases,
        striped_index: None,
        prepared_matches: None,
        kernels,
        initial,
        histogram,
        classified_histogram,
        matrix_word,
        classes,
        scalar_math,
    };
    if !observe && cfg!(target_os = "macos") && module.isa().name() == "aarch64"
        && compiler_inputs.var_os("MECH_COMPACT_STRIPED_INDEX_HISTORY").is_some()
        && let Some(index) = checked.as_deref().and_then(CheckedDefinition::striped_index)
    {
        shared.striped_index = Some(PreparedIndex::define(module, &shared.layout, index)?);
    }
    let scan = checked.as_deref().and_then(CheckedDefinition::prepared_scan).cloned();
    if !observe && let Some(scan) = scan
        && shared.phases.iter().filter_map(|phase| phase.history_worker()).any(|worker| worker.port == scan.port && scan.layout.permits(worker.layout))
        && scan.token_limit > 1 && scan.overrun < scan.layout.tile as u64
        && let Some([primary, lazy]) = &scan.queries
        && PreparedMatches::check_query(&shared.layout, primary, 4)
        && PreparedMatches::check_query(&shared.layout, lazy, 4)
    {
        let mut emit_query = |query| {
            let entry = super::parallel::Entry::query(plan, query);
            define_entry(module, prepared, false, &shared, Some(&entry), &[], false, None)?;
            match module.declarations().get_name(&entry.symbol) {
                Some(cranelift_module::FuncOrDataId::Func(id)) => Ok(id),
                _ => Err(backend("checked match query lacks a local emitted body")),
            }
        };
        let [first, second] = [emit_query(primary)?, emit_query(lazy)?];
        let sample = super::prepared_matches::sample_function(
            module,
            &scan.sample,
            &shared.layout,
            &shared.initial,
        )?;
        let queries = [first, second, sample];
        let feedback = compiler_inputs.var("MECH_COMPACT_HISTORY_FEEDBACK").as_deref() == Ok("1");
        shared.prepared_matches = Some(PreparedMatches::new(module, &shared.layout, scan, queries, feedback)?);
    }
    let mut frame_reports = Vec::new();
    let mut frame_stack = 0u64;
    for (_, frame) in super::recursion::frames(plan) {
        let entry = super::parallel::Entry::recursive(frame);
        let report = define_entry(module, prepared, observe, &shared, Some(&entry), &[], false, None)?;
        let stack = report["stack_bytes"].as_u64()
            .and_then(|bytes| bytes.checked_mul(frame.recursion_limit() as u64))
            .ok_or_else(|| backend("missing or oversized recursive stack"))?;
        frame_stack = frame_stack.max(stack);
        frame_reports.push(serde_json::json!({
            "entry":frame.entry(), "exit":frame.exit(), "depth":frame.recursion_limit(),
            "code_bytes":report["code_bytes"], "stack_bytes":report["stack_bytes"],
            "indexed_scans":report["indexed_scans"],
        }));
    }
    let mut workers = Vec::new();
    for region in prepared
        .metadata()
        .parallel
        .regions
        .iter()
        .filter(|_| !countdown)
    {
        let entry = super::parallel::Entry::derive(plan, region)?;
        let report = define_entry(
            module,
            prepared,
            observe,
            &shared,
            Some(&entry),
            &[],
            false,
            None,
        )?;
        workers.push(super::parallel::Worker::new(
            module, plan, region, entry, report,
        )?);
    }
    let mut report = define_entry(
        module,
        prepared,
        observe,
        &shared,
        None,
        &workers,
        direct_literals,
        checked,
    )?;
    if !frame_reports.is_empty() {
        let stack = report["stack_bytes"].as_u64()
            .and_then(|n| n.checked_add(frame_stack))
            .ok_or_else(|| backend("recursive frame stack overflow"))?;
        let limit = crate::native_artifact::compiler::NativeCompileLimits::default().max_stack_bytes;
        if stack > limit {
            return Err(backend(format!("compact recursion needs {stack} stack bytes, limit {limit}")));
        }
        report["recursive_frames"] = frame_reports.into();
        report["stack_bytes"] = stack.into();
    }
    if !prepared.metadata().numeric_generators.declined.is_empty() {
        report["managed_generator_declines"] = serde_json::json!(&prepared.metadata().numeric_generators.declined);
    }
    if let Some(mut rows) = decisions {
        phases::complete_phase_diagnostics(prepared, &mut rows);
        if explain {
            report["matrix_map_candidates"] = crate::native_artifact::program::prepare::numeric_phase::matrix_maps::diagnostics(plan);
            phases::explain_lowering(&mut rows, &report);
        }
        if source_work {
            report["source_work"] = serde_json::json!({
                "observer":"mech_compact_phase_observe","execution":"serial diagnostic only",
                "site_key":"canonical plan block index; null is unscoped entry or exit work",
                "storage":"logical successful payload requests, bytes, heap-helper copies, zeroed bytes; independent of system allocator calls",
                "copies":"explicit compact array copies and committed masked write-back, in addition to heap-helper copies",
                "materialized_cells":"completed compact F64 matrix-operator kernels, rectangular maps (selected cells), uniform fills, and actual paired/center/endpoint writes in completed reflected phase maps; excludes borrowed reshapes, source fallback scalar appends and other in-place phase writes",
                "peak_while_active":"whole heap live payload high-water within each source operation, not retained size per value",
                "phase_calls":"actual dispatched compact numeric bodies, attributed to source header",
                "source_actions":plan.blocks().iter().map(|block| match block.action() {
                    Action::LibraryCall{template,..} => format!("{:?}", template.primitive()),
                    action => format!("{action:?}").split([' ', '{']).next().unwrap_or("").to_owned(),
                }).collect::<Vec<_>>(),
            });
        }
        report["compact_phase_admission"] = serde_json::json!(rows.into_values().collect::<Vec<_>>());
    }
    report["native_worker_entries"] =
        serde_json::json!(workers.iter().map(|w| &w.report).collect::<Vec<_>>());
    Ok(report)
}

fn scalar_literal_slots(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    layout: &Layout,
    flow: &Flow,
    inputs: &BTreeMap<usize, usize>,
    initial: &BTreeMap<usize, Initial>,
) -> BTreeSet<usize> {
    let mut written = vec![false; plan.values().len()];
    for &value in flow.defs.iter().flatten() {
        written[value as usize] = true;
    }
    plan.constants()
        .iter()
        .filter_map(|constant| {
            let value = constant.value().get();
            let ty = layout.ty(value);
            let slot = layout.slot(value);
            (!written[value as usize]
                && matches!(ty.kind, super::layout::LayoutKind::Scalar { .. })
                && ty.owners.is_empty()
                && !inputs.contains_key(&slot)
                && matches!(initial.get(&slot), Some(Initial::Bits(_))))
            .then_some(slot)
        })
        .collect()
}

fn single_definition_scalar_homes(
    layout: &Layout,
    flow: &Flow,
    inputs: &BTreeMap<usize, usize>,
    initial: &BTreeMap<usize, Initial>,
) -> BTreeSet<usize> {
    let mut definitions = vec![0u8; layout.types.len()];
    for (site, written) in flow.defs.iter().enumerate() {
        if flow.reachable[site] {
            for &value in written {
                let count = &mut definitions[value as usize];
                *count = count.saturating_add(1);
            }
        }
    }
    layout
        .types
        .iter()
        .enumerate()
        .filter_map(|(value, ty)| {
            let slot = layout.base[value];
            (definitions[value] == 1
                && ty.owners.is_empty()
                && matches!(ty.kind, super::layout::LayoutKind::Scalar { .. })
                && !inputs.contains_key(&slot)
                && !initial.contains_key(&slot))
            .then_some(slot)
        })
        .collect()
}

fn nonowner_field_homes(
    layout: &Layout,
    flow: &Flow,
    inputs: &BTreeMap<usize, usize>,
    initial: &BTreeMap<usize, Initial>,
) -> BTreeSet<usize> {
    use super::layout::LayoutKind;

    let mut definitions = vec![0u8; layout.types.len()];
    for (site, written) in flow.defs.iter().enumerate() {
        if flow.reachable[site] {
            for &value in written {
                let count = &mut definitions[value as usize];
                *count = count.saturating_add(1);
            }
        }
    }
    let mut eligible = BTreeSet::new();
    for (value, ty) in layout.types.iter().enumerate() {
        if definitions[value] != 1
            || !matches!(ty.kind, LayoutKind::Product(_) | LayoutKind::Array { .. })
        {
            continue;
        }
        for (offset, leaf) in ty.leaves() {
            // Owners and tagged payloads continue through the ordinary word
            // homes. A geometry word still needs the finalized-CFG proof.
            if !matches!(
                leaf.kind,
                LayoutKind::Scalar { .. } | LayoutKind::Array { .. }
            ) {
                continue;
            }
            let base = layout.base[value] + offset;
            eligible.extend((0..leaf.words).filter_map(|lane| {
                let slot = base + lane;
                (!leaf.owners.contains(&lane)
                    && !inputs.contains_key(&slot)
                    && !initial.contains_key(&slot))
                .then_some(slot)
            }));
        }
    }
    eligible
}

/// A checked owner test allows the fast entry to use the borrowed-input
/// values directly. The other entry retains the full owner protocol.
#[derive(Clone, Copy)]
enum InputOwnership {
    Ordinary,
    OwnedFallback,
    Borrowed(FuncId),
}

const OWNED_ENTRY_FALLBACK: &str = "mech_compact_owned_input_fallback";

fn define_entry<M: ResourceModule>(
    module: &mut M,
    prepared: &PreparedNativeProgram,
    observe: bool,
    shared: &Shared<'_>,
    worker: Option<&super::parallel::Entry>,
    workers: &[super::parallel::Worker],
    direct_literals: bool,
    checked: Option<&mut CheckedDefinition>,
) -> Result<serde_json::Value, NativeCompileError> {
    let compiler_inputs = shared.compiler_inputs;
    let plan = prepared.plan();
    let endian = module.isa().endianness();
    let route_sites = compiler_inputs
        .var("MECH_COMPACT_ROUTE_SITES")
        .ok()
        .map(|text| {
            text.split(',')
                .filter(|v| !v.is_empty())
                .map(|v| v.parse::<usize>().map_err(backend))
                .collect::<Result<BTreeSet<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    if route_sites.iter().any(|&site| site >= plan.blocks().len()) {
        return Err(backend(
            "diagnostic route site is outside current source plan",
        ));
    }
    let route_locations = compiler_inputs
        .var_os("MECH_COMPACT_ROUTE_SOURCELOCS")
        .is_some();
    eprintln!("compact-stage: typed layout");
    let layout = &shared.layout;
    eprintln!("compact-stage: flow proof");
    let mut output_definition = None;
    let diagnostic_flow;
    let mut collection_forest = None;
    let flow = if let Some(definition) = checked {
        let (root, flow, forest) = definition.emission();
        output_definition = Some(root);
        collection_forest = forest;
        flow
    } else {
        diagnostic_flow = if let Some(worker) = worker {
            worker.flow(plan)?
        } else {
            Flow::derive(plan)?
        };
        &diagnostic_flow
    };
    eprintln!("compact-stage: operation recipes");
    if !plan.observations().is_empty() || !plan.effects().is_empty() {
        return Err(backend(
            "compact closed entry does not admit provider/effect boundaries",
        ));
    }
    let actions = &shared.actions;
    let is_query = worker.is_some_and(super::parallel::Entry::is_query);
    let recursive = worker.is_some_and(super::parallel::Entry::is_recursive);
    let has_calls = plan.blocks().iter().any(|block| {
        matches!(block.action(), Action::RecursiveCall { .. })
    });
    let memory = has_calls || actions
        .iter()
        .enumerate()
        .any(|(site, a)| flow.reachable[site] && matches!(a, Recipe::Buffer { .. } | Recipe::Numeric { .. } | Recipe::FiniteMatrix { .. }))
        || if is_query {
            plan.blocks().iter().enumerate().any(|(site, block)| {
                flow.reachable[site] && matches!(block.action(), Action::CollectionBegin { .. })
            })
        } else {
            !plan.collections().is_empty()
        };
    if is_query && memory {
        return Err(backend("checked match query requires a writable source action"));
    }
    for (site, recipe) in actions.iter().enumerate() {
        if flow.reachable[site] {
            if let Recipe::Pending(op) = recipe {
                return Err(backend(format!(
                    "compact source operation has no executable implementation at site {site}: {op:?}"
                )));
            }
        }
    }
    let phases = shared
        .phases
        .iter()
        .filter(|p| {
            !is_query && flow.reachable[p.header] && p.destinations().iter().all(|&site| flow.reachable[site])
        })
        .collect::<Vec<_>>();
    let packs = word_packs::derive(prepared)?
        .into_iter()
        .filter(|p| {
            flow.reachable[p.first as usize]
                && flow.reachable[p.last as usize]
                && flow.reachable[p.next as usize]
        })
        .map(|mut pack| {
            // A private cut has no access to the outer guard. Checked
            // entries without window reuse also need a local witness for
            // both length >= end and base <= length - end.
            if is_query
                || (shared.checked
                    && shared
                        .compiler_inputs
                        .var_os("MECH_REUSE_ADMITTED_INPUT_WINDOWS")
                        .is_none())
            {
                pack.source_window = false;
            }
            pack
        })
        .collect::<Vec<_>>();
    let word_kernels = &shared.kernels;
    let countdowns = collection_forest.map_or(&[][..], |forest| forest.countdowns());
    let countdown_tails = countdowns
        .iter()
        .map(|proof| {
            let Loop::Tail(tail) = &plan.iterations()[proof.iteration as usize] else {
                unreachable!("checked countdown Tail")
            };
            (proof, tail)
        })
        .collect::<Vec<_>>();
    let owner_flow = OwnerFlow::derive(plan, &layout, &flow, &actions)?;
    if let Some(forest) = collection_forest {
        forest.validate_owners(&owner_flow)?;
    }
    let reuse_pointwise_sources = worker.is_none()
        && !observe
        && compiler_inputs
            .var_os("MECH_COMPACT_REUSE_POINTWISE_SOURCE")
            .is_some();
    let guards = Guards::derive(
        plan,
        &flow,
        compiler_inputs
            .var("MECH_GUARD_SPARSE_ROUNDS")
            .is_ok_and(|value| value == "1"),
    );
    let transfers = owner_flow.transfers(&flow, &guards);
    let matrix_reuses = if worker.is_none() && memory
        && !(cfg!(feature = "early-region-emission")
            && compiler_inputs.var_os("MECH_COMPACT_EARLY_SOURCE_REGION").is_some())
    {
        super::numeric_matrices::matrix_reuses(prepared, &flow, layout, actions, &owner_flow)
    } else {
        vec![None; actions.len()]
    };
    let initial = &shared.initial;
    let reductions = if memory && countdowns.is_empty()
        && !shared.bounded.as_ref().is_some_and(|sites| sites.is_fixed())
    {
        widening_reduction::derive(prepared, &layout, &flow, &actions, &initial)
    } else {
        BTreeMap::new()
    };
    let read_borrows = if memory
        && compiler_inputs
            .var_os("MECH_BORROW_COMPACT_READ_COPIES")
            .is_some()
    {
        // A specialized native route may read or settle different owner
        // lanes. Confine this proof to the ordinary checked source actions.
        let boundaries = phases
            .iter()
            .flat_map(|phase| std::iter::once(phase.header).chain(phase.destinations()))
            .chain(
                packs
                    .iter()
                    .flat_map(|pack| pack.sites().chain([pack.next as usize])),
            )
            .chain(reductions.values().flat_map(|r| [r.header, r.exit]))
            .chain(matrix_reuses.iter().enumerate().filter_map(|(site, reuse)| reuse.map(|_| site)))
            .collect::<BTreeSet<_>>();
        owner_flow.borrow_read_copies(plan, layout, &flow, actions, &transfers, &boundaries)
    } else {
        vec![vec![]; actions.len()]
    };
    let retire_before_change = actions
        .iter()
        .enumerate()
        .map(|(site, action)| {
            if let Recipe::Buffer {
                operation:
                    mech_engine::native_artifact::NativeCollectionPrimitive::MatrixIndexedReplace,
                operands,
                ..
            } = action
            {
                let source = layout.slot(operands[0].get()) + super::layout::ARRAY_OWNER;
                owner_flow.retire_before_indexed_change(&flow, &guards, site, source)
            } else {
                Vec::new()
            }
        })
        .collect::<Vec<_>>();
    let consuming = actions
        .iter()
        .enumerate()
        .map(|(site, action)| {
            let Recipe::Buffer { operands, .. } = action else {
                return false;
            };
            let Some(source) = operands.first() else {
                return false;
            };
            if !layout
                .ty(source.get())
                .owners
                .contains(&super::layout::ARRAY_OWNER)
            {
                return false;
            }
            let slot = layout.slot(source.get()) + super::layout::ARRAY_OWNER;
            !owner_flow.live_after(site, slot)
                || owner_flow.last_use_with_guards(&flow, &guards, site, slot)
        })
        .collect::<Vec<_>>();
    let buffer_results = actions
        .iter()
        .enumerate()
        .map(|(site, action)| {
            let Recipe::Buffer {
                operands, output, ..
            } = action
            else {
                return None;
            };
            let source = operands.first()?;
            let same_backing_family = matches!(
                (&layout.ty(source.get()).kind, &layout.ty(output.get()).kind),
                (
                    super::layout::LayoutKind::Array { .. },
                    super::layout::LayoutKind::Array { .. }
                ) | (
                    super::layout::LayoutKind::SortedMap { .. },
                    super::layout::LayoutKind::SortedMap { .. }
                )
            );
            if !same_backing_family {
                return None;
            }
            let from = layout.slot(source.get()) + super::layout::ARRAY_OWNER;
            let to = layout.slot(output.get()) + super::layout::ARRAY_OWNER;
            Some((
                from,
                to,
                consuming[site] && owner_flow.can_finish_consumed_source(site, from),
            ))
        })
        .collect::<Vec<_>>();
    let chains = if compiler_inputs
        .var_os("MECH_PRIVATE_INDEXED_CHAINS")
        .is_some()
    {
        let boundaries = phases
            .iter()
            .map(|phase| phase.header)
            .chain(packs.iter().map(|pack| pack.first))
            .collect::<BTreeSet<_>>();
        super::private_chains::derive(
            compiler_inputs,
            plan,
            &layout,
            &flow,
            &actions,
            &consuming,
            &buffer_results,
            &retire_before_change,
            &boundaries,
        )
    } else {
        Vec::new()
    };
    let overwrite_reuse = if worker.is_none()
        && memory
        && compiler_inputs
            .var_os("MECH_COMPACT_REUSE_OVERWRITTEN_RESULT")
            .is_some()
    {
        super::overwrite_reuse::derive(
            compiler_inputs,
            plan,
            layout,
            &flow,
            actions,
            &guards,
            &owner_flow,
            &consuming,
        )
    } else {
        Vec::new()
    };
    let reduction_functions = widening_reduction::declare(module, &reductions)?;
    #[cfg(feature = "early-region-emission")]
    let early = if countdowns.is_empty()
        && let Ok(windows) = compiler_inputs.var("MECH_COMPACT_EARLY_SOURCE_REGION")
    {
        if observe
            || worker.is_some()
            || !workers.is_empty()
            || !route_sites.is_empty()
            || route_locations
        {
            return Err(backend(
                "early source units require an unobserved closed native root",
            ));
        }
        let split = super::early_units::Split::derive(
            compiler_inputs,
            module,
            plan,
            layout,
            &flow,
            &owner_flow,
            &transfers,
            &retire_before_change,
            &read_borrows,
            initial,
            actions,
            &phases,
            &packs,
            &reductions,
            &buffer_results,
            &windows,
            memory,
        )?;
        if !overwrite_reuse.is_empty() || !shared.classes.is_empty() {
            return Err(backend(
                "early units require effect summaries for overwrite-reuse and classifier state",
            ));
        }
        eprintln!("compact early source unit: {}", split.summary());
        Some(split)
    } else {
        None
    };
    let use_seed = worker.is_none()
        && !observe
        && compiler_inputs
            .var_os("MECH_COMPACT_SEEDED_HISTOGRAM")
            .is_some();
    #[cfg(feature = "early-region-emission")]
    let use_seed = use_seed && early.is_none();
    let numeric_leaves_allowed = worker.is_none() && workers.is_empty() && !observe
        && route_sites.is_empty() && !route_locations;
    #[cfg(feature = "early-region-emission")]
    let numeric_leaves_allowed = numeric_leaves_allowed && early.is_none();
    let division_function = (numeric_leaves_allowed && scalar_division::repeated(&flow, layout, actions))
        .then(|| scalar_division::declare(module))
        .transpose()?;
    let column_sites = if numeric_leaves_allowed
        && cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && module.isa().name() == "aarch64"
    {
        column_product::sites(plan, &flow, actions)
    } else {
        BTreeSet::new()
    };
    let column_function = (!column_sites.is_empty())
        .then(|| column_product::declare(module, column_product::SYMBOL, false))
        .transpose()?;
    let mut square_folds = if numeric_leaves_allowed {
        ordered_square_folds::derive(plan, layout, &flow, actions, initial)
    } else {
        BTreeMap::new()
    };
    square_folds.retain(|header, _| {
        !phases.iter().any(|phase| phase.header == *header) && !reductions.contains_key(header)
    });
    let square_fold_function = (!square_folds.is_empty())
        .then(|| ordered_square_folds::declare(module))
        .transpose()?;
    let seed_proofs = use_seed.then(|| {
        phases::prove_seeded_histograms(prepared, layout, &flow, actions, &owner_flow, &phases)
    });
    let seeded = if let Some(proofs) = &seed_proofs {
        phases::define_seeded_histograms(
            module,
            compiler_inputs,
            shared.selected_profiles,
            &phases,
            proofs,
        )?
    } else {
        BTreeMap::new()
    };
    let mut emit_body = |module: &mut M, input_ownership: InputOwnership,
                     #[cfg(feature = "early-region-emission")] unit: Option<
        super::early_units::View<'_>,
    >|
     -> Result<serde_json::Value, NativeCompileError> {
        #[cfg(feature = "early-region-emission")]
        let is_helper = unit.is_some_and(|u| u.helper);
        #[cfg(not(feature = "early-region-emission"))]
        let is_helper = false;
        #[cfg(feature = "early-region-emission")]
        let partitioned = unit.is_some();
        #[cfg(not(feature = "early-region-emission"))]
        let partitioned = false;
        #[cfg(feature = "early-region-emission")]
        let owns_source = |site| unit.is_none_or(|u| u.owns_source(site));
        #[cfg(not(feature = "early-region-emission"))]
        let owns_source = |_: usize| true;
        #[cfg(feature = "early-region-emission")]
        let cfg_entry = unit.map_or(flow.entry, |u| u.unit().entry);
        #[cfg(not(feature = "early-region-emission"))]
        let cfg_entry = flow.entry;
        #[cfg(feature = "early-region-emission")]
        let cfg_reachable = unit.map_or(&flow.reachable, |u| &u.unit().reachable);
        #[cfg(not(feature = "early-region-emission"))]
        let cfg_reachable = &flow.reachable;
        #[cfg(feature = "early-region-emission")]
        let cfg_successors = unit.map_or(&flow.successors, |u| &u.unit().successors);
        #[cfg(not(feature = "early-region-emission"))]
        let cfg_successors = &flow.successors;
        let phases = phases
            .iter()
            .copied()
            .filter(|p| owns_source(p.header) && p.destinations().iter().all(|&s| cfg_reachable[s]))
            .collect::<Vec<_>>();
        let (mut product_views, view_decisions, right_grams) = super::numeric_matrices::product_views(
            prepared, actions, &layout, &owner_flow, &phases,
            |site| owns_source(site) && cfg_reachable[site],
        );
        // The single-entry transition captures canonical source views. Every
        // skipped source site, its continuation and all hidden builders belong
        // to this unit. Independent view and phase bodies retain their routes.
        let projections = if worker.is_none() && memory && !partitioned {
            let phase_sites: BTreeSet<_> = phases.iter()
                .flat_map(|phase| std::iter::once(phase.header).chain(phase.destinations()))
                .collect();
            let site_available = |site| owns_source(site) && cfg_reachable[site]
                && !product_views.contains_key(&site) && !phase_sites.contains(&site);
            super::projection_transition::Transition::derive_all(
                prepared, &flow, layout, &owner_flow, site_available,
            ).into_iter().filter(|p| cfg_reachable[p.exit]
                && p.sites.iter().all(|&site| site_available(site)))
                .collect::<Vec<_>>()
        } else { Vec::new() };
        let packs = packs
            .iter()
            .filter(|p| {
                owns_source(p.first)
                    && owns_source(p.last as usize)
                    && cfg_reachable[p.next as usize]
            })
            .collect::<Vec<_>>();
        let reductions = reductions
            .iter()
            .filter(|(site, r)| owns_source(**site) && cfg_reachable[r.exit])
            .map(|(&site, &r)| (site, r))
            .collect::<BTreeMap<_, _>>();
        let chains = chains
            .iter()
            .filter(|chain| {
                chain.sites().iter().all(|&s| owns_source(s)) && cfg_reachable[chain.exit()]
            })
            .collect::<Vec<_>>();
        let overwrite_reuse = overwrite_reuse
            .iter()
            .filter(|p| owns_source(p.initialize) && owns_source(p.clear) && cfg_reachable[p.exit])
            .collect::<Vec<_>>();
        let packet_requirements = phases.iter().map(|p| p.packet_words());
        #[cfg(feature = "early-region-emission")]
        let share_source_packets = unit.is_some_and(|u| !u.helper)
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_SOURCE_CALL_PACKETS")
                .is_some();
        #[cfg(feature = "early-region-emission")]
        let packet_requirements = packet_requirements.chain(
            unit.filter(|_| share_source_packets)
                .map(|u| u.split.packet_words()),
        );
        let phase_geometry = phase_storage::Geometry::derive(packet_requirements)?;
        let mut inputs = BTreeMap::new();
        let mut input_words = 0;
        let mut checked_ports = Vec::new();
        let mut ports = vec![];
        for &id in &flow.inputs {
            let ty = layout.ty(id);
            if shared.checked && !is_helper {
                checked_ports.push((id, input_words, ty.words));
            }
            ports.push(serde_json::json!({"name":plan.inputs().iter().find(|p|p.value().get()==id).map(|p|p.name()),"value":id,"input_offset":input_words,"type":ty.summary()}));
            for index in 0..ty.words {
                inputs.insert(layout.slot(id) + index, input_words + index);
            }
            input_words += ty.words;
        }
        #[cfg(feature = "early-region-emission")]
        let source_inputs = inputs.clone();
        #[cfg(feature = "early-region-emission")]
        if let Some(unit) = unit.filter(|u| u.helper) {
            inputs = unit.split.input_map();
            input_words = inputs.len();
            ports.clear();
        }
        let shadow_entry = if worker.is_none() && workers.is_empty() && !partitioned && !observe
            && route_sites.is_empty() && !route_locations && shared.classes.is_empty()
            && compiler_inputs.var_os("MECH_COMPACT_PROFILE_PHASE_CALLS").is_none()
            && let [phase] = phases.as_slice()
        {
            phases::ShadowEntry::derive(phase, plan, &flow, actions, layout, &inputs, initial)
        } else {
            None
        };
        let emitted_phases: Vec<_> = phases.iter().copied().filter(|phase| {
            shadow_entry.as_ref().is_none_or(|entry| entry.header() != phase.header)
        }).collect();
        let ordinary_symbol = worker.map(|w| w.symbol.as_str()).unwrap_or(if memory {
            "mech_compact_closed_v2"
        } else {
            "mech_compact_closed_v1"
        });
        #[cfg(feature = "early-region-emission")]
        let symbol = unit
            .filter(|u| u.helper)
            .map_or(ordinary_symbol, |u| u.split.symbol.as_str());
        #[cfg(not(feature = "early-region-emission"))]
        let symbol = ordinary_symbol;
        let try_appends = worker.is_none()
            && !is_helper
            && memory
            && !observe
            && route_sites.is_empty()
            && compiler_inputs
                .var_os("MECH_TERMINAL_BYTE_APPENDS")
                .is_some();
        let derive_appends = |projected| {
            TerminalAppends::derive(
                plan,
                layout,
                &flow,
                actions,
                &owner_flow,
                initial,
                &buffer_results,
                shared
                    .bounded
                    .as_ref()
                    .is_some_and(|sites| sites.borrows_destination()),
                projected,
            )
        };
        let terminal_appends = try_appends.then(|| derive_appends(false)).flatten();
        let projection = (try_appends && shared.checked && output_definition.is_some())
            .then(|| derive_appends(true))
            .flatten();
        let storage_plan = (!shared.checked && worker.is_none() && workers.is_empty() && !partitioned
            && !is_helper && terminal_appends.is_none() && phases.is_empty()
            && route_sites.is_empty() && !route_locations
            && (0..actions.len()).all(|site| !flow.reachable[site] || (owns_source(site) && cfg_reachable[site])))
            .then(|| super::numeric_matrices::storage::Plan::derive(
                plan, layout, actions, &flow.inputs, &flow.outputs, &product_views,
            ))
            .flatten();
        let storage_refusal = storage_plan.as_ref().and_then(super::numeric_matrices::automatic::refusal);
        let automatic = storage_plan.as_ref().filter(|plan| {
            storage_refusal.is_none() && (!observe || plan.combined_vector.is_none())
        });
        let shared_products = (!shared.checked && worker.is_none() && workers.is_empty() && memory && !partitioned
            && !is_helper && !observe && phases.is_empty() && terminal_appends.is_none()
            && route_sites.is_empty() && !route_locations && automatic.is_none())
            .then(|| super::numeric_matrices::shared_products::Plan::derive(prepared, layout, &flow, actions))
            .flatten();
        let shared_product_entry = shared_products.as_ref().filter(|p| p.reuses_column_extent());
        let inline_panel = shared_products.as_ref().filter(|_| shared_product_entry.is_none())
            .and_then(|p| p.matrix_shape(compiler_inputs, prepared.plan()))
            .and_then(|shape| {
                super::super::codegen::numeric_product_epilogues::shared_matvec::paired_bands(shape)
                    .map(|schedule| (shape, schedule))
            });
        let (fused_sums, fused_scaling, fused_outer_updates, fused_columns, selected_grams, triangular_products) = if worker.is_none() && memory && !partitioned && !is_helper
            && automatic.is_none() && shared_products.is_none()
        {
            let phase_destinations = phases.iter().flat_map(|phase| phase.destinations())
                .collect::<BTreeSet<_>>();
            let source_available = |site| {
                owns_source(site) && cfg_reachable[site] && !phase_destinations.contains(&site)
                    && phases.iter().all(|phase| !phase.covers_source(plan, site))
                    && projections.iter().all(|p| !p.sites.contains(&site)
                        && p.preceding.as_ref().is_none_or(|map| !map.sites.contains(&site)))
            };
            let available = |site| source_available(site) && !product_views.contains_key(&site);
            let can_resume = |site| owns_source(site) && cfg_reachable[site];
            let sums = super::numeric_matrices::reductions::Reduction::derive_all(
                prepared, actions, layout, &owner_flow, &matrix_reuses, &product_views,
                &available, &can_resume,
            );
            let scaling = super::numeric_matrices::scaled_pointwise::ScaleAndCombine::derive_all(
                prepared, actions, layout, &owner_flow, &matrix_reuses, &available, &can_resume,
            );
            let (outer_updates, columns) = if observe {
                (Vec::new(), Vec::new())
            } else {
                let columns = super::numeric_matrices::column_epilogues::ColumnEpilogue::derive_all(
                    prepared, actions, layout, &owner_flow, compiler_inputs, &product_views,
                    &|product, add| {
                        column_sites.contains(&product)
                            && matrix_reuses[add].is_some_and(|proof| proof.operand == 0)
                    },
                    &source_available, &can_resume,
                );
                let updates = super::numeric_matrices::outer_updates::OuterUpdates::derive_all(
                    prepared, actions, layout, &owner_flow, compiler_inputs, &columns, &available, &can_resume,
                );
                (updates, columns)
            };
            let grams = if observe {
                Vec::new()
            } else {
                super::numeric_matrices::selected_gram::SelectedGram::derive_all(
                    prepared, &flow, actions, layout, &owner_flow, &right_grams,
                    &source_available, &can_resume,
                )
            };
            let triangles = if observe {
                Vec::new()
            } else {
                super::numeric_matrices::triangular_product::TriangularProduct::derive_all(
                    prepared, &flow, actions, layout, &owner_flow, compiler_inputs,
                    &available, &can_resume,
                )
            };
            (sums, scaling, outer_updates, columns, grams, triangles)
        } else {
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
        };
        let gram_divisions = if worker.is_none() && memory && !partitioned && !is_helper
            && !observe && automatic.is_none() && shared_products.is_none() && phases.is_empty()
        {
            let available = |site| owns_source(site) && cfg_reachable[site]
                && projections.iter().all(|plan| !plan.sites.contains(&site)
                    && plan.preceding.as_ref().is_none_or(|map| !map.sites.contains(&site)));
            let can_resume = |site| owns_source(site) && cfg_reachable[site];
            super::numeric_matrices::gram_division::GramDivision::derive_all(
                prepared, actions, layout, &owner_flow, &product_views, &available, &can_resume,
            )
        } else {
            Vec::new()
        };
        let connected_updates = super::numeric_matrices::connected_outer_products::ConnectedUpdate::derive_all(
            prepared, &flow, layout, &owner_flow, compiler_inputs, &fused_outer_updates, &fused_columns,
        );
        let connected_terminal = if cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().default_call_conv() == cranelift_codegen::isa::CallConv::AppleAarch64
            && matches!(input_ownership, InputOwnership::Ordinary)
            && memory && worker.is_none() && workers.is_empty() && !partitioned && !is_helper && !observe
            && route_sites.is_empty() && !route_locations && shared.classes.is_empty()
            && !use_seed && !compiler_inputs.has_diagnostic_environment()
            && automatic.is_none() && shared_product_entry.is_none() && shadow_entry.is_none()
            && terminal_appends.is_none() && phases.is_empty()
            && let [connected] = connected_updates.as_slice()
        {
            connected.terminal_inputs(plan, &flow, layout, &inputs)
                .map(|input| (connected, input))
        } else {
            None
        };
        let connected_kernel = connected_terminal.as_ref().map(|(connected, _)| {
            connected.define_kernel(module, symbol)
        }).transpose()?;
        let reuse_owned_matrices = !partitioned && !is_helper && automatic.is_none()
            && matrix_reuses.iter().any(Option::is_some);
        let shared_source_allocation_mode = !selected_grams.is_empty()
            || !gram_divisions.is_empty()
            || !triangular_products.is_empty()
            || !connected_updates.is_empty()
            || product_views.values().any(|view| {
                *view == super::numeric_matrices::ProductView::SameSourceRightGram
            });
        let checked_symbol = if matches!(input_ownership, InputOwnership::OwnedFallback) {
            OWNED_ENTRY_FALLBACK
        } else if automatic.is_some() {
            super::numeric_matrices::automatic::DYNAMIC
        } else if terminal_appends.is_some() {
            "mech_compact_closed_checked"
        } else if shadow_entry.is_some() {
            "mech_compact_shadow_replay"
        } else if shared_product_entry.is_some() {
            super::numeric_matrices::shared_products::REPLAY
        } else if connected_terminal.is_some() {
            super::numeric_matrices::connected_outer_products::REPLAY
        } else {
            symbol
        };
        let production_entry = !is_query && shared.bounded.as_ref().is_some_and(|proof| proof.is_production());
        let biased_sites = fused_columns.iter()
            .filter(|column| column.uses_packed_bias())
            .map(|column| column.entry())
            .collect::<BTreeSet<_>>();
        let biased_leaf = if biased_sites.is_empty() {
            None
        } else {
            let name = format!("{checked_symbol}_biased_column_product");
            let id = column_product::declare(module, &name, true)?;
            Some((id, name))
        };
        let mut signature = module.make_signature();
        let arity = 2 + usize::from(memory) + usize::from(recursive);
        signature.params = vec![AbiParam::new(types::I64); arity];
        signature.returns = vec![AbiParam::new(types::I64); 2];
        // Give the independent small-input entry a stable position while other
        // functions change size. Its checked fallback keeps the same signature.
        let early_entry = if let Some(appends) = terminal_appends.as_ref()
            && compiler_inputs
                .var_os("MECH_COMPACT_DEFINE_TERMINAL_ENTRY_FIRST")
                .is_some()
        {
            let checked = module
                .declare_function(checked_symbol, Linkage::Local, &signature)
                .map_err(backend)?;
            let report = appends.define(module, symbol, &signature, checked, shared.checked, production_entry)?;
            Some((checked, report))
        } else {
            None
        };
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        context.func.share_cold_epilogues = worker.is_none()
            && !route_locations
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_COLD_EPILOGUES")
                .is_some();
        let mut fb = FunctionBuilderContext::new();
        let traversal_stage = compiler_inputs.var_os("MECH_COMPACT_SHARE_CHECKED_TRAVERSALS");
        let outline_allowed = worker.is_none()
            && !observe
            && route_sites.is_empty()
            && !route_locations
            && countdowns.is_empty();
        let census_homes = outline_allowed
            .then(|| compiler_inputs.var_os("MECH_COMPACT_DIRECT_SCALAR_HOME_CENSUS"))
            .flatten();
        let direct_homes = outline_allowed
            .then(|| compiler_inputs.var("MECH_COMPACT_DIRECT_SCALAR_HOMES").ok())
            .flatten();
        if census_homes.is_some() && direct_homes.is_some() {
            return Err(backend("use one direct scalar home mode at a time"));
        }
        let forward_empty_source = outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_EMPTY_SOURCE_ROUTES")
                .is_some();
        context.func.forward_spill_reloads = outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_FORWARD_SPILL_RELOADS")
                .is_some();
        context.func.aarch64_prefer_preserved_regs = outline_allowed
            && memory
            && compiler_inputs
                .var_os("MECH_COMPACT_PREFER_PRESERVED_REGS")
                .is_some_and(|scope| scope != "root" || !is_helper);
        context.func.aarch64_share_cold_tails = outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_COLD_TAILS")
                .is_some();
        context.func.aarch64_share_frame_copies = outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_FRAME_COPIES")
                .is_some();
        context.func.aarch64_branch_on_zero = outline_allowed
            && module.isa().name() == "aarch64"
            && compiler_inputs
                .var_os("MECH_COMPACT_BRANCH_ON_ZERO")
                .is_some();
        let vector_facts = outline_allowed
            .then(|| compiler_inputs.var_os("MECH_COMPACT_VECTOR_FACTS"))
            .flatten();
        let mut vector_guards = vector_facts.as_ref().map(|_| Vec::new());
        let outline_traversals = outline_allowed && traversal_stage.is_some();
        // Native-numbered late windows are not valid after physical units change
        // block allocation. Source-numbered controller proofs remain usable.
        let native_windows_allowed = outline_allowed && !partitioned;
        #[cfg(feature = "early-region-emission")]
        let source_controller_windows = outline_allowed
            .then(|| {
                compiler_inputs
                    .var("MECH_COMPACT_SOURCE_CONTROLLER_WINDOWS")
                    .ok()
            })
            .flatten();
        #[cfg(feature = "early-region-emission")]
        let source_continuation_windows = outline_allowed
            .then(|| {
                compiler_inputs
                    .var("MECH_COMPACT_SOURCE_CONTINUATION_WINDOWS")
                    .ok()
            })
            .flatten();
        #[cfg(feature = "early-region-emission")]
        let source_block_report = outline_allowed
            .then(|| compiler_inputs.var_os("MECH_COMPACT_SOURCE_BLOCK_REPORT"))
            .flatten();
        #[cfg(feature = "early-region-emission")]
        let record_source_blocks = source_controller_windows.is_some()
            || source_continuation_windows.is_some()
            || source_block_report.is_some();
        #[cfg(feature = "early-region-emission")]
        let mut boundary_blocks = None;
        let controller_windows = (outline_allowed && memory)
            .then(|| {
                compiler_inputs
                    .var("MECH_COMPACT_SHARE_CONTROLLER_WINDOWS")
                    .ok()
            })
            .flatten();
        let controllers;
        let capacity_growth;
        let row_generators;
        let internal_rows;
        let mut range_runs = Vec::new();
        let mut indexed_scans = Vec::new();
        let borrowed_reshapes;
        let mut traversals = BTreeMap::<_, Vec<_>>::new();
        let mut output_words = 0;
        let mut direct_shadow_returns = Vec::new();
        let mut result_reservation = None;
        let first_rectangle_sites;
        let map_squares;
        let mut indexed_runs;
        let mut gather_folds = Vec::new();
        let inverse_sites;
        let mut outline_packets = BTreeMap::new();
        let mut checked_spans = Vec::new();
        let mut checked_scalar_stores = Vec::new();
        let mut checked_writables = Vec::new();
        let mut inactive_branches = Vec::new();
        let mut checked_reads = Vec::new();
        let mut collection_reads = Vec::new();
        let mut packed_reads = Vec::new();
        let mut span_owner_moves = Vec::new();
        let mut checked_retirements = Vec::new();
        let striped_index = shared.striped_index.as_ref()
            .filter(|_| worker.is_none() && !is_helper && !partitioned && production_entry);
        let prepared_matches = shared.prepared_matches.as_ref()
            .filter(|_| worker.is_none() && !is_helper && !partitioned && production_entry);
        let mut prepared_accesses = Vec::new();
        let mut dot_calls = Vec::new();
        let mut owner_accesses = Vec::new();
        let mut allocation_counts = Vec::new();
        let mut direct_allocation_counts = Vec::new();
        let mut publication_values = None;
        let mut omitted_copy_owners = Vec::new();
        let mut countdown_values = vec![(None, None); countdowns.len()];
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut fb);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            b.seal_block(entry);
            let recursion_refs = super::recursion::declare(module, &mut b, plan)?;
            let remaining_depth = recursive.then(|| b.block_params(entry)[3]);
            let input = b.block_params(entry)[usize::from(memory)];
            let output = b.block_params(entry)[1 + usize::from(memory)];
            let zero = b.ins().iconst(types::I64, 0);
            let mut borrowed_slots = BTreeSet::new();
            if let InputOwnership::Borrowed(replay) = input_ownership {
                let [heap, input, output] = b.block_params(entry) else {
                    return Err(backend("borrowed input entry requires the compact heap ABI"));
                };
                let [heap, input, output] = [*heap, *input, *output];
                let mut owners = zero;
                for &value in &flow.inputs {
                    for &lane in &layout.ty(value).owners {
                        let slot = layout.slot(value) + lane;
                        let index = inputs[&slot];
                        let owner = b.ins().load(types::I64, MemFlags::new(), input, offset(index)?);
                        owners = b.ins().bor(owners, owner);
                        borrowed_slots.insert(slot);
                    }
                }
                let borrowed = b.create_block();
                let owned = b.create_block();
                b.set_cold_block(owned);
                b.ins().brif(owners, owned, &[], borrowed, &[]);
                b.switch_to_block(owned);
                let replay = module.declare_func_in_func(replay, b.func);
                let returned = b.ins().call(replay, &[heap, input, output]);
                let values = b.inst_results(returned).to_vec();
                b.ins().return_(&values);
                b.switch_to_block(borrowed);
            }
            let arrays = if memory {
                let heap = b.block_params(entry)[0];
                let mut arrays = Arrays::new(compiler_inputs, module, &mut b, heap, observe)?;
                if worker.is_none() && !partitioned && !observe && phases.is_empty() {
                    arrays.rows = arrays::Rows::derive(
                        module, &mut b, &arrays, actions, &layout, &flow,
                        &prepared.metadata().numeric_maps.regions,
                    )?;
                }
                if outline_allowed && !partitioned {
                    arrays.inline_small_f64_writes(module, &mut b, plan, actions)?;
                }
                if outline_allowed
                    && let Some(strategy) =
                        compiler_inputs.var_os("MECH_COMPACT_PACK_LE_SCALAR_STORES")
                {
                    use super::le_scalar_stores::Packing;
                    arrays.pack_le_stores = Some(if strategy == "ends" {
                        Packing::Ends
                    } else {
                        Packing::Widths
                    });
                }
                if outline_allowed
                    && let Some(mode) = compiler_inputs.var_os("MECH_COMPACT_SHARE_CAPACITY_GROWTH")
                {
                    use super::array_growth::BackingResults;
                    let combined = compiler_inputs
                        .var("MECH_COMPACT_FUSE_WRITABLE_GROWTH")
                        .ok()
                        .map(|mode| match mode.as_str() {
                            "preserve" => BackingResults::Preserve,
                            "registers" => BackingResults::Registers,
                            "byte-registers" => BackingResults::ByteRegisters,
                            _ => BackingResults::Packet,
                        });
                    arrays.share_capacity_growth(module, &mut b, mode == "preserve", combined)?;
                }
                if outline_allowed
                    && let Some(mode) = compiler_inputs.var_os("MECH_COMPACT_SHARE_INDEXED_STORES")
                {
                    arrays.share_indexed_stores(
                        module,
                        &mut b,
                        layout,
                        actions,
                        &consuming,
                        mode == "complete",
                    )?;
                }
                Some(arrays)
            } else {
                None
            };
            let inverse = super::numeric_matrices::inverse::Pairs::derive(
                module, &mut b, zero, prepared, &flow, layout, actions, &owner_flow, &phases,
                &product_views, worker.is_none() && !partitioned,
            )?;
            inverse_sites = inverse.sites().collect::<BTreeSet<_>>();
            let source_allocations = (reuse_owned_matrices || shared_source_allocation_mode
                || !fused_outer_updates.is_empty() || !fused_columns.is_empty()).then(|| {
                super::arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)
            }).transpose()?.map(|id| module.declare_func_in_func(id, b.func));
            let right_loan = source_allocations.filter(|_| shared_source_allocation_mode).map(|mode| {
                // Heap mode remains fixed from the producer to the consumer.
                let heap = arrays.as_ref().expect("right-transpose heap").heap;
                let call = b.ins().call(mode, &[heap]);
                let bounded = b.inst_results(call)[0];
                b.ins().icmp_imm(IntCC::Equal, bounded, 0)
            });
            let histogram = shared
                .histogram
                .map(|id| module.declare_func_in_func(id, b.func));
            let classified_histogram = shared
                .classified_histogram
                .map(|id| module.declare_func_in_func(id, b.func));
            let scalar_division = division_function
                .map(|id| module.declare_func_in_func(id, b.func));
            let column_product = column_function.map(|id| module.declare_func_in_func(id, b.func));
            let biased_column_product = biased_leaf.as_ref()
                .map(|(id, _)| module.declare_func_in_func(*id, b.func));
            let scalar_math: BTreeMap<_, _> = shared
                .scalar_math
                .iter()
                .map(|(&operation, &id)| (operation, module.declare_func_in_func(id, b.func)))
                .collect();
            let class_proofs = shared
                .classes
                .iter()
                .filter(|p| owns_source(p.producer))
                .cloned()
                .collect::<Vec<_>>();
            let classes = super::utf8_classes::State::reserve(&mut b, &class_proofs, &flow);
            // Native partition workers keep their caller-owned inputs.
            let reusable_owners = worker.is_none().then_some(&owner_flow);
            // A checked collection charges visits at its certified cursor.
            // An independent whole-map helper would add an unbound cycle.
            // As for a closed projection, keep this header with its owner.
            let cursor = shared.bounded.as_ref().filter(|p| p.is_collection());
            let owns_specialized_map = |site| {
                cursor.and_then(|p| p.header(site)).is_some()
                    || projections.iter().any(|group| {
                        group.sites.contains(&site)
                            || group
                                .preceding
                                .as_ref()
                                .is_some_and(|map| map.sites.contains(&site))
                    })
            };
            #[cfg(feature = "early-region-emission")]
            let mut collections = if let Some(unit) = unit {
                Collections::new_scoped(
                    &mut b,
                    prepared,
                    &layout,
                    reusable_owners,
                    zero,
                    |id| unit.owns_iteration(id),
                    |id| unit.owns_collection(id),
                    owns_specialized_map,
                )?
            } else {
                Collections::new(&mut b, prepared, &layout, reusable_owners, zero, owns_specialized_map)?
            };
            #[cfg(not(feature = "early-region-emission"))]
            let mut collections = Collections::new(
                &mut b, prepared, &layout, reusable_owners, zero, owns_specialized_map,
            )?;
            let filtered_folds = if (worker.is_none() || recursive) && memory && !partitioned && !is_helper
                && !arrays.as_ref().unwrap().observes_source_work() {
                let input = super::indexed::Input {
                    plan, layout, flow: &flow, owners: &owner_flow, actions, initial: &initial,
                };
                super::indexed::Fusion::derive(&input, &mut b)
            } else {
                super::indexed::Fusion::default()
            };
            #[cfg(feature = "early-region-emission")]
            let region_packets = unit
                .filter(|u| !u.helper && !share_source_packets)
                .map(|u| u.split.reserve(&mut b))
                .transpose()?;
            if worker.is_none() && !partitioned {
                collections.bind_repeated_input(&mut b, prepared, &flow, zero);
            }
            internal_rows = arrays.as_ref().and_then(|a| a.rows.as_ref()).map(arrays::Rows::summary);
            map_squares = if phases.is_empty() {
                collections.bind_squares(&mut b, prepared, &square_folds)
            } else {
                BTreeMap::new()
            };
            row_generators = collections.row_generator_summary(prepared);
            borrowed_reshapes = if observe { Vec::new() } else { collections.borrowed_reshape_summary() };
            for (&site, view) in &mut product_views {
                if let super::numeric_matrices::ProductView::SameSourceGram { diagonal_fill } = view {
                    *diagonal_fill = collections.gram_diagonal_fill(site);
                }
            }
            let reuse_state = overwrite_reuse
                .iter()
                .map(|proof| super::overwrite_reuse::State::declare(module, &mut b, proof, zero))
                .collect::<Result<Vec<_>, _>>()?;
            let shadow_replay: BTreeMap<_, _> = emitted_phases.iter()
                .filter(|phase| phase.has_shadow())
                .map(|phase| {
                    let variable = b.declare_var(types::I64);
                    b.def_var(variable, zero);
                    (phase.header, variable)
                })
                .collect();
            let phase_packets = phase_geometry
                .map(|geometry| {
                    #[cfg(feature = "early-region-emission")]
                    if let Some(words) = unit
                        .filter(|u| u.helper)
                        .and_then(|u| u.split.output_scratch())
                    {
                        return geometry.reserve_with_output(&mut b, output, words);
                    }
                    geometry.reserve(&mut b)
                })
                .transpose()?;
            let transfer_observer = phases::observer(module, &mut b, observe)?;
            let route_observer = phases::observer(module, &mut b, !route_sites.is_empty())?;
            let overwrite_reuse_observer = phases::observer(
                module,
                &mut b,
                !overwrite_reuse.is_empty()
                    && compiler_inputs
                        .var_os("MECH_COMPACT_REUSE_CENSUS")
                        .is_some(),
            )?;
            let mut slots = BTreeSet::new();
            for (value, ty) in layout.types.iter().enumerate() {
                slots.extend(layout.base[value]..layout.base[value] + ty.words);
            }
            #[cfg(feature = "early-region-emission")]
            if let Some(unit) = unit {
                slots = unit.unit().words.clone();
            }
            let initialize = |b: &mut FunctionBuilder<'_>, slot| {
                #[cfg(feature = "early-region-emission")]
                if unit.is_some_and(|u| u.helper && u.split.zero_inputs.contains(&slot)) {
                    return Ok(Some(zero));
                }
                let value = if borrowed_slots.contains(&slot) { zero } else if let Some(&at) = inputs.get(&slot) {
                    if ((shared.production.is_some() || production_entry) && !is_helper)
                        || is_query && at < 2 * super::layout::ARRAY_WORDS
                    {
                        // The adapter and the private query producer give
                        // both borrowed rows fixed geometry and no owner.
                        match at % 6 {
                            super::layout::ARRAY_OWNER => return Ok(Some(zero)),
                            super::layout::ARRAY_ROWS => return Ok(Some(b.ins().iconst(types::I64, 1))),
                            _ => {}
                        }
                    }
                    let value = b.ins().load(types::I64, MemFlags::new(), input, offset(at)?);
                    if (shared.production.is_some() || production_entry) && !is_helper {
                        let ValueDef::Result(inst, _) = b.func.dfg.value_def(value) else {
                            unreachable!("compact packet load definition")
                        };
                        b.func.set_srcloc(inst, ProductionRole::LoanLoad.location(at));
                    }
                    value
                } else if let Some(initial) = initial.get(&slot) {
                    match initial {
                        Initial::Bits(n) => b.ins().iconst(types::I64, *n as i64),
                        Initial::Table(id) => {
                            let global = module.declare_data_in_func(*id, b.func);
                            b.ins().global_value(types::I64, global)
                        }
                    }
                } else {
                    zero
                };
                // Zero is only a backend SSA seed. Flow independently proves that
                // every reached source read has an actual input/constant/definition.
                Ok(Some(value))
            };
            let literals = (direct_literals && outline_allowed)
                .then(|| scalar_literal_slots(plan, layout, &flow, &inputs, initial))
                .filter(|literals| !literals.is_empty());
            let f64_homes = (outline_allowed
                && memory
                && !partitioned
                && !is_helper
                && plan.iterations().iter().any(|iteration| matches!(iteration, Loop::Tail(_))))
                .then(|| layout.f64_slots())
                .filter(|homes| !homes.is_empty());
            let mut words = if let Some(literals) = &literals {
                eprintln!("compact-stage: direct scalar literals={}", literals.len());
                Words::new_with_entry_literals(
                    &mut b,
                    zero,
                    CodePlan::Program(prepared),
                    slots,
                    initialize,
                    literals,
                )?
            } else if let Some(homes) = &f64_homes {
                // Keep scalar recurrence values in floating SSA. The words
                // facade preserves raw bits at the input and result boundaries.
                Words::new_with_f64_homes(
                    &mut b,
                    zero,
                    CodePlan::Program(prepared),
                    slots,
                    homes,
                    initialize,
                )?
            } else {
                Words::new_with_regions_and_initial(
                    &mut b,
                    zero,
                    CodePlan::Program(prepared),
                    slots,
                    initialize,
                    |_| MemFlags::new(),
                )?
            };
            if worker.is_none() && memory && !partitioned && !is_helper
                && automatic.is_none() && shared_products.is_none()
                && compiler_inputs.var("MECH_COMPACT_METAL_GRIDS").as_deref() != Ok("1")
            {
                collections.track_grid_bounds(&mut b, prepared, &layout, &mut words, &owner_flow);
            }
            let mut promote_homes = direct_homes.is_some();
            if census_homes.is_some() || direct_homes.is_some() {
                #[cfg(feature = "early-region-emission")]
                let eligibility_inputs = if unit.is_some() {
                    &source_inputs
                } else {
                    &inputs
                };
                #[cfg(not(feature = "early-region-emission"))]
                let eligibility_inputs = &inputs;
                let mut eligible =
                    single_definition_scalar_homes(layout, &flow, eligibility_inputs, initial);
                if compiler_inputs
                    .var_os("MECH_COMPACT_PROVE_NONOWNER_FIELDS")
                    .is_some()
                {
                    eligible.extend(nonowner_field_homes(
                        layout,
                        &flow,
                        eligibility_inputs,
                        initial,
                    ));
                }
                let selected = if let Some(request) = &direct_homes {
                    let selected = request
                        .split(',')
                        .map(str::parse::<usize>)
                        .collect::<Result<BTreeSet<_>, _>>()
                        .map_err(backend)?;
                    if production_entry && !selected.is_subset(&eligible) {
                        let admitted = selected.intersection(&eligible).copied().collect::<BTreeSet<_>>();
                        // These positions were profiled on another source
                        // geometry. Inspect the overlapping homes with the
                        // ordinary SSA definitions still active.
                        promote_homes = false;
                        eprintln!(
                            "compact-stage: checking {} of {} configured scalar homes as ordinary SSA",
                            admitted.len(), selected.len(),
                        );
                        admitted
                    } else if !selected.is_subset(&eligible) {
                        return Err(backend(
                            "direct scalar home request exceeds typed source eligibility",
                        ));
                    } else {
                        selected
                    }
                } else {
                    eligible
                };
                #[cfg(feature = "early-region-emission")]
                let selected = if let Some(unit) = unit {
                    selected
                        .intersection(&unit.unit().words)
                        .copied()
                        .filter(|slot| !is_helper || !inputs.contains_key(slot))
                        .collect()
                } else {
                    selected
                };
                words.track_direct_homes(&selected, promote_homes);
            }
            #[cfg(feature = "early-region-emission")]
            if let Some(unit) = unit.filter(|u| u.helper) {
                unit.split.bind_owner_homes(&mut words, input)?;
            }
            if shared_product_entry.is_none()
                && let (Some(shared), Some(arrays)) = (&shared_products, &arrays)
            {
                shared.emit_inline(
                    module, &mut b, &words, layout, arrays.heap, output,
                    inline_panel.map(|(shape, _)| shape),
                )?;
            }
            if !is_helper && let Some(arrays) = &arrays {
                for &value in &flow.inputs {
                    for &lane in &layout.ty(value).owners {
                        let slot = layout.slot(value) + lane;
                        if owner_flow.live_at_entry(flow.entry, slot) {
                            let owner = words.read(&mut b, slot);
                            arrays.retain(&mut b, owner);
                        } else {
                            // Metadata readers do not acquire backing ownership.
                            // Retirement uses this same source-home liveness; an
                            // unused token would otherwise survive final transfer.
                            words.write(&mut b, slot, zero);
                        }
                    }
                }
            }
            let tail_resumes = (outline_allowed && !partitioned && !is_helper && memory)
                .then(|| super::tail_dispatch::derive(plan, &flow, layout, actions));
            let tail_resume = |site: usize| {
                tail_resumes.as_ref().and_then(|routes| routes[site].as_ref())
            };
            let emitted_successors = |site: usize| {
                tail_resume(site).map_or(cfg_successors[site].as_slice(), |resume| {
                    std::slice::from_ref(&resume.target)
                })
            };
            let direct_tails = (0..actions.len()).filter(|&site| tail_resume(site).is_some()).count();
            if direct_tails != 0 {
                eprintln!("compact literal tail transitions routed: {direct_tails}");
            }
            let blocks = cfg_reachable
                .iter()
                .map(|&yes| yes.then(|| b.create_block()))
                .collect::<Vec<_>>();
            #[cfg(feature = "early-region-emission")]
            if record_source_blocks {
                boundary_blocks = Some(super::source_blocks::SourceBlocks::new(
                    blocks
                        .iter()
                        .enumerate()
                        .map(|(site, block)| {
                            block.filter(|_| owns_source(site)).map(|b| b.as_u32())
                        })
                        .collect(),
                ));
            }
            controllers = controller_windows
                .as_deref()
                .map(|spec| checked_traversals::controller_candidates(spec, &blocks))
                .transpose()?
                .unwrap_or_default();
            let mut source_routes = (0..blocks.len()).collect::<Vec<_>>();
            if forward_empty_source {
                // These entries are used by generated routes or are proof
                // boundaries. Leave each of them as a distinct native block.
                let mut required = BTreeSet::from([cfg_entry]);
                for phase in &phases {
                    required.insert(phase.header);
                    required.extend(phase.destinations());
                }
                for transition in &projections {
                    required.extend([transition.entry, transition.exit]);
                    if let Some(map) = &transition.preceding { required.insert(map.source.source.entry as usize); }
                }
                for sum in &fused_sums {
                    required.extend([sum.entry(), sum.exit()]);
                }
                for scaling in &fused_scaling {
                    required.extend([scaling.entry, scaling.exit]);
                }
                for updates in &fused_outer_updates {
                    required.extend([updates.entry, updates.exit]);
                }
                for updates in &connected_updates {
                    required.extend([updates.entry(), updates.exit()]);
                }
                for column in &fused_columns {
                    required.extend([column.entry(), column.exit()]);
                }
                for gram in &selected_grams {
                    required.extend([gram.entry(), gram.exit]);
                }
                for division in &gram_divisions {
                    required.extend([division.entry(), division.exit()]);
                }
                for product in &triangular_products {
                    required.extend([product.entry(), product.exit]);
                }
                for pack in &packs {
                    required.extend([pack.first, pack.next as usize]);
                }
                for (&header, reduction) in &reductions {
                    required.extend([header, reduction.exit]);
                }
                for chain in &chains {
                    required.extend([chain.first(), chain.exit()]);
                }
                for proof in &overwrite_reuse {
                    required.extend([proof.initialize, proof.clear, proof.exit]);
                }
                for controller in &controllers {
                    required.extend([controller.header, controller.header + controller.span]);
                }

                // Restrict forwarding to ascending jumps. Reverse enumeration
                // resolves complete chains without traversing loops or changing
                // any source edge that carries an owner retirement.
                let mut forwarded = 0usize;
                for site in (0..blocks.len()).rev() {
                    if blocks[site].is_none()
                        || !owns_source(site)
                        || flow.complete[site]
                        || required.contains(&site)
                    {
                        continue;
                    }
                    let block = &plan.blocks()[site];
                    let Term::Scalar(mech_engine::native_artifact::NativeMatchTerminator::Jump(
                        next,
                    )) = block.terminator()
                    else {
                        continue;
                    };
                    let next = next as usize;
                    if next > site
                        && matches!(block.action(), Action::Scalar(Scalar::None))
                        && matches!(actions[site], Recipe::None)
                        && flow.uses[site].is_empty()
                        && flow.defs[site].is_empty()
                        && buffer_results[site].is_none()
                        && transfers[site].is_empty()
                        && owner_flow.retire_after(site).is_empty()
                        && owner_flow.retire_on_edge(site, next).is_empty()
                    {
                        source_routes[site] = source_routes[next];
                        forwarded += 1;
                    }
                }
                eprintln!("compact source empty jumps forwarded: {forwarded}");
            }
            let source_blocks = blocks.iter().flatten().copied().collect::<BTreeSet<_>>();
            let mut remaining = vec![0usize; blocks.len()];
            for site in 0..blocks.len() {
                if cfg_reachable[site] && source_routes[site] == site {
                    for next in emitted_successors(site).iter().copied().collect::<BTreeSet<_>>() {
                        remaining[source_routes[next]] += 1;
                    }
                }
            }
            for phase in &emitted_phases {
                for destination in phase.destinations() {
                    remaining[destination] += 1;
                }
            }
            for transition in &projections {
                remaining[transition.exit] += 1;
                if transition.preceding.is_some() { remaining[transition.entry] += 1; }
            }
            for sum in &fused_sums {
                remaining[sum.exit()] += 1;
            }
            for scaling in &fused_scaling {
                remaining[scaling.exit] += 1;
            }
            for updates in &fused_outer_updates {
                remaining[updates.exit] += 1;
            }
            for updates in &connected_updates {
                remaining[updates.exit()] += 1;
            }
            for column in &fused_columns {
                remaining[column.exit()] += 1;
            }
            for gram in &selected_grams {
                remaining[gram.exit] += 1;
            }
            for division in &gram_divisions {
                remaining[division.exit()] += 1;
            }
            for product in &triangular_products {
                remaining[product.exit] += 1;
            }
            for pack in &packs {
                remaining[pack.next as usize] += 1;
            }
            for reduction in reductions.values() {
                remaining[reduction.exit] += 1;
            }
            for chain in &chains {
                remaining[chain.exit()] += 1;
            }

            for proof in &overwrite_reuse {
                remaining[proof.exit] += 1;
            }
            let first_rectangles = if !partitioned && !is_helper && worker.is_none()
                && workers.is_empty() && route_sites.is_empty() && !route_locations
                && phases.is_empty() && !forward_empty_source
            {
                collections.first_rectangles(prepared, &flow, &owner_flow, &remaining)
            } else {
                Vec::new()
            };
            if let Some(arrays) = arrays.as_ref()
                && first_rectangles.iter().any(|proof| proof.repeated_source_order_query)
            {
                collections.bind_rectangle_source_order(module, &mut b, arrays)?;
                if outline_allowed && module.isa().name() == "aarch64" {
                    // Repeated checked paths can revisit a spill cell whose
                    // word is still held in an allocated integer register.
                    b.func.forward_spill_reloads = true;
                    b.func.forward_jump_arguments = true;
                }
            }
            for proof in &first_rectangles {
                remaining[proof.exit] += 1;
            }
            // Relocating a retain also changes the ownership at intermediate
            // source sites. Restrict it to roots settled by this ordinary CFG.
            let has_specialized_regions = !emitted_phases.is_empty() || !projections.is_empty()
                || !fused_sums.is_empty() || !fused_scaling.is_empty()
                || !fused_outer_updates.is_empty() || !connected_updates.is_empty()
                || !fused_columns.is_empty() || !selected_grams.is_empty()
                || !gram_divisions.is_empty() || !triangular_products.is_empty()
                || !packs.is_empty() || !reductions.is_empty() || !chains.is_empty()
                || !overwrite_reuse.is_empty() || !first_rectangles.is_empty();
            let ordinary_source = outline_allowed && !partitioned
                && workers.is_empty() && !has_specialized_regions && !forward_empty_source;
            let reused_reads = if ordinary_source {
                checked_read_reuse::derive(
                    plan, layout, &flow, actions, &remaining, emitted_successors,
                )
            } else {
                BTreeMap::new()
            };
            if !reused_reads.is_empty() {
                eprintln!("compact checked scalar reads reused: {:?}", reused_reads);
            }
            let projected_owners = if ordinary_source && memory
                && read_borrows.iter().all(Vec::is_empty)
            {
                let routed = tail_resumes.iter().flatten().flatten()
                    .flat_map(|resume| resume.steps.iter().map(|step| step.site))
                    .collect::<BTreeSet<_>>();
                owner_flow.defer_projected_owners(
                    plan, layout, &flow, actions, &transfers, &remaining, &routed,
                )
            } else {
                Default::default()
            };
            if !projected_owners.deferred.is_empty() {
                eprintln!("compact array projections deferred to live edges: {:?}", projected_owners.deferred);
            }
            indexed_runs = if ordinary_source && memory && read_borrows.iter().all(Vec::is_empty) {
                private_indexed_runs::Analysis {
                    plan, layout, flow: &flow, recipes: actions, initial, owners: &owner_flow,
                    square_folds: &square_folds,
                    projected: &projected_owners, transfers: &transfers, consuming: &consuming,
                    buffer_results: &buffer_results, prechange: &retire_before_change,
                }.derive()
            } else {
                BTreeMap::new()
            };
            for run in indexed_runs.values_mut() {
                run.admit_inputs(plan, &flow, &mut b, &words);
            }
            first_rectangle_sites = first_rectangles.iter().map(|proof| proof.header).collect::<Vec<_>>();
            let mut last_layout = None;
            b.ins().jump(blocks[cfg_entry].unwrap(), &[]);
            // A direct tail route can bypass every incoming edge to a source
            // block. Like the entry, these blocks have no pending predecessor
            // to trigger sealing during emission.
            for (site, &block) in blocks.iter().enumerate() {
                if remaining[site] == 0 && source_routes[site] == site && let Some(block) = block {
                    b.seal_block(block);
                }
            }
            seal_auxiliary(&mut b, &source_blocks, entry, None, &mut last_layout);
            // One shared action/settlement implementation serves both the
            // checked source CFG and the short guarded private interval.
            let mut emit_action = |b: &mut FunctionBuilder<'_>,
                                   site: usize,
                                   error: Block,
                                   private: Option<&super::private_chains::Admitted<'_>>,
                                   owner_accesses: &mut Vec<_>,
                                   checked_retirements: &mut Vec<_>|
             -> Result<Option<([Value; 2], [cranelift_codegen::ir::Inst; 2])>, NativeCompileError> {
                if let Some(arrays) = &arrays { arrays.source(site); }
                let block = &plan.blocks()[site];
                if flow.skip_action[site] {
                    return Ok(None);
                }
                let mut span_owners = None;
                let ownership = shared.bounded.as_ref()
                    .filter(|proof| private.is_none() && proof.retires_at(site as u32))
                    .map(|proof| (site as u32, proof.physical_scope(block.iteration())));
                let mut previous = vec![];
                if memory {
                    for &value in &flow.defs[site] {
                        for &lane in &layout.ty(value).owners {
                            // A live scalar field does not keep the old allocation
                            // field live. Dead owners are already zeroed on entry.
                            if !owner_flow.live_at_entry(site, layout.slot(value) + lane) {
                                continue;
                            }
                            previous.push(words.read(b, layout.slot(value) + lane));
                        }
                    }
                }
                let reuse_matrix = source_allocations
                    .filter(|_| reuse_owned_matrices && private.is_none())
                    .zip(matrix_reuses[site].filter(|_| !product_views.contains_key(&site) && !inverse_sites.contains(&site)));
                let result_storage = buffer_results[site].or(
                    reuse_matrix.map(|(_, proof)| proof.storage()),
                );
                let observed_source = if observe {
                    result_storage.map(|(source, destination, allowed)| {
                        (words.read(b, source), destination, allowed)
                    })
                } else {
                    None
                };
                let buffer_source = result_storage
                    .filter(|&(_, _, allowed)| allowed)
                    .map(|(source, destination, _)| (source, destination, words.read(b, source)));
                let emit_aggregate = |b: &mut FunctionBuilder<'_>, action: &Aggregate| {
                    // Snapshot all sources before any overlapping write. Publish
                    // only after the ordinary projection checks and all six writes.
                    let mut facts = Vec::new();
                    for (dst, src) in owner_flow.copy_lanes(site) {
                        if let (Some(to), Some(from)) = (words.view_bound(dst), words.view_bound(src))
                            && super::view_bounds::copies_view(action, layout, dst, src)
                        {
                            facts.push((to, b.use_var(from)));
                        }
                    }
                    aggregates::emit(
                        b, &mut SsaWords(&words), layout, action, error, &mut CheckedGuards,
                    )?;
                    for (to, fact) in facts {
                        b.def_var(to, fact);
                    }
                    Ok::<(), NativeCompileError>(())
                };
                match &actions[site] {
                    Recipe::StringEqual {
                        source,
                        offset,
                        peer,
                        guards,
                        negate,
                        output,
                    } => {
                        let base = layout.slot(source.get());
                        for &(at, ordinal) in guards {
                            let tag = words.read(b, base + at);
                            let valid = b.ins().icmp_imm(IntCC::Equal, tag, i64::from(ordinal));
                            guard(b, valid, error, crate::native_artifact::abi::STATUS_ABI);
                        }
                        let left = [
                            words.read(b, base + offset),
                            words.read(b, base + offset + 1),
                        ];
                        let peer = layout.slot(peer.get());
                        let right = [words.read(b, peer), words.read(b, peer + 1)];
                        let mut value =
                            super::strings::equal(b, left[0], left[1], right[0], right[1]);
                        if *negate {
                            value = b.ins().bxor_imm(value, 1);
                        }
                        words.write(b, layout.slot(output.get()), value);
                    }
                    Recipe::FiniteMatrix { source, output } => {
                        super::numeric_matrices::require_finite(b, &words, layout, *source, error)?;
                        emit_aggregate(b, &Aggregate::Copy { source: *source, output: *output })?;
                    }
                    Recipe::Aggregate(action) => emit_aggregate(b, action)?,
                    Recipe::Length { source, output } => {
                        let value = words.read(b, layout.slot(source.get()) + 1);
                        words.write(b, layout.slot(output.get()), value);
                    }
                    Recipe::Read { output, .. } if reused_reads.contains_key(&site) => {
                        let value = words.read(b, reused_reads[&site]);
                        words.write(b, layout.slot(output.get()), value);
                    }
                    Recipe::Read {
                        source,
                        index,
                        column,
                        output,
                    } => {
                        let base = layout.slot(source.get());
                        let guard_block = b.current_block().unwrap();
                        let selector = words.read(b, layout.slot(index.get()));
                        let index = selector;
                        let element = layout.ty(source.get()).element()?;
                        let stride = element
                            .packed_bytes
                            .ok_or_else(|| backend("compact read lacks packed stride"))?;
                        let rows = words.read(b, base + 3);
                        let columns = words.read(b, base + 4);
                        let length = words.read(b, base + 1);
                        let physical = if let Some(column) = column {
                            let column = words.read(b, layout.slot(column.get()));
                            arrays::cell_ordinal(b, index, column, rows, columns, length, error)
                        } else {
                            let index = b.ins().iadd_imm(index, -1);
                            let valid = b.ins().icmp(IntCC::UnsignedLessThan, index, length);
                            guard(b, valid, error, BOUNDS);
                            super::super::codegen::numeric_words::linear_ordinal(
                                b,
                                index,
                                rows,
                                columns,
                                plan.values()[source.get() as usize].definition().body(),
                            )
                        };
                        let bytes = b.ins().imul_imm(physical, stride as i64);
                        let data = words.read(b, base);
                        let address = b.ins().iadd(data, bytes);
                        let slot = layout.slot(output.get());
                        let read = shared.bounded.as_ref().and_then(|proof| proof.read(site));
                        if read.is_some()
                            || !matches!(element.kind, LayoutKind::Scalar { bytes: 8, float: true, .. })
                            || !words.load_f64_home(b, slot, address)
                        {
                            let values = packed::load(b, address, element)?;
                            if let Some(source) = read {
                                checked_reads.push(ReadAnchor::record(
                                    b, source, private, guard_block, &values, stride,
                                    ReadOperands { data, selector, length, rows, columns, physical },
                                )?);
                            }
                            arrays::write(&words, b, slot, &values);
                        }
                    }
                    Recipe::Buffer {
                        operation,
                        operands,
                        output,
                    } if super::maps::supports(*operation) => super::maps::emit(
                        arrays.as_ref().expect("concrete allocation entry"),
                        b,
                        &words,
                        &layout,
                        consuming[site],
                        *operation,
                        operands,
                        *output,
                        error,
                        endian,
                        histogram,
                        classes
                            .iter()
                            .find(|state| state.proof.producer == site)
                            .map(|state| {
                                (
                                    classified_histogram.expect("proved native classifier"),
                                    state,
                                )
                            }),
                    )?,
                    Recipe::Buffer {
                        operation,
                        operands,
                        output,
                    } => {
                        let location = if let Some(proof) = &shared.bounded {
                            proof.operation(site)
                        } else if shared.checked
                            && *operation == mech_engine::native_artifact::NativeCollectionPrimitive::SequenceAppend
                        {
                            Some(super::checked_entry::resources::append_location(site)?)
                        } else {
                            None
                        };
                        if let Some(location) = location {
                            b.set_srcloc(location);
                        }
                        arrays.as_ref().expect("concrete allocation entry").emit(
                            b,
                            &words,
                            &layout,
                            plan.values()[operands[0].get() as usize]
                                .definition()
                                .body(),
                            consuming[site],
                            &retire_before_change[site],
                            site,
                            private,
                            shared.bounded.as_ref(),
                            shared.production.is_some_and(|proof| proof.joins_at(site)),
                            *operation,
                            operands,
                            *output,
                            &mut checked_spans,
                            &mut checked_reads,
                            &mut checked_scalar_stores,
                            &mut checked_writables,
                            &mut direct_allocation_counts,
                            ownership,
                            checked_retirements,
                            error,
                        )?;
                        if location.is_some() {
                            b.set_srcloc(if route_locations {
                                cranelift_codegen::ir::SourceLoc::new(site as u32)
                            } else {
                                Default::default()
                            });
                        }
                    }
                    Recipe::Numeric {
                        operation,
                        operands,
                        output,
                    } => {
                        let arrays = arrays.as_ref().expect("concrete allocation entry");
                        let paired = inverse.select(b, input, &words, arrays, site, private.is_none())?;
                        super::numeric_matrices::emit(
                            operation,
                            arrays,
                            b,
                            &words,
                            &layout,
                            operands,
                            *output,
                            product_views.get(&site).copied(),
                            right_loan,
                            paired,
                            reuse_matrix.map(|(mode, proof)| (mode, proof.operand)),
                            scalar_division,
                            column_product.filter(|_| column_sites.contains(&site)),
                            error,
                        )?;
                    }
                    Recipe::F64Math { operation, operands, output } => {
                        let args = operands
                            .iter()
                            .map(|value| {
                                let bits = words.read(b, layout.slot(value.get()));
                                b.ins().bitcast(types::F64, MemFlags::new(), bits)
                            })
                            .collect::<Vec<_>>();
                        let call = b.ins().call(scalar_math[operation], &args);
                        let result = b.inst_results(call)[0];
                        let bits = b.ins().bitcast(types::I64, MemFlags::new(), result);
                        words.write(b, layout.slot(output.get()), bits);
                    }
                    Recipe::Pending(_) => {
                        return Err(backend("compact unresolved operation passed preflight"));
                    }
                    Recipe::None => {
                        let push = if matches!(block.action(), Action::CollectionPush { .. }) {
                            shared
                                .bounded
                                .as_ref()
                                .filter(|p| p.is_collection())
                                .and_then(|p| p.operation(site))
                        } else {
                            None
                        };
                        if let Some(location) = push {
                            b.set_srcloc(location);
                        }
                        let handled = if let Some(arrays) = &arrays {
                            previous.extend(collections.begin_owner(b, block.action()));
                            let checked_push = shared.bounded.as_ref()
                                .filter(|_| matches!(block.action(), Action::CollectionPush { .. }))
                                .and_then(|proof| {
                                    let site = proof.direct_writable(site)?;
                                    Some(super::collections::CheckedCollectionPush {
                                        scope: proof.physical_scope(block.iteration()),
                                        append: arrays::CheckedAppend { site, writables: &mut checked_writables, stores: &mut checked_scalar_stores },
                                        owners: owner_accesses,
                                        retirements: checked_retirements,
                                    })
                                });
                            collections.action(
                                b,
                                &words,
                                &layout,
                                arrays,
                                plan,
                                block.action(),
                                error,
                                checked_push,
                                shared.bounded.as_ref().filter(|proof| proof.is_production()).map(|sites| {
                                    super::collections::CheckedCollectionRead { site, sites, prepared, reads: &mut collection_reads }
                                }),
                            )?
                        } else {
                            false
                        };
                        if push.is_some() {
                            b.set_srcloc(if route_locations {
                                cranelift_codegen::ir::SourceLoc::new(site as u32)
                            } else {
                                Default::default()
                            });
                        }
                        if !handled {
                            match block.action() {
                                Action::Scalar(Scalar::None) => {}
                                Action::RecursiveCall { frame, operands, output } => {
                                    super::recursion::emit(
                                        b, &words, layout, arrays.as_ref().expect("recursive heap"),
                                        recursion_refs[&frame.entry()], remaining_depth, frame, operands,
                                        *output, error,
                                    )?;
                                }
                                Action::Scalar(Scalar::Primitive {
                                    op,
                                    operands,
                                    output,
                                }) => {
                                    let args = operands
                                        .iter()
                                        .map(|v| words.read(b, layout.slot(v.get())))
                                        .collect::<Vec<_>>();
                                    let value = primitive(b, *op, &args, error);
                                    words.write(b, layout.slot(output.get()), value);
                                }
                                Action::Initialize { iteration } | Action::Latch { iteration } => {
                                    let Loop::Tail(tail) = &plan.iterations()[*iteration as usize]
                                    else {
                                        return Err(backend(
                                            "compact loop source lost checked tail kind",
                                        ));
                                    };
                                    let source =
                                        if matches!(block.action(), Action::Initialize { .. }) {
                                            tail.seed()
                                        } else {
                                            tail.next()
                                        };
                                    emit_aggregate(b, &Aggregate::Copy {
                                        source,
                                        output: tail.carrier(),
                                    })?;
                                }
                                _ => return Err(backend("compact action has no native recipe")),
                            }
                        }
                    }
                }
                if let (Some(observer), Some((source, destination, allowed))) =
                    (transfer_observer, observed_source)
                {
                    let result = words.read(b, destination);
                    let present = b.ins().icmp_imm(IntCC::NotEqual, source, 0);
                    let same = b.ins().icmp(IntCC::Equal, source, result);
                    let same = b.ins().band(same, present);
                    let owned_result = b.ins().icmp_imm(IntCC::NotEqual, result, 0);
                    let inspect = b.create_block();
                    let join = b.create_block();
                    b.append_block_param(join, types::I64);
                    b.ins().brif(present, inspect, &[], join, &[zero.into()]);
                    b.switch_to_block(inspect);
                    let refs = b.ins().load(types::I64, MemFlags::new(), source, 0);
                    b.ins().jump(join, &[refs.into()]);
                    b.switch_to_block(join);
                    let refs = b.block_params(join)[0];
                    let unique = b.ins().icmp_imm(IntCC::Equal, refs, 1);
                    let mut event = b.ins().iconst(
                        types::I64,
                        (site as u64
                            | (1 << 55)
                            | (u64::from(consuming[site] || reuse_matrix.is_some()) << 54)
                            | (u64::from(allowed) << 53)) as i64,
                    );
                    for (bit, value) in
                        [(40, same), (41, present), (42, owned_result), (43, unique)]
                    {
                        let value = b.ins().uextend(types::I64, value);
                        let value = b.ins().ishl_imm(value, bit);
                        event = b.ins().bor(event, value);
                    }
                    let selected = b.ins().iconst(types::I64, 1);
                    b.ins()
                        .call(observer, &[arrays.as_ref().unwrap().heap, event, selected]);
                }
                if let Some(arrays) = &arrays {
                    let fresh_join = shared.production.is_some_and(|proof| proof.joins_at(site));
                    // Shared aggregate emission has completed every guard and read
                    // before overwriting destinations. Transfer only now, so source
                    // failures preserve the original held references and outputs.
                    for &(destination, source) in &transfers[site] {
                        if let Some(observer) = transfer_observer {
                            let owner = words.read(b, destination);
                            let nonnull = b.ins().icmp_imm(IntCC::NotEqual, owner, 0);
                            let selected = b.ins().uextend(types::I64, nonnull);
                            let at = b.ins().iconst(types::I64, (site as u64 | (1 << 61)) as i64);
                            b.ins().call(observer, &[arrays.heap, at, selected]);
                        }
                        words.write(b, source, zero);
                    }
                    for &value in &flow.defs[site] {
                        for &lane in &layout.ty(value).owners {
                            let slot = layout.slot(value) + lane;
                            // A successful compact callee has already transferred
                            // one owned reference for each result owner lane.
                            if matches!(block.action(), Action::RecursiveCall { .. }) {
                                continue;
                            }
                            if read_borrows[site].contains(&slot) {
                                // Keep the aggregate words and its guards. The
                                // exact source home owns this checked-read span.
                                words.write(b, slot, zero);
                                continue;
                            }
                            if projected_owners.deferred.get(&site) == Some(&slot) {
                                words.write(b, slot, zero);
                                continue;
                            }
                            if !transfers[site]
                                .iter()
                                .any(|&(destination, _)| destination == slot)
                            {
                                if owner_flow.unused_copy_owner(site, slot) {
                                    // The checked aggregate has completed. Its
                                    // scalar metadata is retained, but no reached
                                    // continuation or current output reads this
                                    // allocation. Do not acquire then immediately
                                    // retire an otherwise unobserved reference.
                                    omitted_copy_owners.push((site, slot));
                                    if let Some(observer) = transfer_observer {
                                        let owner = words.read(b, slot);
                                        let nonnull = b.ins().icmp_imm(IntCC::NotEqual, owner, 0);
                                        let selected = b.ins().uextend(types::I64, nonnull);
                                        let at = b
                                            .ins()
                                            .iconst(types::I64, (site as u64 | (1 << 56)) as i64);
                                        b.ins().call(observer, &[arrays.heap, at, selected]);
                                    }
                                    words.write(b, slot, zero);
                                    continue;
                                }
                                let owner = words.read(b, slot);
                                if let Some((source_slot, destination, source_owner)) =
                                    buffer_source.filter(|&(_, destination, _)| !fresh_join && destination == slot)
                                {
                                    debug_assert_eq!(destination, slot);
                                    // All original buffer checks and result writes
                                    // have succeeded. The SAME owner can receive
                                    // this held, now-dead source reference. Shared
                                    // backing needs no extra uniqueness condition.
                                    let same = b.ins().icmp(IntCC::Equal, source_owner, owner);
                                    let acquire = b.ins().select(same, zero, owner);
                                    let observe_append = private.is_none() && !flow.complete[site]
                                        && shared.bounded.as_ref().is_some_and(|proof| proof.moves_append_owner(site))
                                        && owner_flow.retire_after(site).as_slice() == [source_slot];
                                    if observe_append {
                                        let [load, store, ..] = super::checked_entry::production_marks::span_owner(site as u32)
                                            .ok_or_else(|| super::checked_entry::invalid("append owner site exceeds its marker range"))?;
                                        let retain = arrays.retain_with_locations(b, acquire, Some([load, store]));
                                        span_owners = Some(([source_owner, owner], retain));
                                    } else if let Some((_, scope)) = ownership {
                                        arrays.retain_checked(b, acquire, scope, owner_accesses)?;
                                    } else {
                                        arrays.retain(b, acquire);
                                    }
                                    let remaining = b.ins().select(same, zero, source_owner);
                                    words.write(b, source_slot, remaining);
                                    if let Some(observer) = transfer_observer {
                                        let present =
                                            b.ins().icmp_imm(IntCC::NotEqual, source_owner, 0);
                                        let moved = b.ins().band(same, present);
                                        let moved = b.ins().uextend(types::I64, moved);
                                        let at = b
                                            .ins()
                                            .iconst(types::I64, (site as u64 | (1 << 51)) as i64);
                                        b.ins().call(observer, &[arrays.heap, at, moved]);
                                    }
                                } else {
                                    let allocation = shared.bounded.as_ref().and_then(|proof| proof.allocation(site));
                                    if let Some(allocation) = allocation {
                                        arrays.retain_allocation(b, owner, allocation);
                                    } else if let Some((_, scope)) = ownership {
                                        arrays.retain_checked(b, owner, scope, owner_accesses)?;
                                    } else {
                                        arrays.retain_marked(b, owner, fresh_join.then_some(ProductionRole::Adopt));
                                    }
                                }
                            }
                        }
                    }
                    for owner in previous {
                        if let Some(origin) = ownership {
                            arrays.release_checked(b, owner, error, origin, checked_retirements)?;
                        } else {
                            arrays.release(b, owner, error);
                        }
                    }
                }
                if let Some(arrays) = &arrays
                    && let Some(owner) = collections.finish_owner(b, block.action())
                {
                    if let Some(origin) = ownership {
                        arrays.release_checked(b, owner, error, origin, checked_retirements)?;
                    } else {
                        arrays.release(b, owner, error);
                    }
                }
                Ok(span_owners)
            };
            let mut prepared_state = prepared_matches.map(|matches| matches.state(&mut b));
            eprintln!("compact-stage: source CFG");
            for (site, block) in plan.blocks().iter().enumerate() {
                if site % 4096 == 0 {
                    eprintln!("compact-stage: source site {site}/{}", plan.blocks().len());
                }
                let Some(native) = blocks[site] else { continue };
                #[cfg(feature = "early-region-emission")]
                let auxiliary_start = b.func.dfg.num_blocks();
                if source_routes[site] != site {
                    // Reserve the original unused error-block ID so that later
                    // layout and checked-continuation diagnostics can remap it.
                    b.create_block();
                    #[cfg(feature = "early-region-emission")]
                    if let Some(boundaries) = &mut boundary_blocks {
                        boundaries.record(site, auxiliary_start, b.func.dfg.num_blocks());
                    }
                    continue;
                }
                b.switch_to_block(native);
                if let Some(arrays) = &arrays { arrays.source(site); }
                if let Some((matches, state)) = prepared_matches.zip(prepared_state.as_mut()) {
                    if site == matches.scan.initialize as usize {
                        let heap = arrays.as_ref().ok_or_else(|| backend("prepared match scan lacks its invocation heap"))?.heap;
                        matches.pin(module, &mut b, &words, heap, state)?;
                    } else if site == matches.scan.header as usize {
                        let heap = arrays.as_ref().ok_or_else(|| backend("prepared match scan lacks its invocation heap"))?.heap;
                        matches.apply(module, &mut b, &words, heap, state)?;
                    }
                }
                for ((proof, tail), (rank, seed)) in
                    countdown_tails.iter().zip(&mut countdown_values)
                {
                    if site == tail.initialize() as usize {
                        *seed =
                            Some(words.read(&mut b, layout.slot(tail.seed().get()) + proof.lane));
                    } else if site == tail.header() as usize {
                        *rank = Some(
                            words.read(&mut b, layout.slot(tail.carrier().get()) + proof.lane),
                        );
                    }
                }
                #[cfg(feature = "early-region-emission")]
                if let Some(unit) = unit {
                    if unit.is_call(site) {
                        let exit = unit.split.typed.regions[0].exit;
                        unit.split.emit_call(
                            module,
                            &mut b,
                            &words,
                            arrays.as_ref().map(|a| a.heap),
                            region_packets
                                .as_ref()
                                .or(phase_packets.as_ref())
                                .expect("root region packets"),
                            blocks[source_routes[exit]].unwrap(),
                        )?;
                        remaining[source_routes[exit]] -= 1;
                        if remaining[source_routes[exit]] == 0 {
                            b.seal_block(blocks[source_routes[exit]].unwrap());
                        }
                        seal_auxiliary(&mut b, &source_blocks, entry, None, &mut last_layout);
                        if let Some(boundaries) = &mut boundary_blocks {
                            boundaries.record(site, auxiliary_start, b.func.dfg.num_blocks());
                        }
                        continue;
                    }
                    if unit.is_return(site) {
                        unit.split.emit_return(&mut b, &words, output, zero)?;
                        output_words = unit.split.result_words();
                        seal_auxiliary(&mut b, &source_blocks, entry, None, &mut last_layout);
                        if let Some(boundaries) = &mut boundary_blocks {
                            boundaries.record(site, auxiliary_start, b.func.dfg.num_blocks());
                        }
                        continue;
                    }
                }
                if route_locations {
                    b.set_srcloc(cranelift_codegen::ir::SourceLoc::new(site as u32));
                }
                if route_sites.contains(&site) {
                    let observer = route_observer.expect("diagnostic route observer is declared");
                    let at = b.ins().iconst(types::I64, (site as u64 | (1 << 49)) as i64);
                    let selected = b.ins().iconst(types::I64, 1);
                    let heap = arrays.as_ref().map(|a| a.heap).unwrap_or(zero);
                    b.ins().call(observer, &[heap, at, selected]);
                }
                // Source location is needed only after a reached operation fails.
                // A shared mutable origin home creates hot moves/spills through
                // every successful traversal of this otherwise independent state.
                let error = b.create_block();
                b.append_block_param(error, types::I64);
                b.set_cold_block(error);
                for state in &reuse_state {
                    if state.proof.initialize == site {
                        state.reset(&mut b);
                    }
                    if state.proof.exit == site {
                        state.record_success(&mut b, arrays.as_ref().unwrap().heap);
                    }
                    if state.proof.clear == site {
                        let exit = state.proof.exit;
                        state.emit(
                            &mut b,
                            &words,
                            layout,
                            arrays.as_ref().unwrap(),
                            &owner_flow,
                            blocks[exit].unwrap(),
                            error,
                            overwrite_reuse_observer,
                        );
                        remaining[exit] -= 1;
                        if remaining[exit] == 0 {
                            b.seal_block(blocks[exit].unwrap());
                        }
                    }
                }
                if let Some(phase) = emitted_phases.iter().find(|phase| phase.header == site) {
                    let shadow_return = if worker.is_none() && !partitioned && classes.is_empty() {
                        phases::ShadowReturn::derive(phase, plan, &flow, actions, layout)
                    } else {
                        None
                    };
                    if shadow_return.is_some() {
                        direct_shadow_returns.push(site);
                    }
                    let packets = phase_packets.as_ref().ok_or_else(|| {
                        backend("compact numeric phase lacks shared call storage")
                    })?;
                    let mut outline = if production_entry && !is_helper {
                        let (input, output) = phase.packet_words();
                        packets.local_packets(input, output)
                    } else {
                        None
                    };
                    if let Some(packet) = &mut outline {
                        packet.fixed_replay = phase.fixed_replay();
                        packet.history_fill = phase.history_worker().map(|worker| worker.fill);
                        packet.resumes_source = phase.resumes_source();
                        let iteration = block.iteration().ok_or_else(|| {
                            super::checked_entry::invalid("outlined phase lacks a source iteration")
                        })?;
                        let facts = plan.facts();
                        packet.descendants.extend(plan.iterations().iter().enumerate().filter_map(|(id, child)| {
                            facts.lexical_ancestor(Some(iteration), child.as_ref().parent()).then_some(id as u32)
                        }));
                    }
                    phase.emit(
                        module,
                        &mut b,
                        &words,
                        arrays.as_ref().ok_or_else(|| {
                            backend("compact numeric phase needs concrete storage")
                        })?,
                        packets,
                        &owner_flow,
                        &layout,
                        blocks[phase.exit].unwrap(),
                        &blocks,
                        error,
                        worker.is_none(),
                        production_entry,
                        outline.as_mut(),
                        if production_entry && !is_helper {
                            let source = u32::try_from(site).map_err(|_| {
                                super::checked_entry::invalid("production phase source identity exceeds the plan")
                            })?;
                            let scope = shared.bounded.as_ref().and_then(|bound| bound.physical_scope(block.iteration()));
                            Some(phases::PhaseEffects {
                                site: (source, scope), owners: &mut owner_accesses, retirements: &mut checked_retirements,
                            })
                        } else {
                            None
                        },
                        seeded.get(&site),
                        vector_guards.as_mut(),
                        &collections,
                        shadow_replay.get(&site).copied(),
                        shadow_return.as_ref().map(|proof| (proof, output)),
                    )?;
                    if let Some(outline) = outline {
                        let header = u32::try_from(phase.header).map_err(|_| {
                            super::checked_entry::invalid("production phase header exceeds source range")
                        })?;
                        outline_packets.insert(header, outline);
                    }
                    if outline_traversals && let Some(key) = phase.checked_traversal_key() {
                        traversals
                            .entry(key)
                            .or_default()
                            .push(checked_traversals::Candidate {
                                resume: Some(native),
                                start: b.current_block().expect("checked fallback entry"),
                                exit: blocks[phase.exit].expect("checked continuation"),
                                header: site,
                                origin_base: None,
                                span: phase.exit.saturating_sub(site),
                            });
                    }
                    for destination in phase.destinations() {
                        remaining[destination] -= 1;
                        if remaining[destination] == 0 {
                            b.seal_block(blocks[destination].unwrap());
                        }
                    }
                }
                if let Some(map) = projections.iter().filter_map(|p| p.preceding.as_ref())
                    .find(|m| m.source.source.entry as usize == site)
                {
                    let next = map.source.source.after as usize;
                    map.emit(module, &mut b, &words, layout, arrays.as_ref().expect("concrete storage"),
                        &collections, plan, blocks[next].expect("checked map continuation"), error)?;
                    remaining[next] -= 1;
                    if remaining[next] == 0 { b.seal_block(blocks[next].unwrap()); }
                }
                if let Some(transition) = projections.iter().find(|p| p.entry == site) {
                    transition.emit(module, &mut b, input, &words, layout, arrays.as_ref().expect("concrete storage"),
                        &collections, plan, blocks[transition.exit].expect("transition exit"), error)?;
                    remaining[transition.exit] -= 1;
                    if remaining[transition.exit] == 0 {
                        b.seal_block(blocks[transition.exit].unwrap());
                    }
                }
                if let Some(sum) = fused_sums.iter().find(|sum| sum.entry() == site) {
                    let exit = sum.exit();
                    sum.emit(
                        module, &mut b, &words, layout, arrays.as_ref().expect("sum owns result"),
                        blocks[exit].expect("sum continuation"), error,
                    )?;
                    remaining[exit] -= 1;
                    if remaining[exit] == 0 {
                        b.seal_block(blocks[exit].unwrap());
                    }
                }
                if let Some(scaling) = fused_scaling.iter().find(|scaling| scaling.entry == site) {
                    scaling.emit(
                        &mut b, &words, layout, arrays.as_ref().expect("scaling retains current views"),
                        source_allocations.expect("scaling has a last-use matrix"), right_loan,
                        blocks[scaling.exit].expect("scaling continuation"), error,
                    )?;
                    remaining[scaling.exit] -= 1;
                    if remaining[scaling.exit] == 0 {
                        b.seal_block(blocks[scaling.exit].unwrap());
                    }
                }
                if let Some(updates) = connected_updates.iter().find(|updates| updates.entry() == site) {
                    let exit = updates.exit();
                    updates.emit(
                        module, symbol, &mut b, &words, layout,
                        arrays.as_ref().expect("connected updates own a result"),
                        right_loan.expect("connected updates preserve allocation modes"),
                        connected_kernel,
                        blocks[exit].expect("connected update continuation"), error,
                    )?;
                    remaining[exit] -= 1;
                    if remaining[exit] == 0 {
                        b.seal_block(blocks[exit].unwrap());
                    }
                }
                if let Some(updates) = fused_outer_updates.iter().find(|updates| updates.entry == site) {
                    updates.emit(
                        &mut b, &words, layout, arrays.as_ref().expect("outer updates own a result"),
                        source_allocations.expect("outer updates preserve workspace reservations"),
                        right_loan, blocks[updates.exit].expect("outer update continuation"), error,
                    )?;
                    remaining[updates.exit] -= 1;
                    if remaining[updates.exit] == 0 {
                        b.seal_block(blocks[updates.exit].unwrap());
                    }
                }
                if let Some(column) = fused_columns.iter().find(|column| column.entry() == site) {
                    let exit = column.exit();
                    column.emit(
                        &mut b, &words, layout, arrays.as_ref().expect("column epilogue owns a result"),
                        source_allocations.expect("column epilogue preserves workspace reservations"),
                        right_loan, biased_column_product,
                        blocks[exit].expect("column epilogue continuation"), error,
                    )?;
                    remaining[exit] -= 1;
                    if remaining[exit] == 0 {
                        b.seal_block(blocks[exit].unwrap());
                    }
                }
                if let Some(division) = gram_divisions.iter().find(|division| division.entry() == site) {
                    let exit = division.exit();
                    division.emit(
                        &mut b, &words, layout, arrays.as_ref().expect("Gram division owns a result"),
                        right_loan.expect("Gram division preserves allocation modes"),
                        blocks[exit].expect("Gram division continuation"), error,
                    )?;
                    remaining[exit] -= 1;
                    if remaining[exit] == 0 {
                        b.seal_block(blocks[exit].unwrap());
                    }
                }
                if let Some(gram) = selected_grams.iter().find(|gram| gram.entry() == site) {
                    gram.emit(
                        module, symbol, &mut b, &words, layout,
                        arrays.as_ref().expect("selected Gram owns a result"),
                        right_loan.expect("selected Gram preserves source allocation modes"),
                        blocks[gram.exit].expect("selected Gram continuation"), error,
                    )?;
                    remaining[gram.exit] -= 1;
                    if remaining[gram.exit] == 0 {
                        b.seal_block(blocks[gram.exit].unwrap());
                    }
                }
                if let Some(product) = triangular_products.iter().find(|p| p.entry() == site) {
                    let reservation = product.terminal_reservation(
                        prepared, &flow, layout, &inputs, compiler_inputs,
                    );
                    let kernel_stack = product.emit(
                        module, symbol, &mut b, &words, layout,
                        arrays.as_ref().expect("triangular product owns a result"),
                        right_loan.expect("triangular product preserves source allocation modes"),
                        input, reservation,
                        blocks[product.exit].expect("triangular product continuation"), error,
                    )?;
                    if let Some((request, fields)) = reservation {
                        let mut report = request.summary();
                        report["kernel_stack_bytes"] = kernel_stack.into();
                        report["matrix_fields"] = fields.into();
                        result_reservation = Some(report);
                    }
                    remaining[product.exit] -= 1;
                    if remaining[product.exit] == 0 {
                        b.seal_block(blocks[product.exit].unwrap());
                    }
                }
                // Recursive invocations own an ordinary checked frame. A
                // parallel worker only borrows its parent's inputs.
                if (worker.is_none() || recursive) && memory && !partitioned && !is_helper
                    && !arrays.as_ref().unwrap().observes_source_work()
                    && let Term::TailHeader { iteration, .. } = block.terminator() {
                    let input = super::indexed::Input {
                        plan, layout, flow: &flow, owners: &owner_flow, actions, initial: &initial,
                    };
                    if filtered_folds.reduce(&input, &mut b, &words, iteration) {
                        indexed_scans.push(serde_json::json!({"header":site, "kind":"filtered-extremum"}));
                    } else if let Some(kind) = input.emit_reduction(module, &mut b, &words, iteration)? {
                        indexed_scans.push(serde_json::json!({"header": site, "kind": kind}));
                    }
                }
                if let Some(reduction) = reductions.get(&site) {
                    let retirement_source = shared.bounded.as_ref().filter(|proof| proof.retires_at(site as u32))
                        .map(|proof| (site as u32, proof.physical_scope(block.iteration())));
                    let production_scope = shared.bounded.as_ref().filter(|proof| proof.is_production())
                        .and_then(|proof| proof.production_scope_at(site));
                    if production_entry && production_scope.is_none() {
                        return Err(super::checked_entry::invalid("dot product lacks a production source scope"));
                    }
                    let binding = reduction.emit(
                        module,
                        &mut b,
                        reduction_functions[&reduction.shift()],
                        &words,
                        arrays.as_ref().expect("reduction retains current views"),
                        &owner_flow,
                        transfer_observer,
                        blocks[reduction.exit].expect("reachable reduction exit"),
                        error,
                        retirement_source,
                        production_scope,
                        &mut checked_retirements,
                    )?;
                    dot_calls.extend(binding);
                    remaining[reduction.exit] -= 1;
                    if remaining[reduction.exit] == 0 {
                        b.seal_block(blocks[reduction.exit].unwrap());
                    }
                }
                if let Some(pack) = packs.iter().find(|pack| pack.first == site) {
                    let certified = shared.bounded.as_ref()
                        .map(|reads| SourcePack::from_pack(pack, |site| reads.read(site)))
                        .transpose()?
                        .flatten();
                    let packed = word_packs::emit(
                        module,
                        &mut b,
                        &words,
                        &layout,
                        &owner_flow,
                        arrays.as_ref(),
                        observe,
                        shared.matrix_word.filter(|_| worker.is_none() && memory),
                        pack,
                        certified,
                        plan.values()[pack.source.get() as usize]
                            .definition()
                            .body(),
                        blocks[pack.next as usize].unwrap(),
                        error,
                    )?;
                    packed_reads.extend(packed);
                    remaining[pack.next as usize] -= 1;
                    if remaining[pack.next as usize] == 0 {
                        b.seal_block(blocks[pack.next as usize].unwrap());
                    }
                }
                if let Some(chain) = chains.iter().find(|chain| chain.first() == site) {
                    let ordinary = b.create_block();
                    let owner_effects = shared.bounded.as_ref().filter(|proof| proof.is_production())
                        .map(|proof| (proof.physical_scope(block.iteration()), &mut owner_accesses));
                    let private = chain.admit(&mut b, &words, &layout, ordinary, owner_effects)?;
                    if let Some(observer) = transfer_observer {
                        let at = b.ins().iconst(types::I64, (site as u64 | (1 << 50)) as i64);
                        let selected = b.ins().iconst(types::I64, 1);
                        b.ins()
                            .call(observer, &[arrays.as_ref().unwrap().heap, at, selected]);
                    }
                    let mut failures = Vec::new();
                    for (position, &current) in chain.sites().iter().enumerate() {
                        let failure = b.create_block();
                        b.append_block_param(failure, types::I64);
                        b.set_cold_block(failure);
                        if route_locations {
                            b.set_srcloc(cranelift_codegen::ir::SourceLoc::new(current as u32));
                        }
                        let span_owners = emit_action(&mut b, current, failure, Some(&private), &mut owner_accesses, &mut checked_retirements)?;
                        debug_assert!(span_owners.is_none());
                        let arrays = arrays.as_ref().expect("private interval requires storage");
                        let origin = shared.bounded.as_ref().filter(|proof| proof.retires_at(current as u32))
                            .map(|proof| (current as u32, proof.physical_scope(plan.blocks()[current].iteration())));
                        arrays.retire_checked(
                            &mut b, &words, &owner_flow.retire_after(current), failure, origin, &mut checked_retirements,
                        )?;
                        let next = chain
                            .sites()
                            .get(position + 1)
                            .copied()
                            .unwrap_or(chain.exit());
                        arrays.retire_checked(
                            &mut b, &words, &owner_flow.retire_on_edge(current, next), failure, origin, &mut checked_retirements,
                        )?;
                        failures.push((failure, current));
                    }
                    b.ins().jump(blocks[chain.exit()].unwrap(), &[]);
                    remaining[chain.exit()] -= 1;
                    if remaining[chain.exit()] == 0 {
                        b.seal_block(blocks[chain.exit()].unwrap());
                    }
                    for (failure, current) in failures {
                        b.switch_to_block(failure);
                        let status = b.block_params(failure)[0];
                        let origin = b.ins().iconst(types::I64, current as i64);
                        b.ins().return_(&[status, origin]);
                    }
                    b.switch_to_block(ordinary);
                    if let Some(observer) = transfer_observer {
                        let at = b.ins().iconst(types::I64, (site as u64 | (1 << 50)) as i64);
                        b.ins()
                            .call(observer, &[arrays.as_ref().unwrap().heap, at, zero]);
                    }
                }
                if route_locations {
                    b.set_srcloc(cranelift_codegen::ir::SourceLoc::new(site as u32));
                }
                if let Some(fold) = square_folds.get(&site) {
                    fold.emit(
                        module, &mut b, &words, square_fold_function.expect("declared square fold"),
                        map_squares.get(&site).copied(),
                    );
                }
                if let Some(run) = indexed_runs.get(&site) {
                    run.emit(&mut b, &words);
                }
                let span_owners = emit_action(&mut b, site, error, None, &mut owner_accesses, &mut checked_retirements)?;
                if let Some(index) = striped_index.filter(|index| index.proof.initialize as usize == site) {
                    let heap = arrays.as_ref().ok_or_else(|| backend("striped index lacks its invocation heap"))?.heap;
                    prepared_accesses.push(index.prepare(module, &mut b, &words, heap)?);
                }
                let mut production_header = shared.bounded.as_ref()
                    .filter(|proof| proof.is_production())
                    .and_then(|proof| proof.header(site));
                if flow.complete[site] {
                    let production = shared.production.is_some_and(|proof| proof.publishes_at(site));
                    let mut results = vec![];
                    for &value in &flow.outputs {
                        let base = layout.slot(value);
                        for field in 0..layout.ty(value).words {
                            results.push(words.read(&mut b, base + field));
                        }
                    }
                    let observe_publication = production_entry && !is_helper
                        && shared.production_publication == Some(site);
                    let mut retained_output = None;
                    let mut retired_output = None;
                    if let Some(arrays) = &arrays {
                        for &value in &flow.outputs {
                            for &lane in &layout.ty(value).owners {
                                let owner = words.read(&mut b, layout.slot(value) + lane);
                                if observe_publication {
                                    if lane != super::layout::ARRAY_OWNER || retained_output.is_some() {
                                        return Err(super::checked_entry::invalid("public row has an unexpected owner shape"));
                                    }
                                    retained_output = Some(arrays.retain_publication(&mut b, owner));
                                } else {
                                    arrays.retain_marked(&mut b, owner, production.then_some(ProductionRole::Retain));
                                }
                            }
                        }
                        let slots = owner_flow.retire_after(site);
                        let observe_retirement = observe_publication && slots.len() == 1;
                        let retirement = arrays.retire_at_publication(
                            &mut b, &words, &slots, error, production || observe_retirement,
                        );
                        if observe_retirement {
                            retired_output = retirement;
                        }
                    }
                    let mut publication_stores = Vec::new();
                    for (at, &value) in results.iter().enumerate() {
                        let store = b.ins().store(MemFlags::new(), value, output, offset(at)?);
                        if shared.production_publication == Some(site) {
                            b.func.set_srcloc(store, ProductionRole::Publish.location(at));
                        }
                        if observe_publication {
                            publication_stores.push(store);
                        }
                    }
                    if observe_publication {
                        let no_view = || super::checked_entry::invalid("production publication has no complete view");
                        let words: [Value; 6] = results.as_slice().try_into().map_err(|_| no_view())?;
                        let stores = publication_stores.try_into().map_err(|_| no_view())?;
                        let retained = retained_output.ok_or_else(|| super::checked_entry::invalid(
                            "public row has no current owner retention",
                        ))?;
                        if publication_values.replace((stores, words, retained, retired_output)).is_some() {
                            return Err(super::checked_entry::invalid("production publication has more than one physical packet"));
                        }
                    }
                    output_words = results.len();
                    if let Some(arrays) = &arrays {
                        for state in &classes {
                            state.finish(&mut b, arrays, error);
                        }
                    }
                    b.ins().return_(&[zero, zero]);
                } else {
                    let mut edges = BTreeMap::new();
                    let retirement_source = shared.bounded.as_ref()
                        .filter(|proof| proof.retires_at(site as u32))
                        .map(|proof| (site as u32, proof.physical_scope(block.iteration())));
                    if let Some(arrays) = &arrays {
                        let retired = owner_flow.retire_after(site);
                        if let Some((owners, retain)) = span_owners {
                            let [slot] = retired.as_slice() else {
                                return Err(super::checked_entry::invalid("append transfer lost its old owner slot"));
                            };
                            let site = site as u32;
                            let [_, _, load, store, free] = super::checked_entry::production_marks::span_owner(site)
                                .ok_or_else(|| super::checked_entry::invalid("append owner site exceeds its marker range"))?;
                            let retire = arrays.retire_span_owner(&mut b, &words, *slot, error, [load, store, free]);
                            span_owner_moves.push(super::checked_entry::production_spans::SpanOwners {
                                site, words: owners, retain: retain.map(Some), retire: retire.map(Some),
                            });
                        } else {
                            arrays.retire_checked(
                                &mut b, &words, &retired, error, retirement_source,
                                &mut checked_retirements,
                            )?;
                        }
                        if tail_resume(site).is_none() {
                            for &next in &flow.successors[site] {
                                if !owner_flow.retire_on_edge(site, next).is_empty()
                                    || projected_owners.acquisitions.contains_key(&(site, next))
                                {
                                    edges.entry(next).or_insert_with(|| b.create_block());
                                }
                            }
                        }
                    }
                    let target = |site: u32| {
                        edges.get(&(site as usize)).copied().unwrap_or_else(|| {
                            blocks[source_routes[site as usize]]
                                .expect("proved reachable source successor")
                        })
                    };
                    if let Some(resume) = tail_resume(site) {
                        let arrays = arrays.as_ref().expect("tail route has an owner context");
                        arrays.retire(
                            &mut b, &words, &owner_flow.retire_on_edge(site, resume.latch), error,
                        );
                        let mut failures = Vec::new();
                        for step in &resume.steps {
                            let retire = owner_flow.retire_after(step.site);
                            let edge = owner_flow.retire_on_edge(step.site, step.next);
                            if let Some((output, answer)) = step.answer {
                                let value = b.ins().iconst(types::I64, i64::from(answer));
                                words.write(&mut b, layout.slot(output.get()), value);
                            }
                            if step.site == resume.latch || !(retire.is_empty() && edge.is_empty()) {
                                let fail = b.create_block();
                                b.append_block_param(fail, types::I64);
                                b.set_cold_block(fail);
                                failures.push((step.site, fail));
                                arrays.source(step.site);
                                if step.site == resume.latch {
                                    let span = emit_action(
                                        &mut b, step.site, fail, None,
                                        &mut owner_accesses, &mut checked_retirements,
                                    )?;
                                    if span.is_some() {
                                        return Err(backend("compact tail latch cannot transfer a private span"));
                                    }
                                }
                                arrays.retire(&mut b, &words, &retire, fail);
                                arrays.retire(&mut b, &words, &edge, fail);
                            }
                        }
                        b.ins().jump(blocks[source_routes[resume.target]].unwrap(), &[]);
                        for (origin, fail) in failures {
                            b.switch_to_block(fail);
                            b.seal_block(fail);
                            if !b.is_unreachable() {
                                let status = b.block_params(fail)[0];
                                let origin = b.ins().iconst(types::I64, origin as i64);
                                b.ins().return_(&[status, origin]);
                            }
                        }
                    } else if let Some(proof) = first_rectangles.iter().find(|proof| proof.initialize == site) {
                        let arrays = arrays.as_ref().expect("a rectangular builder owns storage");
                        let complete = b.create_block();
                        let header_error = b.create_block();
                        b.append_block_param(header_error, types::I64);
                        b.set_cold_block(header_error);
                        arrays.source(proof.header);
                        collections.first_rectangle(
                            module, &mut range_runs, &mut b, &words, layout, arrays, prepared, proof, complete, header_error,
                        )?;
                        b.ins().jump(target(proof.header as u32), &[]);
                        b.switch_to_block(complete);
                        arrays.retire(
                            &mut b, &words, &owner_flow.retire_on_edge(proof.header, proof.exit), header_error,
                        );
                        let exit = blocks[proof.exit].expect("proved rectangular continuation");
                        b.ins().jump(exit, &[]);
                        remaining[proof.exit] -= 1;
                        if remaining[proof.exit] == 0 {
                            b.seal_block(exit);
                        }
                        b.switch_to_block(header_error);
                        let status = b.block_params(header_error)[0];
                        let origin = b.ins().iconst(types::I64, proof.header as i64);
                        b.ins().return_(&[status, origin]);
                    } else if let Term::Header {
                        iteration,
                        body,
                        exit,
                    } = block.terminator()
                    {
                        // The production ledger binds the individual reads
                        // and writes of this cursor. Use that checked region
                        // until the word kernel has a selected effect summary.
                        let kernel = word_kernels.iter()
                            .find(|kernel| kernel.proof.iteration == iteration)
                            .filter(|_| !shared.bounded.as_ref().is_some_and(|sites| {
                                sites.has_collection_read(iteration)
                            }));
                        let reuse_pointwise_source = reuse_pointwise_sources
                            && kernel.is_some_and(|kernel| {
                                    let owner = layout.slot(kernel.proof.source)
                                        + super::layout::ARRAY_OWNER;
                                    // The checked collection header is also a
                                    // boundary in the existing read-borrow proof.
                                    // Any other current alias has a counted owner.
                                    owner_flow.live_at_entry(site, owner)
                                        && !owner_flow.live_at_entry(exit as usize, owner)
                                });
                        for state in &classes {
                            if let Some(region) = state.at_header(site) {
                                state.emit_lookup(
                                    &mut b,
                                    &words,
                                    layout,
                                    arrays.as_ref().unwrap(),
                                    &collections,
                                    region,
                                    target(exit),
                                    error,
                                    endian,
                                )?;
                            }
                        }
                        if let Some(worker) = workers.iter().find(|w| w.iteration == iteration) {
                            worker.emit(
                                module,
                                &mut b,
                                &words,
                                layout,
                                arrays.as_ref().unwrap(),
                                &collections,
                                plan,
                                target(exit),
                                error,
                            )?;
                        }
                        if let Some(region) = prepared.metadata().numeric_maps.at_header(site)
                            && region.range
                            && arrays.as_ref().is_some_and(|a| !a.observes_source_work())
                            && let Some(reduction) = &region.reduction
                            && let Term::Scalar(Branch::Jump(next)) =
                                plan.blocks()[reduction.select as usize].terminator()
                            && owns_source(next as usize)
                            && region.sites.iter()
                                .chain(&reduction.finish_path)
                                .chain(&reduction.continuation)
                                .all(|&at| owns_source(at as usize))
                            && let Some(after) = blocks[source_routes[next as usize]]
                        {
                            let retire = owner_flow.retire_bypass(site, next as usize, &[]);
                            collections.ordered_fold(
                                module, &mut b, &words, layout, arrays.as_ref().unwrap(), plan,
                                region, &retire, after, error,
                            )?;
                        }
                        let folded = if (worker.is_none() || recursive) && memory && !partitioned && !is_helper
                            && !arrays.as_ref().unwrap().observes_source_work()
                        {
                            let input = super::indexed::Input {
                                plan, layout, flow: &flow, owners: &owner_flow, actions, initial: &initial,
                            };
                            filtered_folds.filter(
                                &input, module, &mut b, &words, arrays.as_ref().unwrap(), &collections, iteration, error,
                            )?
                        } else { None };
                        let available = |at: usize| {
                            owns_source(at) && cfg_reachable[at]
                                && !product_views.contains_key(&at)
                                && phases.iter().all(|p| !p.destinations().contains(&at) && !p.covers_source(plan, at))
                                && projections.iter().all(|p| !p.sites.contains(&at)
                                    && p.preceding.as_ref().is_none_or(|m| !m.sites.contains(&at)))
                        };
                        let resume = |at: usize| {
                            blocks[source_routes[at]].filter(|&dest| {
                                owns_source(at) && cfg_reachable[at] && !b.is_block_sealed(dest)
                            })
                        };
                        let (tail, pipeline, expansion, fusion) = if folded.is_none() && worker.is_none() && memory && !partitioned && !is_helper
                            && automatic.is_none() && shared_products.is_none()
                            && let Some(region) = collections.linear_region(prepared, site, iteration)
                        {
                            use super::numeric_matrices::range_tail::{Tail, expansion::ExpansionChain, pipeline::Pipeline};
                            let tail = Tail::derive(
                                prepared, region, actions, layout, &owner_flow, &matrix_reuses,
                                available, resume,
                            );
                            let pipeline = if tail.is_none() && !arrays.as_ref().unwrap().observes_source_work() {
                                Pipeline::derive(
                                    prepared, &collections, region, actions, layout, &owner_flow,
                                    &matrix_reuses, available, resume,
                                )
                            } else {
                                None
                            };
                            let expansion = if tail.is_none() && pipeline.is_none()
                                && !arrays.as_ref().unwrap().observes_source_work()
                            {
                                ExpansionChain::derive(
                                    prepared, &collections, region, actions, layout, &owner_flow,
                                    &matrix_reuses, available, resume,
                                )
                            } else {
                                None
                            };
                            let fusion = if tail.is_none() && pipeline.is_none() && expansion.is_none()
                                && !arrays.as_ref().unwrap().observes_source_work()
                            {
                                super::numeric_matrices::range_tail::grid_fusion::Fusion::derive(
                                    prepared, &collections, region, actions, layout, &owner_flow,
                                    &flow, &initial, matches!(compiler_inputs.var("MECH_COMPACT_METAL_GRIDS").as_deref(),Ok("1"|"transfers")),
                                    available, resume,
                                )
                            } else {
                                None
                            };
                            (tail, pipeline, expansion, fusion)
                        } else { (None, None, None, None) };
                        if let Some(width) = folded {
                            indexed_scans.push(serde_json::json!({"header":site, "kind":"filter-fold", "streams":width}));
                        } else if worker.is_none() && memory && !partitioned && !is_helper
                            && !arrays.as_ref().unwrap().observes_source_work() {
                            let input = super::indexed::Input {
                                plan, layout, flow: &flow, owners: &owner_flow, actions, initial: &initial,
                            };
                            if automatic.is_none() && shared_products.is_none()
                                && compiler_inputs.var("MECH_COMPACT_METAL_GRIDS").as_deref() != Ok("1")
                                && let Some(expanded) = super::numeric_matrices::range_tail::grid_fusion::Expanded::derive(
                                    prepared,&collections,&input,iteration,available,resume,
                                )
                            {
                                let stream = expanded.emit(module,&mut b,&words,arrays.as_ref().unwrap(),&collections,layout,iteration,error)?;
                                indexed_scans.push(serde_json::json!({"header":site,"kind":"expanded-grid","stream":stream,"unobserved_fill_sign":expanded.ignores_fill_sign()}));
                            }
                            if automatic.is_none() && shared_products.is_none()
                                && let Some(kind) = input.emit_positions(
                                    module, &mut b, &words, arrays.as_ref().unwrap(),
                                    &collections, iteration, target(exit),
                                )?
                            {
                                indexed_scans.push(serde_json::json!({"header":site,"kind":kind}));
                            }
                            if input.emit_filter(module, &mut b, &words, &collections, iteration)? {
                                indexed_scans.push(serde_json::json!({"header": site, "kind": "stable-filter"}));
                            }
                        }
                        if let Some(grid) = &fusion {
                            collections.bind_grid_input(&mut b, grid, &flow);
                        }
                        if !observe && worker.is_none() && module.isa().name() == "aarch64"
                            && !owns_specialized_map(site)
                            && let Some(map) = super::checked_maps::Map::derive(
                                plan, layout, actions, &owner_flow, &owns_source, iteration,
                            )
                        {
                            if let Some(summary) = map.gather_summary(site) {
                                gather_folds.push(summary);
                            } else {
                                eprintln!("compact checked integer window at header {site}");
                            }
                            collections.checked_map(
                                module, &mut b, &words, layout,
                                arrays.as_ref().expect("checked map has a concrete allocator"),
                                plan, &map, iteration, target(exit), error,
                            )?;
                        }
                        let affine_fill = if !observe && worker.is_none()
                            && module.isa().name() == "aarch64"
                            && !owns_specialized_map(site)
                            && prepared.metadata().numeric_maps.at_header(site).is_some_and(|r| {
                                r.range && r.rectangle.is_none() && r.reduction.is_none()
                            })
                        {
                            super::integer_windows::Fill::derive(
                                plan, layout, actions, &owner_flow, &owns_source, iteration,
                            )
                        } else {
                            None
                        };
                        let control = b.current_block();
                        let materialized = collections.header(
                            module,
                            &mut range_runs,
                            tail.as_ref(),
                            pipeline.as_ref(),
                            expansion.as_ref(),
                            fusion.as_ref(),
                            &mut b,
                            &words,
                            &layout,
                            arrays.as_ref().ok_or_else(|| {
                                backend("compact counted header remains unsupported")
                            })?,
                            prepared,
                            &initial,
                            kernel,
                            affine_fill.as_ref(),
                            reuse_pointwise_source,
                            first_rectangle_sites.contains(&site),
                            cursor.is_some(),
                            shared.bounded.as_ref().and_then(|proof| proof.allocation(site)),
                            &mut allocation_counts,
                            iteration,
                            target(body),
                            target(exit),
                            error,
                        )?;
                        if materialized {
                            // The selected allocation replaces this builder's
                            // loop. Its initialized byte count is verified separately.
                            production_header = None;
                        }
                        if let Some(location) = cursor.and_then(|p| p.header(site)) {
                            let term = b
                                .func
                                .layout
                                .last_inst(control.expect("collection header"))
                                .expect("collection header terminator");
                            b.func.set_srcloc(term, location);
                        }
                    } else {
                        let actual = b.current_block();
                        emit_source_terminator(
                            &mut b,
                            &words,
                            CodePlan::Program(prepared),
                            site,
                            Default::default(),
                            block.terminator(),
                            error,
                            target,
                        );
                        if let Some(proof) = &shared.bounded {
                            if let Some((no, yes)) = proof.inactive_branch(site) {
                                let term = b.func.layout.last_inst(actual.expect("source block"))
                                    .ok_or_else(|| super::checked_entry::invalid("literal token branch has no terminator"))?;
                                inactive_branches.push((term, target(no), target(yes)));
                            }
                            let location =
                                proof.header(site).filter(|_| !proof.is_production()).or_else(|| match block.terminator() {
                                    Term::Scalar(
                                        mech_engine::native_artifact::NativeMatchTerminator::Jump(
                                            to,
                                        ),
                                    ) if !edges.contains_key(&(to as usize)) => {
                                        proof.latch(site, to as usize)
                                    }
                                    _ => None,
                                });
                            if let Some(location) = location {
                                let terminator = b
                                    .func
                                    .layout
                                    .last_inst(actual.expect("source block"))
                                    .expect("source terminator");
                                b.func.set_srcloc(terminator, location);
                            }
                        }
                    }
                    if let Some(arrays) = &arrays {
                        for (next, edge) in edges {
                            b.switch_to_block(edge);
                            let mut retiring = owner_flow.retire_on_edge(site, next);
                            for copy in projected_owners.settle_edge((site, next), &mut retiring) {
                                let owner = words.read(&mut b, copy.source);
                                if copy.transfer {
                                    words.write(&mut b, copy.source, zero);
                                } else {
                                    if let Some(proof) = shared.bounded.as_ref() {
                                        arrays.retain_checked(&mut b, owner, proof.physical_scope(block.iteration()), &mut owner_accesses)?;
                                    } else {
                                        arrays.retain(&mut b, owner);
                                    }
                                }
                                words.write(&mut b, copy.destination, owner);
                            }
                            arrays.retire_checked(
                                &mut b,
                                &words,
                                &retiring,
                                error,
                                retirement_source,
                                &mut checked_retirements,
                            )?;
                            let jump = b.ins().jump(blocks[source_routes[next]].unwrap(), &[]);
                            if let Some(location) = shared
                                .bounded
                                .as_ref()
                                .and_then(|proof| proof.latch(site, next))
                            {
                                b.func.set_srcloc(jump, location);
                            }
                        }
                    }
                }
                if let Some(location) = production_header {
                    // Both the numeric dispatch and its ordinary continuation
                    // belong to this visit. The source backedge reaches
                    // `native` before either alternative can execute.
                    let terminator = b.func.layout.last_inst(native)
                        .ok_or_else(|| super::checked_entry::invalid("empty production loop entry"))?;
                    b.func.set_srcloc(terminator, location);
                }
                b.switch_to_block(error);
                let sealed_error = if outline_allowed {
                    // All branches to this local failure block are known after its
                    // source site has emitted ordinary and specialized edges.
                    b.seal_block(error);
                    Some(error)
                } else {
                    None
                };
                if sealed_error.is_none() || !b.is_unreachable() {
                    let status = b.block_params(error)[0];
                    let at = b.ins().iconst(types::I64, site as i64);
                    b.ins().return_(&[status, at]);
                }
                for next in emitted_successors(site)
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>()
                {
                    let next = source_routes[next];
                    remaining[next] -= 1;
                    if remaining[next] == 0 {
                        b.seal_block(blocks[next].expect("reachable source successor"));
                    }
                }
                seal_auxiliary(
                    &mut b,
                    &source_blocks,
                    entry,
                    sealed_error,
                    &mut last_layout,
                );
                #[cfg(feature = "early-region-emission")]
                if let Some(boundaries) = &mut boundary_blocks {
                    boundaries.record(site, auxiliary_start, b.func.dfg.num_blocks());
                }
            }
            assert!(remaining.iter().all(|&n| n == 0));
            if let Some(folder) = compiler_inputs.var_os("MECH_COMPACT_ROUTE_DUMP") {
                let folder = std::path::PathBuf::from(folder);
                std::fs::create_dir_all(&folder).map_err(backend)?;
                let sites = plan.blocks().iter().enumerate().map(|(site, source)| {
                serde_json::json!({"site":site,"origin":source.origin(),
                    "block":blocks[site].map(|block|block.to_string()),
                    "action":format!("{:?}",source.action()),
                    "recipe":match &actions[site] {
                        Recipe::StringEqual { .. } => "StringEqual".to_owned(),
                        Recipe::Aggregate(a) => format!("{a:?}"),
                        Recipe::Read{source,index,column,output} => format!("Read {source:?} {index:?} {column:?} {output:?}"),
                        Recipe::Length{source,output} => format!("Length {source:?} {output:?}"),
                        Recipe::Buffer{operation,operands,output} => format!("Buffer {operation:?} {operands:?} {output:?}"),
                        Recipe::Numeric{operation,operands,output} => format!("Numeric {operation:?} {operands:?} {output:?}"),
                        Recipe::F64Math{operation,operands,output} => format!("F64{operation:?} {operands:?} {output:?}"),
                        Recipe::FiniteMatrix { source, output } => format!("FiniteMatrix {source:?} {output:?}"),
                        Recipe::Pending(op) => format!("Pending {op:?}"),
                        Recipe::None => "Scalar/control".to_owned(),
                    },
                    "terminator":format!("{:?}",source.terminator()),
                    "uses":flow.uses[site],"defs":flow.defs[site],
                    "retire_after":owner_flow.retire_after(site),
                    "transfer":transfers[site]})
            }).collect::<Vec<_>>();
                let values = layout
                    .types
                    .iter()
                    .enumerate()
                    .map(|(value, ty)| {
                        serde_json::json!({"value":value,"base":layout.base[value],
                    "type":ty.summary(),"words":ty.words,"owners":ty.owners})
                    })
                    .collect::<Vec<_>>();
                let data = serde_json::json!({"sites":sites,"values":values,
                "iterations":format!("{:#?}",plan.iterations())});
                std::fs::write(
                    folder.join("source-cfg.json"),
                    serde_json::to_vec_pretty(&data).map_err(backend)?,
                )
                .map_err(backend)?;
            }
            if words.attempted_literal_write() {
                return Err(backend("native lowering wrote an admitted entry literal"));
            }
            eprintln!("compact-stage: finalize SSA");
            capacity_growth = arrays.and_then(|arrays| arrays.capacity_growth);
            if let Some(state) = prepared_state {
                prepared_accesses.extend(state.bindings);
            }
            b.finalize();
            if census_homes.is_some() || direct_homes.is_some() {
                let proof = words.prove_tracked_homes(&context.func);
                let admitted = proof.iter().filter(|home| home.admitted).count();
                eprintln!("compact direct scalar homes: {admitted}/{}", proof.len());
                if let Some(path) = &census_homes {
                    let bytes = serde_json::to_vec(&proof).map_err(backend)?;
                    std::fs::write(path, bytes).map_err(backend)?;
                }
                if promote_homes && admitted != proof.len() {
                    let rejected = proof
                        .iter()
                        .filter(|home| !home.admitted)
                        .map(|home| home.slot);
                    return Err(backend(format!(
                        "direct scalar home lowering did not prove homes {:?}",
                        rejected.collect::<Vec<_>>()
                    )));
                }
            }
        }
        #[cfg(feature = "early-region-emission")]
        if let Some(folder) = &source_block_report {
            let folder = std::path::PathBuf::from(folder);
            std::fs::create_dir_all(&folder).map_err(backend)?;
            let report = boundary_blocks
                .as_ref()
                .expect("requested source block map")
                .summary();
            std::fs::write(
                folder.join(format!("{symbol}.json")),
                serde_json::to_vec_pretty(&report).map_err(backend)?,
            )
            .map_err(backend)?;
        }
        #[cfg(feature = "early-region-emission")]
        let source_families = |specification: &str| -> Result<
            Vec<Vec<checked_traversals::Candidate>>,
            NativeCompileError,
        > {
            let families = boundary_blocks
                .as_ref()
                .expect("requested source block map")
                .windows(specification)
                .map_err(backend)?;
            let base = plan
                .blocks()
                .len()
                .checked_mul(if is_helper { 3 } else { 2 })
                .ok_or_else(|| backend("source window identity overflows"))?;
            Ok(families
                .into_iter()
                .map(|family| {
                    family
                        .into_iter()
                        .map(|window| checked_traversals::Candidate {
                            start: cranelift_codegen::ir::Block::from_u32(window.entry),
                            exit: cranelift_codegen::ir::Block::from_u32(window.exit),
                            resume: None,
                            header: base + window.ordinal,
                            origin_base: Some(window.origin),
                            span: 0,
                        })
                        .collect()
                })
                .collect())
        };
        let marked_latches = shared.bounded.as_ref().filter(|proof| proof.is_production())
            .map(|proof| super::checked_entry::resources::MarkedLatches::observe(&mut context, proof));
        if let Some(growth) = capacity_growth {
            let (standalone, combined, acquisitions) = growth.replace(&mut context.func);
            for span in &mut checked_spans {
                span.share_writable(&acquisitions);
            }
            for writable in &mut checked_writables {
                writable.share(&acquisitions);
            }
            if standalone + combined != 0 {
                context.flowgraph();
                context
                    .eliminate_unreachable_code(module.isa())
                    .map_err(backend)?;
            }
            eprintln!(
                "compact scalar array growth sites shared: {standalone}, backing: {combined}"
            );
        }
        if let Some(folder) = compiler_inputs.var_os("MECH_COMPACT_ROUTE_DUMP") {
            let folder = std::path::PathBuf::from(folder);
            std::fs::write(folder.join("before-cleanup.clif"), context.func.to_string())
                .map_err(backend)?;
            context.set_disasm(true);
        }
        context.verify(module.isa()).map_err(backend)?;
        // Drop retired SSA IDs before value-indexed cleanup unless the checked
        // Tail verifier still holds the emitter's exact rank and seed values.
        eprintln!(
            "compact-stage: compact values before={}",
            context.func.dfg.num_values()
        );
        // A source read can disappear only under its explicit, still-live
        // packed replacement. Keep the scalar annotations for every other route.
        let mut fused_reads = BTreeSet::new();
        if !packed_reads.is_empty() {
            let control = ReadControl::new(&context.func);
            for pack in &packed_reads {
                if pack.scalar_fallback {
                    continue;
                }
                for member in &pack.source.members {
                    let mut donor = checked_reads.iter().filter(|read| {
                        read.is_replaced_by(&context.func, &control, *member)
                    });
                    let read = donor.next().ok_or_else(|| {
                        super::checked_entry::invalid("packed read lost an eliminated scalar member")
                    })?;
                    if donor.next().is_some() || !fused_reads.insert(read.inst()) {
                        return Err(super::checked_entry::invalid("packed read scalar member is ambiguous"));
                    }
                }
            }
        }
        let packed_reads = packed_reads.into_iter().map(|pack| pack.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let checked_reads = checked_reads.into_iter().filter(|read| !fused_reads.contains(&read.inst()))
            .map(|read| read.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let mut checked_scalar_owners = Vec::new();
        for owners in span_owner_moves {
            if shared.bounded.as_ref().is_some_and(|proof| proof.span(owners.site as usize).is_some()) {
                super::checked_entry::production_spans::SpanAnchor::bind_owners(&mut checked_spans, owners)?;
            } else {
                let owners = owners.before_compaction(&context.func)
                    .ok_or_else(|| super::checked_entry::invalid("scalar append lost the two current owner words"))?;
                checked_scalar_owners.push(owners);
            }
        }
        let checked_spans = checked_spans.into_iter().map(|span| span.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let checked_scalar_stores = checked_scalar_stores.into_iter()
            .map(|store| store.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let checked_writables = checked_writables.into_iter()
            .map(|row| row.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let owner_accesses = owner_accesses.into_iter().map(|owner| owner.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let checked_retirements = checked_retirements.into_iter()
            .map(|retirement| retirement.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let dot_calls = dot_calls.into_iter().map(|call| call.before_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let allocation_counts = allocation_counts.into_iter().chain(direct_allocation_counts).map(|(call, count)| {
            super::checked_entry::production_values::Words::before_compaction(&context.func, [count])
                .map(|count| (call, count))
                .ok_or_else(|| super::checked_entry::invalid("initialized collection lost its count definition"))
        }).collect::<Result<Vec<_>, _>>()?;
        let publication_values = publication_values.map(|(stores, values, retained, retired)| {
            use super::checked_entry::{invalid, production_values::Words};
            let words = Words::before_compaction(&context.func, values)
                .ok_or_else(|| invalid("public row lost a current word definition"))?;
            let retired = retired.map(|(owner, instructions)| {
                Words::before_compaction(&context.func, [owner])
                    .map(|words| (words, instructions))
                    .ok_or_else(|| invalid("public retirement lost its owner definition"))
            }).transpose()?;
            Ok::<_, NativeCompileError>((stores, words, retained, retired))
        }).transpose()?;
        let collection_reads = collection_reads.into_iter()
            .map(|read| read.before_collection_compaction(&context.func))
            .collect::<Result<Vec<_>, _>>()?;
        let prepared_accesses = prepared_accesses.into_iter()
            .map(|access| access.before_compaction(&context.func)).collect::<Result<Vec<_>, _>>()?;
        if countdowns.is_empty() {
            context.func.dfg.compact_values();
        }
        let prepared_accesses = prepared_accesses.into_iter()
            .map(|access| access.observe(&mut context)).collect::<Result<Vec<_>, _>>()?;
        let collection_reads = collection_reads.into_iter().map(|read| read.observe(&mut context))
            .collect::<Result<Vec<_>, _>>()?;
        let (checked_reads, packed_reads) = if checked_reads.is_empty() && packed_reads.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            let control = ReadControl::new(&context.func);
            let scalar = checked_reads.into_iter().map(|read| read.observe(&mut context, &control))
                .collect::<Result<Vec<_>, _>>()?;
            let packed = packed_reads.into_iter().map(|read| read.observe(&mut context, &control))
                .collect::<Result<Vec<_>, _>>()?;
            (scalar, packed)
        };
        // Operand observation only records identities. All stores and
        // owners in this batch see the same post-compaction CFG.
        if !checked_scalar_stores.is_empty() || !checked_retirements.is_empty() || !checked_writables.is_empty() {
            context.compute_cfg();
        }
        let mut checked_spans = checked_spans.into_iter().map(|span| span.observe(&mut context))
            .collect::<Result<Vec<_>, _>>()?;
        let checked_scalar_stores = checked_scalar_stores.into_iter()
            .map(|store| store.observe(&mut context))
            .collect::<Result<Vec<_>, _>>()?;
        let mut checked_writables = checked_writables.into_iter()
            .map(|row| row.observe_compacted(&mut context))
            .collect::<Result<Vec<_>, _>>()?;
        let owner_accesses = owner_accesses.into_iter().map(|owner| owner.observe(&mut context))
            .collect::<Result<Vec<_>, _>>()?;
        let dot_calls = dot_calls.into_iter().map(|call| call.observe(&mut context))
            .collect::<Result<Vec<_>, _>>()?;
        let mut checked_retirements = checked_retirements.into_iter()
            .map(|retirement| retirement.observe(&mut context))
            .collect::<Result<Vec<_>, _>>()?;
        let checked_scalar_owners = checked_scalar_owners.into_iter().map(|owners| {
            owners.observe(&mut context).ok_or_else(|| super::checked_entry::invalid("scalar append lost its compacted owners"))
        }).collect::<Result<Vec<_>, _>>()?;
        let allocation_counts = allocation_counts.into_iter().map(|(call, count)| {
            let [count] = count.after_compaction(&context.func).ok_or_else(|| {
                super::checked_entry::invalid("initialized collection lost its count during value compaction")
            })?;
            Ok::<_, NativeCompileError>((call, super::checked_entry::resources::AllocationCount::observe(&mut context, call, count)))
        }).collect::<Result<BTreeMap<_, _>, _>>()?;
        let publication = publication_values.map(|(stores, words, retained, retired)| {
            use super::checked_entry::{invalid, production_values::Publication};
            let words = words.after_compaction(&context.func)
                .ok_or_else(|| invalid("public row lost a word during value compaction"))?;
            let publication = Publication::observe(&mut context, stores, words)
                .with_retention(&mut context, retained, words[super::layout::ARRAY_OWNER])?;
            if let Some((retired, instructions)) = retired {
                let [owner] = retired.after_compaction(&context.func)
                    .ok_or_else(|| invalid("public retirement lost its owner during value compaction"))?;
                publication.with_retirement(&mut context, instructions, owner)
            } else {
                Ok(publication)
            }
        }).transpose()?;
        eprintln!("compact-values: retained={}", context.func.dfg.num_values());
        for (term, no, yes) in inactive_branches {
            use cranelift_codegen::ir::InstructionData;
            let f = &mut context.func;
            let destination = |call: cranelift_codegen::ir::BlockCall| call.block(&f.dfg.value_lists);
            let edge = match f.dfg.insts[term] {
                InstructionData::Brif { blocks, .. } => blocks.into_iter()
                    .find(|&edge| destination(edge) == no)
                    .filter(|_| blocks.into_iter().any(|edge| destination(edge) == yes)),
                InstructionData::Jump { destination: edge, .. } if destination(edge) == no => continue,
                _ => None,
            }.ok_or_else(|| super::checked_entry::invalid("lowered literal token branch changed its source edges"))?;
            let args = edge.args(&f.dfg.value_lists).collect::<Vec<_>>();
            f.dfg.replace(term).jump(no, &args);
        }
        if !checked_scalar_owners.is_empty() || checked_spans.iter().any(|span| span.owner_transfer().is_some()) {
            context.flowgraph();
            let guards: BTreeSet<_> = checked_scalar_owners.iter()
                .chain(checked_spans.iter().filter_map(|span| span.owner_transfer()))
                .flat_map(|owners| owners.null_owner_guards(&context)).collect();
            for guard in guards {
                use cranelift_codegen::ir::InstructionData;
                let f = &mut context.func;
                let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[guard] else { continue };
                let Some(condition) = cfg_cleanup::exact_integer(f, arg) else { continue };
                let branch = blocks[usize::from(condition == 0)];
                let destination = branch.block(&f.dfg.value_lists);
                let args = branch.args(&f.dfg.value_lists).collect::<Vec<_>>();
                f.dfg.replace(guard).jump(destination, &args);
            }
            context.compute_flowgraph_and_cleanup(module.isa()).map_err(backend)?;
        }
        eprintln!("compact-stage: CFG cleanup");
        let controls =
            CompilationControls::with_inputs(OptimizationOptions::default(), compiler_inputs)
                .with_route_recorder(shared.route_work.map(|work| work.register(symbol)));
        // Match pure numeric idioms only after SSA is sealed. A later pass also
        // sees aliases exposed by CFG/identity forwarding; packet loads stay opaque.
        let mut bit_counts =
            crate::native_artifact::codegen::common::bit_counts::optimize(&mut context.func);
        let cleanup =
            cfg_cleanup::optimize(&controls, &mut context, module.isa()).map_err(|error| {
                if let Err(details) = context.verify(module.isa()) {
                    backend(format_args!(
                        "compact CFG cleanup failed verification: {details}"
                    ))
                } else {
                    error
                }
            })?;
        let fixed_trip_loops = if outline_allowed {
            cfg_cleanup::specialize_fixed_trip_loops(&controls, &mut context, module.isa())?
        } else {
            0
        };
        if fixed_trip_loops != 0 {
            eprintln!("compact fixed-trip loops specialized: {fixed_trip_loops}");
        }
        let current_predicates = compiler_inputs
            .var_os("MECH_CURRENT_PREDICATES")
            .is_some()
            .then(|| cfg_cleanup::refine_current_predicates(&controls, &mut context, module.isa()))
            .transpose()?;
        let identity_routes = compiler_inputs
            .var_os("MECH_IDENTITY_ROUTE_FORWARDING")
            .is_some()
            .then(|| cfg_cleanup::forward_identity_routes(&controls, &mut context, module.isa()))
            .transpose()?;
        bit_counts +=
            crate::native_artifact::codegen::common::bit_counts::optimize(&mut context.func);
        if let (Some(mode), Some(guards)) = (vector_facts, vector_guards)
            && !guards.is_empty()
        {
            let apply = mode != std::ffi::OsStr::new("trace");
            let proved = vector_guard_facts::fold(&mut context, &guards, apply);
            if apply && proved != 0 {
                context
                    .eliminate_unreachable_code(module.isa())
                    .map_err(backend)?;
                context.verify(module.isa()).map_err(backend)?;
            }
        }
        if outline_allowed
            && let Some(mode) = compiler_inputs.var_os("MECH_COMPACT_FOLD_UNIT_BRANCHES")
        {
            let apply = mode != std::ffi::OsStr::new("trace");
            let proved = vector_guard_facts::fold_unit_branches(&mut context, apply);
            eprintln!("compact unit branches proved: {proved}");
            if apply && proved != 0 {
                context
                    .eliminate_unreachable_code(module.isa())
                    .map_err(backend)?;
                context.verify(module.isa()).map_err(backend)?;
            }
        }
        let byte_counts = checked_scalar_stores.iter()
            .filter_map(|stores| stores.current_count(&context)).collect();
        cfg_cleanup::fold_proved_byte_counts(&mut context, module.isa(), &byte_counts)?;
        let checked_traversals = if outline_traversals {
            let all = traversal_stage.as_deref() == Some(std::ffi::OsStr::new("all"));
            let shared = checked_traversals::share(
                compiler_inputs,
                module,
                &mut context.func,
                traversals,
                all,
            )?;
            if shared.is_some() {
                context.flowgraph();
                context.verify(module.isa()).map_err(backend)?;
            }
            shared
        } else {
            None
        };
        let mut moved_effects = BTreeSet::new();
        let mut continuation_records = Vec::new();
        let capture_outlines = |context: &cranelift_codegen::Context| {
            let reads = checked_reads.iter().filter_map(|read| read.capture_for_outline(context))
                .collect::<Vec<_>>();
            let retirements = checked_retirements.iter()
                .filter_map(|retirement| retirement.capture_for_outline(context))
                .collect::<Vec<_>>();
            let writes = checked_traversals::ContinuationWrites {
                copies: checked_spans.iter().filter_map(|span| span.capture_copy(context)).collect(),
                writables: checked_spans.iter().filter_map(|span| span.capture_writable(context))
                    .chain(checked_writables.iter().filter_map(|row| row.capture_outline(context))).collect(),
                owners: checked_spans.iter().filter_map(|span| span.owner_transfer())
                    .chain(&checked_scalar_owners).filter_map(|owners| owners.capture_outline(context)).collect(),
                stores: checked_scalar_stores.iter().filter_map(|stores| stores.capture_outline(context)).collect(),
                owner_accesses: owner_accesses.iter().filter_map(|owner| owner.capture_outline(context)).collect(),
            };
            (reads, retirements, writes)
        };
        let (reads, retirements, writes) = capture_outlines(&context);
        let checked_controllers = checked_traversals::share_controllers(
            compiler_inputs,
            module,
            &mut context.func,
            vec![controllers],
            checked_traversals::CaptureBindings::default(),
            production_entry.then_some(checked_traversals::ContinuationEffects {
                writes: &writes, reads: &reads, retirements: &retirements,
                calls: &mut continuation_records, moved: &mut moved_effects,
            }),
        )?;
        if checked_controllers.is_some() {
            context.flowgraph();
            context.verify(module.isa()).map_err(backend)?;
        }
        let controller_families = if native_windows_allowed
            && let Ok(windows) = compiler_inputs.var("MECH_COMPACT_LAYOUT_CONTROLLER_WINDOWS")
        {
            Some(super::checked_region_discovery::families(
                &context.func,
                &windows,
                plan.blocks().len(),
                production_entry,
            )?)
        } else {
            None
        };
        #[cfg(feature = "early-region-emission")]
        let controller_families = if let Some(windows) = &source_controller_windows {
            Some(source_families(windows)?)
        } else {
            controller_families
        };
        let discovered_controllers = if let Some(families) = controller_families {
            let (reads, retirements, writes) = capture_outlines(&context);
            let shared = checked_traversals::share_controllers(
                compiler_inputs,
                module,
                &mut context.func,
                families,
                checked_traversals::CaptureBindings::capture(compiler_inputs),
                production_entry.then_some(checked_traversals::ContinuationEffects {
                    writes: &writes, reads: &reads, retirements: &retirements,
                    calls: &mut continuation_records, moved: &mut moved_effects,
                }),
            )?;
            if shared.is_some() {
                context.flowgraph();
                context.verify(module.isa()).map_err(backend)?;
            }
            shared
        } else {
            None
        };
        let mut shared_retirements = std::collections::BTreeMap::new();
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_OWNER_RETIREMENT")
                .is_some_and(|scope| scope != "helpers")
        {
            shared_retirements = super::owner_retirement::share(module, &mut context.func)?;
            if !shared_retirements.is_empty() {
                context.flowgraph();
                context.verify(module.isa()).map_err(backend)?;
            }
            eprintln!("compact owner retirements shared: {}", shared_retirements.len());
        }
        // Close repeated callers after their leaf callees have selected shared
        // targets. Each region re-proves its boundaries on the resulting graph.
        if outline_allowed
            && let Some(path) = compiler_inputs.var_os("MECH_COMPACT_CONTINUATION_REGION_REPORT")
        {
            super::checked_region_discovery::report(&context.func, path.as_ref())
                .map_err(backend)?;
        }
        let continuation_families = if native_windows_allowed
            && let Ok(windows) = compiler_inputs.var("MECH_COMPACT_CONTINUATION_WINDOWS")
        {
            Some(super::checked_region_discovery::families(
                &context.func,
                &windows,
                plan.blocks().len(),
                production_entry,
            )?)
        } else {
            None
        };
        #[cfg(feature = "early-region-emission")]
        let continuation_families = if let Some(windows) = &source_continuation_windows {
            Some(source_families(windows)?)
        } else {
            continuation_families
        };
        let checked_continuations = if let Some(families) = continuation_families {
            let (reads, retirements, writes) = capture_outlines(&context);
            let record = production_entry.then_some(checked_traversals::ContinuationEffects {
                    writes: &writes,
                    reads: &reads,
                    retirements: &retirements,
                    calls: &mut continuation_records,
                    moved: &mut moved_effects,
            });
            let shared = checked_traversals::share_continuations(
                compiler_inputs,
                module,
                &mut context.func,
                families,
                record,
            )?;
            if shared.is_some() {
                context.flowgraph();
                context.verify(module.isa()).map_err(backend)?;
            }
            shared
        } else {
            None
        };
        let mut continuation_arguments = BTreeMap::new();
        let mut continuation_bodies = BTreeMap::new();
        for record in continuation_records {
            context.observe_pruning(record.at);
            let marker = context.func.srcloc(record.at).bits();
            let arguments = record.arguments.into_iter().enumerate()
                .map(|(lane, word)| context.observe_operand(record.at, lane, word))
                .collect();
            if continuation_arguments.insert(record.at, (record.callee, marker, arguments)).is_some()
                || continuation_bodies.insert((record.callee, marker), record.facts).is_some()
            {
                return Err(super::checked_entry::invalid("selected continuation context is ambiguous"));
            }
        }
        let diagnostic_selects = compiler_inputs.var_os("MECH_COMPACT_ROOT_SELECTS").is_some();
        let loop_selects = memory
            && !is_helper
            && !partitioned
            && plan.iterations().iter().any(|iteration| matches!(iteration, Loop::Tail(_)))
            && controls.enabled(OptimizationPass::ScalarSelects);
        if outline_allowed && (diagnostic_selects || loop_selects) {
            use crate::native_artifact::codegen::common::scalar_selects;
            let selected = if diagnostic_selects {
                scalar_selects::optimize(&mut context.func)
            } else {
                // Select one existing scalar value without moving work from either arm.
                scalar_selects::optimize_with_limits(&mut context.func, 0, 1)
            };
            if selected != 0 {
                context.flowgraph();
                context.verify(module.isa()).map_err(backend)?;
            }
            eprintln!("compact root scalar choices folded: {selected}");
        }
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_FOLD_CHECKED_ADDS")
                .is_some()
        {
            context.compute_cfg();
            let folded = cfg_cleanup::checked_adds::fold(&mut context.func, &context.cfg);
            if folded != 0 {
                context.verify(module.isa()).map_err(backend)?;
            }
            eprintln!("compact root proved carries: {folded}");
        }
        let root_proofs = compiler_inputs.var("MECH_COMPACT_ROOT_PROOFS").ok();
        let diagnostic_ranges = matches!(root_proofs.as_deref(), Some("ranges" | "all"));
        // A sealed loop exposes dominating bounds and intrinsic index ranges.
        // Use those facts to remove impossible checked failures.
        let loop_ranges = root_proofs.is_none()
            && memory
            && !is_helper
            && !observe
            && !plan.iterations().is_empty()
            && controls.enabled(OptimizationPass::UnsignedGuardFacts);
        let unsigned = if outline_allowed && (diagnostic_ranges || loop_ranges) {
            let extrema = loop_ranges
                || compiler_inputs
                    .var_os("MECH_COMPACT_PROVE_UNSIGNED_EXTREMA")
                    .is_some();
            let modular =
                diagnostic_ranges || controls.enabled(OptimizationPass::ModularUnsignedRanges);
            let extents = checked_reads.iter()
                .filter_map(|read| read.guard_extent(&context))
                .collect::<Vec<_>>();
            let removed =
                crate::native_artifact::codegen::common::unsigned_guard_facts::optimize_with_ranges(
                    &mut context,
                    &[],
                    modular,
                    extrema,
                    &extents,
                );
            if removed != 0 {
                context
                    .prune_unreachable_and_remove_constant_phis(module.isa())
                    .map_err(backend)?;
                context.verify(module.isa()).map_err(backend)?;
                if loop_ranges {
                    eprintln!("compact root proved unsigned guards: {removed}");
                }
            }
            removed
        } else {
            0
        };
        if outline_allowed && let Some(proofs) = root_proofs {
            let isa = module.isa();
            if diagnostic_ranges {
                let repeated = cfg_cleanup::share_repeated_bounds(&controls, &mut context, isa)?;
                let windows =
                    cfg_cleanup::reuse_dominating_window_facts(&controls, &mut context, isa)?;
                let read = cfg_cleanup::reuse_selected_read_bounds(&controls, &mut context, isa)?;
                let spans = cfg_cleanup::prove_scalar_spans(&controls, &mut context, isa)?;
                let packed = cfg_cleanup::prove_packed_bases(&controls, &mut context, isa, false)?;
                eprintln!(
                    "compact root range proofs: {unsigned} unsigned, {repeated} repeated, {windows} windows, {read} reads, {spans} spans, {packed} packed"
                );
            }
            if proofs == "joins" || proofs == "all" {
                let selected = compiler_inputs.var("MECH_COMPACT_ROOT_FLOW_PASSES").ok();
                let enabled = |name| {
                    selected
                        .as_deref()
                        .is_none_or(|set| set.split(',').any(|pass| pass == name))
                };
                let equal = if enabled("equal") {
                    cfg_cleanup::coalesce_equal_join_arguments(&controls, &mut context, isa)?
                } else {
                    0
                };
                let mut routes = cfg_cleanup::RouteSequence::new(
                    &controls,
                    &mut context,
                    isa,
                    cfg_cleanup::RouteCleanup::Ordered,
                );
                let loop_edges = if enabled("thread") {
                    routes.thread_loops()?.threaded_edges
                } else {
                    0
                };
                let identity = if enabled("identity") {
                    routes
                        .forward_identity(cfg_cleanup::IdentityRouteOptions::default())?
                        .threaded_edges
                } else {
                    0
                };
                let predicates = if enabled("predicates") {
                    cfg_cleanup::refine_current_predicates(&controls, &mut context, isa)?
                        .removed_branches
                } else {
                    0
                };
                eprintln!(
                    "compact root flow proofs: {equal} equal arguments, {loop_edges} loop edges, {identity} identity routes, {predicates} current predicates"
                );
            }
        }
        if outline_allowed
            && let Some(mode) = compiler_inputs.var_os("MECH_COMPACT_LITERAL_EDGE_ARGUMENTS")
        {
            let (literals, params) = cfg_cleanup::coalesce_literal_join_arguments(
                &controls,
                &mut context,
                module.isa(),
                mode == "fold",
            )?;
            eprintln!(
                "compact root literal edge arguments: {literals} definitions, {params} parameters removed"
            );
        }
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_COALESCE_PARALLEL_PHIS")
                .is_some()
        {
            let removed = cfg_cleanup::coalesce_parallel_join_arguments(
                &controls,
                &mut context,
                module.isa(),
            )?;
            eprintln!("compact parallel join arguments coalesced: {removed}");
        }
        let mut folded_adoptions = BTreeMap::new();
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_FOLD_FRESH_OWNER_COUNTS")
                .is_some()
        {
            let (backings, loads) = super::owner_counts::fold(
                module, &mut context, production_entry.then_some(&mut folded_adoptions),
            );
            context.verify(module.isa()).map_err(backend)?;
            eprintln!("compact fresh owner counts: {backings} backings, {loads} loads folded");
        }
        if outline_allowed
            && let Some(scope) = compiler_inputs.var_os("MECH_COMPACT_PROVE_BACKING_OWNERS")
        {
            use super::backing_owners::Scope;
            let scope = match scope.to_str() {
                Some("direct") => Scope::Direct,
                Some("ranges") => Scope::DirectRanges,
                Some("joins") => Scope::Joins,
                _ => Scope::All,
            };
            let (backings, guards) = super::backing_owners::fold(module, &mut context, scope);
            if guards != 0 {
                let isa = module.isa();
                context.flowgraph();
                context
                    .eliminate_unreachable_code(isa)
                    .map_err(|error| backend(format!("{error:?}")))?;
                context.flowgraph();
                context
                    .remove_constant_phis(isa)
                    .map_err(|error| backend(format!("{error:?}")))?;
                context.verify(isa).map_err(backend)?;
            }
            eprintln!("compact positive backings: {backings}, owner checks proved: {guards}");
        }
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_TRIM_RETIREMENTS")
                .is_some()
        {
            let trimmed = super::owner_retirement::trim_empty_owners(module, &mut context.func)?;
            if trimmed != 0 {
                context.verify(module.isa()).map_err(backend)?;
            }
            eprintln!("compact root owner retirement calls trimmed: {trimmed}");
        }
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_SKIP_EMPTY_JUMPS")
                .is_some_and(|scope| scope == "root" || scope == "all")
        {
            let forwarded = cfg_cleanup::empty_jumps::forward(&mut context.func);
            if forwarded != 0 {
                let isa = module.isa();
                context.flowgraph();
                context.eliminate_unreachable_code(isa).map_err(backend)?;
                context.verify(isa).map_err(backend)?;
            }
            eprintln!("compact root forwarded empty jumps: {forwarded}");
        }
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_FORWARD_ARGUMENT_JUMPS")
                .is_some_and(|scope| scope == "root" || scope == "all")
        {
            let forwarded = cfg_cleanup::argument_jumps::forward(&mut context.func);
            if forwarded != 0 {
                let isa = module.isa();
                context.flowgraph();
                context.eliminate_unreachable_code(isa).map_err(backend)?;
                context.verify(isa).map_err(backend)?;
            }
            eprintln!("compact root forwarded argument jumps: {forwarded}");
        }
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_COALESCE_IDENTICAL_ARGUMENTS")
                .is_some_and(|scope| scope == "root" || scope == "all")
        {
            let removed = cfg_cleanup::coalesce_identical_join_arguments(
                &controls,
                &mut context,
                module.isa(),
            )?;
            eprintln!("compact root coalesced identical arguments: {removed}");
        }
        let schedule = if outline_allowed {
            compiler_inputs.final_cleanup()
        } else {
            FinalCleanupSchedule::Disabled
        };
        let final_cleanup = match schedule {
            FinalCleanupSchedule::Disabled => None,
            FinalCleanupSchedule::Ordered => Some(cfg_cleanup::optimize_final_ordered(
                &controls,
                &mut context,
                module.isa(),
            )?),
            FinalCleanupSchedule::Routes => Some(cfg_cleanup::optimize_final_routes(
                &controls,
                &mut context,
                module.isa(),
            )?),
            FinalCleanupSchedule::BatchedRoutes | FinalCleanupSchedule::LeanRoutes => {
                Some(cfg_cleanup::optimize_final_batched_routes(
                    &controls,
                    &mut context,
                    module.isa(),
                    schedule == FinalCleanupSchedule::BatchedRoutes,
                )?)
            }
            FinalCleanupSchedule::Full => Some(cfg_cleanup::optimize(
                &controls,
                &mut context,
                module.isa(),
            )?),
        };
        if let Some(cleanup) = final_cleanup {
            context.verify(module.isa()).map_err(backend)?;
            eprintln!(
                "compact final CFG cleanup: {} to {} instructions, {} to {} blocks",
                cleanup.before_instructions,
                cleanup.after_instructions,
                cleanup.before_blocks,
                cleanup.after_blocks,
            );
            if let Some(path) = compiler_inputs.var_os("MECH_COMPACT_FINISH_CFG_REPORT") {
                let report = serde_json::to_vec_pretty(&cleanup).map_err(backend)?;
                std::fs::write(path, report).map_err(backend)?;
            }
        }
        if production_entry && outline_allowed && module.isa().name() == "aarch64" {
            let masks = cfg_cleanup::prefix_masks::fold(&mut context.func);
            if masks != 0 {
                context.verify(module.isa()).map_err(backend)?;
                eprintln!("compact root complemented prefix masks: {masks}");
            }
        }
        let stack_pairs = compiler_inputs
            .var_os("MECH_COMPACT_PAIR_STACK_WORDS")
            .is_some();
        if outline_allowed
            && super::word_pairs::available(module.isa())
            && (stack_pairs
                || compiler_inputs
                    .var_os("MECH_COMPACT_PAIR_WORDS")
                    .is_some_and(|scope| scope == "root" || scope == "all"))
        {
            let paired = super::word_pairs::fold(&mut context.func, None, stack_pairs);
            if paired != 0 {
                context.verify(module.isa()).map_err(backend)?;
            }
            eprintln!("compact root paired words: {paired}");
        }
        if outline_allowed
            && let Some(path) = compiler_inputs.var_os("MECH_COMPACT_LAYOUT_REGION_REPORT")
        {
            super::checked_region_discovery::report(&context.func, path.as_ref())
                .map_err(backend)?;
        }
        // Split checked phases before allocation/release specializations acquire
        // dependencies on this function's native frame.
        let checked_phase_regions = if native_windows_allowed
            && let Ok(windows) = compiler_inputs.var("MECH_COMPACT_CHECKED_PHASE_WINDOWS")
        {
            let families = super::checked_region_discovery::phase_candidates(
                &context.func,
                &windows,
                plan.blocks().len(),
            )?;
            let outlined = checked_traversals::share_phase_regions(
                compiler_inputs,
                module,
                &mut context.func,
                families,
                checked_traversals::CaptureBindings::capture(compiler_inputs),
            )?;
            if outlined.is_some() {
                context.flowgraph();
                context
                    .eliminate_unreachable_code(module.isa())
                    .map_err(backend)?;
                context.verify(module.isa()).map_err(backend)?;
            }
            outlined
        } else {
            None
        };
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_STATIC_ERROR_STATUS")
                .is_some()
        {
            context.flowgraph();
            let shared = super::cold_status::share(&mut context.func, &context.cfg);
            if shared != 0 {
                context.flowgraph();
                context.verify(module.isa()).map_err(backend)?;
                eprintln!("compact static error returns shared: {shared}");
            }
        }
        let calls = context
            .func
            .layout
            .blocks()
            .flat_map(|block| context.func.layout.block_insts(block))
            .filter(|&inst| context.func.dfg.insts[inst].opcode().is_call())
            .count();
        if !memory && calls != 0 {
            #[cfg(feature = "early-region-emission")]
            let known_region_call = unit.filter(|u| !u.helper).map(|u| u.split.function);
            #[cfg(not(feature = "early-region-emission"))]
            let known_region_call: Option<FuncId> = None;
            let only_certified_calls = context.func.layout.blocks().flat_map(|block| context.func.layout.block_insts(block))
                .filter(|&inst| context.func.dfg.insts[inst].opcode().is_call())
                .all(|inst| {
                    let cranelift_codegen::ir::InstructionData::Call { func_ref, .. } = context.func.dfg.insts[inst] else {
                        return false;
                    };
                    super::inlining::module_callee(&context.func, func_ref).is_some_and(|callee| {
                        known_region_call == Some(callee)
                            || square_fold_function == Some(callee)
                            || shared.scalar_math.values().any(|&selected| callee == selected)
                    })
                });
            if !only_certified_calls {
                return Err(backend(
                    "compact pure computation contains an unresolved native call",
                ));
            }
        }
        if outline_allowed
            && memory
            && super::word_pairs::available(module.isa())
            && compiler_inputs
                .var_os("MECH_COMPACT_SELECT_DEFAULTED_LOADS")
                .is_some()
        {
            let folded = cfg_cleanup::defaulted_loads::fold(module, &mut context)?;
            eprintln!("compact root defaulted loads folded: {folded}");
        }
        if outline_allowed && memory && !is_helper {
            let reusable = super::allocation_stubs::carries_large_matrix(plan, &flow);
            let reused = super::allocation_stubs::reuse_in_loops(module, &mut context, reusable)?;
            if reused != 0 {
                context.verify(module.isa()).map_err(backend)?;
                eprintln!("compact loop allocations with reusable backing: {reused}");
            }
        }
        if let Some(folder) = compiler_inputs.var_os("MECH_COMPACT_ROUTE_DUMP") {
            std::fs::write(
                std::path::PathBuf::from(folder).join("after-cleanup.clif"),
                context.func.to_string(),
            )
            .map_err(backend)?;
        }
        if outline_allowed
            && compiler_inputs
                .var_os("MECH_COMPACT_LITERAL_ALLOCATION_SETUP")
                .is_some()
        {
            let count = super::allocation_stubs::specialize(module, &mut context.func)?;
            if count != 0 {
                context.verify(module.isa()).map_err(backend)?;
            }
            eprintln!("compact root literal allocation setup calls: {count}");
        }
        let release_stubs = if outline_allowed
            && memory
            && terminal_appends.is_some()
            && compiler_inputs
                .var_os("MECH_COMPACT_SHARE_RELEASE_SETUP")
                .is_some()
        {
            let stubs = super::release_stubs::ReleaseStubs::prepare(
                compiler_inputs,
                module,
                &mut context.func,
            )?;
            if stubs.is_some() {
                context.verify(module.isa()).map_err(backend)?;
            }
            stubs
        } else {
            None
        };
        eprintln!("compact-stage: machine code");
        let function = if let Some((checked, _)) = &early_entry {
            *checked
        } else {
            module
                .declare_function(
                    checked_symbol,
                    if worker.is_some() || is_helper || terminal_appends.is_some() || automatic.is_some()
                        || shared_product_entry.is_some() || shadow_entry.is_some()
                        || connected_terminal.is_some()
                        || matches!(input_ownership, InputOwnership::OwnedFallback)
                    {
                        Linkage::Local
                    } else {
                        Linkage::Export
                    },
                    &signature,
                )
                .map_err(backend)?
        };
        if outline_allowed {
            super::phase_layout::apply_register_weights(
                compiler_inputs,
                shared.selected_profiles,
                &mut context,
                checked_symbol,
            )
            .map_err(backend)?;
        }
        let selected_countdowns = countdowns.iter().zip(countdown_values)
            .map(|(proof, (rank, seed))| {
                use super::checked_entry::selected_countdown::{CountdownValues, Seed};
                let (Some(rank), Some(seed)) = (rank, seed) else {
                    return Err(backend("checked countdown emission lost its rank or seed"));
                };
                let seed = if collection_forest.is_some_and(|f| f.is_scan_composition()) {
                    let crate::native_artifact::program::compact_invocation::collection_work::Atom::Literal(value) = proof.seed
                        else { unreachable!("certified scan seed") };
                    Seed::Literal(value)
                } else {
                    Seed::Word(seed)
                };
                Ok(CountdownValues { iteration: proof.iteration, rank, seed })
            }).collect::<Result<Vec<_>, _>>()?;
        let frame_relays = release_stubs.as_ref()
            .filter(|_| production_entry).and_then(|stubs| stubs.checked_relays(module.declarations()));
        let mut allocation_counts = allocation_counts;
        if let Some(relays) = &frame_relays {
            relays.observe_counts(&mut context, &mut allocation_counts)
                .ok_or_else(|| super::checked_entry::invalid("selected allocation relay changed its current count"))?;
            for span in &mut checked_spans {
                span.observe_writable_relay(&mut context, relays)
                    .ok_or_else(|| super::checked_entry::invalid("writable relay changed its current view"))?;
            }
            for row in &mut checked_writables {
                row.observe_frame_relay(&mut context, relays)
                    .ok_or_else(|| super::checked_entry::invalid("writable relay changed its current view"))?;
            }
        }
        if !checked_retirements.is_empty() {
            for retirement in &mut checked_retirements {
                retirement.bind_shared(&shared_retirements)?;
            }
            context.flowgraph();
            let candidates = checked_retirements.iter().filter_map(|retirement| {
                retirement.null_guard_owner(&context).map(|(_, owner)| owner)
            }).collect();
            let empty = cfg_cleanup::zero_words(&context, &candidates);
            let mut changed = false;
            for retirement in &checked_retirements {
                changed |= retirement.prune_null_guard(&mut context, &empty);
            }
            if changed {
                context.flowgraph();
                context.eliminate_unreachable_code(module.isa()).map_err(backend)?;
            }
        }
        let query_packet = is_query.then(|| super::checked_entry::resources::PhasePacket::capture_parameters(&mut context, [0, 1])).flatten();
        let defined = super::function_unit::ReadyFunction::new(function, context)
            .with_phase_packet(query_packet)
            .with_marked_latches(marked_latches)
            .with_frame_relays(frame_relays)
            .with_spans(checked_spans)
            .with_retirements(checked_retirements)
            .with_dot_calls(dot_calls)
            .with_owner_accesses(owner_accesses)
            .with_scalar_owners(checked_scalar_owners)
            .with_scalar_stores(checked_scalar_stores)
            .with_writables(checked_writables)
            .with_continuations(continuation_arguments, moved_effects)
            .with_prepared_matches(prepared_accesses)
            .with_reads(checked_reads)
            .with_phase_accesses(collection_reads)
            .with_packed_reads(packed_reads)
            .with_allocation_counts(allocation_counts)
            .with_publication(publication)
            .with_folded_adoptions(folded_adoptions)
            .define_with_countdowns(module, selected_countdowns)?;
        let function = defined.function();
        let compiled = defined
            .code()
            .ok_or_else(|| backend("compact function lacks native code"))?;
        if let Some(folder) = compiler_inputs.var_os("MECH_COMPACT_ROUTE_DUMP") {
            let folder = std::path::PathBuf::from(folder);
            if let Some(vcode) = &compiled.vcode {
                std::fs::write(folder.join("native-vcode.asm"), vcode).map_err(backend)?;
            }
            let locations = compiled
                .buffer
                .get_srclocs_sorted()
                .iter()
                .map(|v| serde_json::json!({"start":v.start,"end":v.end,"site":v.loc.bits()}))
                .collect::<Vec<_>>();
            std::fs::write(
                folder.join("machine-source-ranges.json"),
                serde_json::to_vec_pretty(&locations).map_err(backend)?,
            )
            .map_err(backend)?;
        }
        if let Some(stubs) = release_stubs {
            let frame = compiled
                .buffer
                .frame_layout()
                .ok_or_else(|| backend("release setup needs a checked frame"))?;
            stubs.define(module, frame)?;
        }
        let code_bytes = compiled.code_info().total_size;
        let stack_bytes = compiled_stack_bytes(&compiled.buffer)?;
        eprintln!("compact-stage: machine code complete");
        let shadow_report = shadow_entry.as_ref().map(|entry| {
            entry.define(module, symbol, &signature, function)
        }).transpose()?;
        let connected_report = connected_terminal.as_ref().zip(connected_kernel)
            .map(|((connected, input), kernel)| {
                connected.define_terminal(module, input, [kernel, function], symbol, &signature)
            }).transpose()?;
        let terminal = if let Some((_, report)) = early_entry {
            Some(report)
        } else {
            terminal_appends
                .map(|appends| appends.define(module, symbol, &signature, function, shared.checked, production_entry))
                .transpose()?
        };
        let (final_function, terminal_report, terminal) = terminal.map_or(
            (function, None, None), |(id, report, selected)| (id, Some(report), selected),
        );
        if let Some(root) = output_definition.as_deref_mut().filter(|_| !is_helper) {
            *root = Some(Root {
                function: final_function,
                heap_abi: memory,
                ports: checked_ports,
                input_words,
                output_words,
                terminal,
                projection,
                history_worker: phases.iter().find_map(|phase| phase.history_worker()),
                striped_index: striped_index.map(|index| index.kernels),
                prepared_matches: prepared_matches.map(|matches| super::checked_entry::PreparedMatchWorker {
                    query_bodies: matches.queries,
                    table: matches.table,
                }),
                outline_packets,
                continuation_bodies,
            });
        }
        let automatic_report = automatic.map(|plan| super::numeric_matrices::automatic::define(
            module, compiler_inputs, plan, layout, observe, symbol, function, prepared.plan(),
        )).transpose()?;
        if shared_products.is_some() {
            super::numeric_matrices::shared_products::define_terminal_pair_lifetime(module)?;
        }
        if cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().default_call_conv() == cranelift_codegen::isa::CallConv::AppleAarch64
            && phases.iter().any(|phase| phase.supports_terminal_group())
        {
            let capability = module.declare_data(
                "mech_compact_terminal_f64_group_lifetime_v1", Linkage::Export, false, false,
            ).map_err(backend)?;
            let mut version = cranelift_module::DataDescription::new();
            version.define(vec![1].into_boxed_slice());
            module.define_data(capability, &version).map_err(backend)?;
        }
        let shared_product_report = shared_product_entry.map(|plan| plan.define(
            module, layout, &inputs, symbol, &signature, function,
        )).transpose()?;
        // A separate shared-product entry already proved four independent
        // column ports. Narrow that packet while retaining inline-only plans.
        let borrowed_f64_entry = shared_product_entry.map(|plan| plan.define_borrowed_f64(
            module, layout, &flow, &inputs, &signature, function, compiler_inputs, prepared.plan(),
        )).transpose()?.flatten();
        Ok({
            let mut report = serde_json::json!({"private_indexed_chains":chains.iter().map(|chain|chain.summary()).collect::<Vec<_>>(),"phase_call_storage":phase_geometry.map(|g|g.summary()),"symbol":symbol,"buffer_result_sites":buffer_results.iter().enumerate().filter_map(|(site, value)|value.map(|(source, destination, allowed)|serde_json::json!({"site":site,"source_owner_slot":source,"result_owner_slot":destination,"consume":consuming[site],"can_finish_source":allowed}))).collect::<Vec<_>>(),"omitted_copy_owner_lanes":omitted_copy_owners,"prechange_retirement_sites":retire_before_change.iter().enumerate().filter_map(|(site, slots)|(!slots.is_empty()).then_some(serde_json::json!({"site":site,"slots":slots}))).collect::<Vec<_>>(),"source_error_origins":"cold-return constants","owner_transfer_lanes":transfers.iter().map(Vec::len).sum::<usize>(),"owner_transfer_sites":transfers.iter().enumerate().filter_map(|(site, lanes)|(!lanes.is_empty()).then_some(serde_json::json!({"site":site,"lanes":lanes}))).collect::<Vec<_>>(),"phase_observer":observe,"word_pack_sites":packs.iter().map(|p|serde_json::json!({"first":p.first,"last":p.last,"width":p.width,"next":p.next})).collect::<Vec<_>>(),"word_collections":word_kernels.iter().map(|k|&k.summary).collect::<Vec<_>>(),"numeric_phases":phases.iter().map(|p|p.summary(&owner_flow)).collect::<Vec<_>>(),"concrete_heap_context":memory,"inputs":ports,"input_words":input_words,"output_words":output_words,"output_types":flow.outputs.iter().map(|&v|layout.ty(v).summary()).collect::<Vec<_>>(),"code_bytes":code_bytes,"stack_bytes":stack_bytes,"source_blocks":plan.blocks().len(),"reachable_blocks":cfg_reachable.iter().filter(|&&v|v).count(),"all_path_initialization_proved":true,"calls":calls,"guarded_consuming_sites":consuming.iter().enumerate().filter_map(|(site, &yes)| yes.then_some(site)).collect::<Vec<_>>(),"cleanup":cleanup,"origins":plan.blocks().iter().map(|b|b.origin()).collect::<Vec<_>>(),"typed_ir_version":crate::native_artifact::program::image::identity::NATIVE_PROGRAM_TYPED_IR_VERSION,"contract":"Diagnostic typed closed computation; ordinary exact resource/admission/recovery contract omitted. Not NoLimits or qualified ordinary entry."});
            if let Some(entry) = shadow_report {
                direct_shadow_returns.push(shadow_entry.as_ref().expect("emitted shadow entry").header());
                report["code_bytes"] = entry["code_bytes"].clone();
                report["stack_bytes"] = entry["stack_bytes"].clone();
                report["shadow_entry"] = serde_json::json!({
                    "ordinary_entry": entry,
                    "checked_replay": {"symbol": checked_symbol, "code_bytes": code_bytes, "stack_bytes": stack_bytes},
                });
            }
            if let Some(entry) = connected_report {
                report["code_bytes"] = entry["code_bytes"].clone();
                report["stack_bytes"] = entry["stack_bytes"].clone();
                report["connected_product_terminal"] = serde_json::json!({
                    "ordinary_entry": entry,
                    "checked_replay": {"symbol": checked_symbol, "code_bytes": code_bytes, "stack_bytes": stack_bytes},
                });
            }
            if !direct_shadow_returns.is_empty() {
                report["direct_shadow_returns"] = serde_json::json!(direct_shadow_returns);
            }
            if worker.is_none() && workers.is_empty() && !is_helper && phases.is_empty()
                && product_views.is_empty()
                && (0..actions.len()).all(|site| !flow.reachable[site] || (owns_source(site) && cfg_reachable[site]))
                && let Some(graph) = super::numeric_matrices::workspace_allocation_graph(
                    plan, &layout, actions, &flow.inputs, &flow.outputs,
                )
            {
                report["workspace_allocation_graph"] = graph;
            }
            if let Some(storage) = &storage_plan {
                report["automatic_matrix_storage_plan"] = storage.summary();
            }
            if let Some(borrowed) = borrowed_f64_entry {
                report["borrowed_f64_inputs"] = borrowed;
            }
            if let Some(mut shared) = shared_product_report {
                shared["dynamic_fallback"] = serde_json::json!({
                    "symbol": checked_symbol, "code_bytes": code_bytes, "stack_bytes": stack_bytes,
                });
                report["code_bytes"] = shared["ordinary_entry"]["code_bytes"].clone();
                report["stack_bytes"] = shared["ordinary_entry"]["stack_bytes"].clone();
                report["shared_matrix_vector_products"] = shared;
            } else if let Some(shared) = &shared_products {
                report["shared_matrix_vector_products"] = shared.summary();
                if let Some((shape, (packs, height))) = inline_panel {
                    let info = &mut report["shared_matrix_vector_products"];
                    info["guarded_matrix_shape"] = serde_json::json!(shape);
                    info["shared_product_band"] = serde_json::json!({"rows":height,"columns":packs*2});
                }
            }
            if let Some(mut automatic) = automatic_report {
                automatic["dynamic_fallback"] = serde_json::json!({"symbol":checked_symbol,"code_bytes":code_bytes,"stack_bytes":stack_bytes});
                report["code_bytes"] = automatic["ordinary_entry"]["code_bytes"].clone();
                report["stack_bytes"] = automatic["ordinary_entry"]["stack_bytes"].clone();
                report["automatic_matrix_storage"] = automatic;
            } else if let Some(reason) = storage_refusal {
                report["automatic_matrix_storage"] = serde_json::json!({"selected":false,"reason":reason});
            }
            if let Some(checked_traversals) = checked_traversals {
                report["checked_traversals"] = checked_traversals;
            }
            if let Some(checked_controllers) = checked_controllers {
                report["checked_controllers"] = checked_controllers;
            }
            if let Some(discovered_controllers) = discovered_controllers {
                report["layout_checked_controllers"] = discovered_controllers;
            }
            if let Some(checked_continuations) = checked_continuations {
                report["checked_continuations"] = checked_continuations;
            }
            if let Some(checked_phase_regions) = checked_phase_regions {
                report["checked_phase_regions"] = checked_phase_regions;
            }
            if reuse_owned_matrices {
                let mut candidates = BTreeMap::<_, Vec<_>>::new();
                for (site, proof) in matrix_reuses.iter().enumerate().filter_map(|(site, proof)| {
                    proof.map(|proof| (site, proof))
                }) {
                    if product_views.contains_key(&site) || inverse_sites.contains(&site) {
                        continue;
                    }
                    let key = match &actions[site] {
                        Recipe::Numeric { operation, .. } if operation.is_transpose() => "transpose_matrix_reuse",
                        Recipe::Numeric { operation, .. } if operation.is_division() => "pointwise_division_reuse",
                        _ => "pointwise_matrix_reuse",
                    };
                    candidates.entry(key).or_default().push(serde_json::json!({
                        "site": site,
                        "source_owner_slot": proof.source_owner,
                        "result_owner_slot": proof.result_owner,
                        "operand": proof.operand,
                    }));
                }
                for (key, rows) in candidates {
                    report[key] = rows.into();
                }
            }

            if !first_rectangle_sites.is_empty() {
                report["first_visit_rectangles"] = serde_json::json!(first_rectangle_sites);
            }
            if !overwrite_reuse.is_empty() {
                report["overwrite_result_reuse"] = serde_json::json!(
                    overwrite_reuse
                        .iter()
                        .map(|proof| proof.summary())
                        .collect::<Vec<_>>()
                );
            }
            if let Some(terminal) = terminal_report {
                report["terminal_byte_appends"] = terminal;
            }
            if read_borrows.iter().any(|slots| !slots.is_empty()) {
                report["borrowed_read_copy_sites"] = serde_json::json!(
                    read_borrows
                        .iter()
                        .enumerate()
                        .filter(|(_, slots)| !slots.is_empty())
                        .collect::<Vec<_>>()
                );
            }
            #[cfg(feature = "early-region-emission")]
            if let Some(unit) = unit {
                report["physical_unit"] = serde_json::json!({"kind":if is_helper { "region" } else { "root" },
                "word_homes":unit.unit().words.len(),"source_entry":cfg_entry,
                "native_numbered_windows_applied":false,
                "source_relative_windows_applied":source_controller_windows.is_some() || source_continuation_windows.is_some()});
                if is_helper && unit.split.output_scratch().is_some() && phase_geometry.is_some() {
                    report["phase_call_storage"]["slots"] = serde_json::json!(1);
                    report["phase_call_storage"]["local_slots"] = serde_json::json!(1);
                    report["phase_call_storage"]["output_borrowed_from_private_source_result"] =
                        serde_json::json!(true);
                }
            }
            if let Some(rows) = internal_rows {
                report["internal_row_views"] = rows;
            }
            if !indexed_scans.is_empty() {
                report["indexed_scans"] = serde_json::Value::Array(indexed_scans);
            }
            if !range_runs.is_empty() {
                report["range_run_maps"] = serde_json::Value::Array(range_runs);
            }
            if !borrowed_reshapes.is_empty() {
                report["borrowed_reshapes"] = serde_json::json!(borrowed_reshapes);
            }
            if !row_generators.is_empty() {
                report["closed_row_generators"] = serde_json::json!(row_generators);
            }
            report["transpose_product_views"] = serde_json::json!(view_decisions);
            let gram_diagonals = product_views.iter().filter_map(|(&site, view)| {
                let super::numeric_matrices::ProductView::SameSourceGram { diagonal_fill: Some(fill) } = view else {
                    return None;
                };
                Some(serde_json::json!({"site":site,"fill_bits":format!("{fill:016x}")}))
            }).collect::<Vec<_>>();
            if !gram_diagonals.is_empty() {
                report["dead_gram_diagonals"] = serde_json::json!(gram_diagonals);
            }
            if !fused_sums.is_empty() {
                report["fused_ordered_sums"] = serde_json::json!(
                    fused_sums.iter().map(|sum| sum.summary()).collect::<Vec<_>>()
                );
            }
            if !fused_scaling.is_empty() {
                report["fused_matrix_scaling"] = serde_json::json!(
                    fused_scaling.iter().map(|scaling| scaling.summary()).collect::<Vec<_>>()
                );
            }
            if !connected_updates.is_empty() {
                report["connected_outer_products"] = serde_json::json!(
                    connected_updates.iter().map(|updates| updates.summary()).collect::<Vec<_>>()
                );
            }
            if !fused_outer_updates.is_empty() {
                report["fused_outer_updates"] = serde_json::json!(
                    fused_outer_updates.iter().map(|updates| updates.summary()).collect::<Vec<_>>()
                );
            }
            if !fused_columns.is_empty() {
                report["fused_column_epilogues"] = serde_json::json!(
                    fused_columns.iter().map(|column| column.summary()).collect::<Vec<_>>()
                );
            }
            if let Some((function, name)) = biased_leaf {
                report["biased_column_product_leaf"] =
                    column_product::define(module, function, &biased_sites, &name, true)?;
            }
            let phase_result = if let [phase] = phases.as_slice()
                && worker.is_none() && !partitioned && !is_helper && checked_symbol == symbol
            {
                phase.result_reservation()
            } else {
                None
            };
            if let Some(request) = result_reservation.or(phase_result) {
                report["result_reservation"] = request;
            }
            if !triangular_products.is_empty() {
                report["triangular_products"] = serde_json::json!(
                    triangular_products.iter().map(|product| product.summary()).collect::<Vec<_>>()
                );
            }
            if !gram_divisions.is_empty() {
                report["gram_divisions"] = serde_json::json!(
                    gram_divisions.iter().map(|division| division.summary()).collect::<Vec<_>>()
                );
            }
            if !selected_grams.is_empty() {
                report["selected_gram_epilogues"] = serde_json::json!(
                    selected_grams.iter().map(|gram| gram.summary()).collect::<Vec<_>>()
                );
            }
            if !projections.is_empty() {
                report["projection_transitions"] = serde_json::json!(projections.iter().map(|p|p.summary()).collect::<Vec<_>>());
            }
            report["bit_counts"] = serde_json::json!(bit_counts);
            report["native_string_classes"] = serde_json::json!(
                shared
                    .classes
                    .iter()
                    .filter(|p| flow.reachable[p.producer])
                    .map(|p| p.summary())
                    .collect::<Vec<_>>()
            );
            if let Some(current_predicates) = current_predicates {
                report["current_predicates"] = serde_json::json!(current_predicates);
            }
            if let Some(identity_routes) = identity_routes {
                report["identity_route_forwarding"] = serde_json::json!(identity_routes);
            }
            if !reductions.is_empty() {
                report["widening_reductions"] =
                    serde_json::json!(reductions.keys().collect::<Vec<_>>());
            }
            if !gather_folds.is_empty() {
                report["ordered_gather_folds"] = serde_json::json!(gather_folds);
            }
            if !map_squares.is_empty() {
                report["map_square_folds"] = serde_json::json!(map_squares.keys().collect::<Vec<_>>());
            }
            if !square_folds.is_empty() {
                report["ordered_square_folds"] = serde_json::json!(square_folds.keys().collect::<Vec<_>>());
            }
            let mut run_reports: BTreeMap<_, Vec<_>> = BTreeMap::new();
            for (name, summary) in indexed_runs.values().map(private_indexed_runs::Run::summary) {
                run_reports.entry(name).or_default().push(summary);
            }
            for (name, summaries) in run_reports {
                report[name] = serde_json::json!(summaries);
            }
            report
        })
    };
    #[cfg(feature = "early-region-emission")]
    if let Some(split) = &early {
        let helper = emit_body(
            module,
            InputOwnership::Ordinary,
            Some(super::early_units::View {
                split,
                helper: true,
            }),
        )?;
        let mut root = emit_body(
            module,
            InputOwnership::Ordinary,
            Some(super::early_units::View {
                split,
                helper: false,
            }),
        )?;
        widening_reduction::define(module, &reduction_functions)?;
        let mut summary = split.summary();
        summary["helper"] = helper;
        root["early_source_region"] = summary;
        return Ok(root);
    }
    let split_owners = cfg!(all(target_arch = "aarch64", target_os = "macos"))
        && memory && worker.is_none() && workers.is_empty() && !observe
        && route_sites.is_empty() && !route_locations && !use_seed
        && shared.classes.is_empty()
        && !compiler_inputs.has_diagnostic_environment()
        && matches!(phases.as_slice(), [phase] if phase.uses_reflected_updates());
    let input_ownership = if split_owners {
        // The reflected phase stays shared. Its first source write can create
        // a unique bank on either route. Only initial owner work is versioned.
        emit_body(
            module, InputOwnership::OwnedFallback,
            #[cfg(feature = "early-region-emission")]
            None,
        )?;
        let mut signature = module.make_signature();
        signature.params = vec![AbiParam::new(types::I64); 3];
        signature.returns = vec![AbiParam::new(types::I64); 2];
        let owned = module.declare_function(OWNED_ENTRY_FALLBACK, Linkage::Local, &signature)
            .map_err(backend)?;
        InputOwnership::Borrowed(owned)
    } else {
        InputOwnership::Ordinary
    };
    let mut report = emit_body(
        module,
        input_ownership,
        #[cfg(feature = "early-region-emission")]
        None,
    )?;
    if split_owners {
        report["initial_owner_fallback"] = serde_json::json!(OWNED_ENTRY_FALLBACK);
    }
    widening_reduction::define(module, &reduction_functions)?;
    if let Some(function) = square_fold_function {
        ordered_square_folds::define(module, function)?;
    }
    if let Some(function) = division_function {
        scalar_division::define(module, function)?;
    }
    if let Some(function) = column_function {
        report["column_product_leaf"] =
            column_product::define(module, function, &column_sites, column_product::SYMBOL, false)?;
    }
    if let Some(proofs) = seed_proofs {
        report["seeded_histogram_proofs"] = serde_json::json!(proofs);
        report["seeded_histograms"] = serde_json::json!(
            seeded
                .values()
                .map(|route| &route.summary)
                .collect::<Vec<_>>()
        );
    }
    Ok(report)
}
