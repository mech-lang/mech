//! Fold proved native branches, then retire unreachable blocks and values
//! with no path to control or effects before the single backend data pass.
//! Trapping loads, source failures and work debits retain their ordering.
mod adjacent_addresses;
pub(in crate::native_artifact) mod admitted_lengths;
pub(in crate::native_artifact) mod admitted_spans;
pub(in crate::native_artifact) mod argument_jumps;
mod boolean_words;
pub(in crate::native_artifact) mod bounded_byte_histogram;
mod branch_outcomes;
pub(in crate::native_artifact) mod checked_adds;
pub(in crate::native_artifact) mod compared_bytes;
pub(in crate::native_artifact) mod composed_reads;
mod current_predicates;
mod dead_values;
pub(in crate::native_artifact) mod defaulted_loads;
pub(in crate::native_artifact) mod defaulted_read_setup;
pub(in crate::native_artifact) mod empty_jumps;
mod fixed_trip_loops;
pub(in crate::native_artifact) mod future_store;
pub(in crate::native_artifact) mod grouped_histogram;
#[cfg(feature = "canonical-native-program-host")]
pub(in crate::native_artifact) mod guarded_diamonds;
pub(in crate::native_artifact) mod identity_routes;
mod route_sequence;
pub(in crate::native_artifact) use route_sequence::{
    ForwardedRoute, IdentityRouteOptions, RouteCleanup, RouteSequence,
};
pub(in crate::native_artifact) mod immutable_word_reads;
pub(in crate::native_artifact) mod independent_private_read;
pub(in crate::native_artifact) mod indexed_addresses;
mod inverse_bitcasts;
mod known_widths;
#[cfg(feature = "canonical-native-program-host")]
pub(in crate::native_artifact) mod linear_blocks;
mod local_phis;
pub(in crate::native_artifact) mod narrow_bits;
pub(in crate::native_artifact) mod packed_halfword_reads;
pub(in crate::native_artifact) mod prefix_masks;
mod preheaders;
pub(in crate::native_artifact) mod reduction_bound;
pub(in crate::native_artifact) mod reduction_rotation;
mod repeated_bounds;
mod route_uses;
#[cfg(feature = "canonical-native-program-host")]
pub(in crate::native_artifact) mod scalar_diamonds;
pub(in crate::native_artifact) mod selected_continuations;
mod selected_homes;
mod selected_increments;
mod selected_ranges;
mod selected_values;
pub(in crate::native_artifact) mod shared_clamp;
pub(in crate::native_artifact) mod sliding_products;
mod tagged_store_tail;
mod threaded_edges;
mod unsigned_intervals;
mod window_bounds;
mod word_ranges;
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::codegen::compilation_policy::CleanupVerification;
use crate::native_artifact::codegen::control::CfgCleanup;
use crate::native_artifact::codegen::options::{CompilationControls, OptimizationPass};
use crate::native_artifact::compiler::backend;
use cranelift_codegen::Context;
use cranelift_codegen::ir::{
    Block, Function, InstBuilder, InstructionData, Opcode, Value, ValueDef, condcodes::IntCC,
};
use cranelift_codegen::isa::TargetIsa;
pub(in crate::native_artifact::program) use dead_values::eliminate as eliminate_dead_values;
pub(in crate::native_artifact::program) use known_widths::admit_loop_masks;
pub(in crate::native_artifact::program) use local_phis::controller_passthrough;
pub(in crate::native_artifact::program) use local_phis::{
    incoming as incoming_block_arguments, uniform_argument as uniform_block_argument,
};
pub(in crate::native_artifact::program) use selected_values::unsigned_minimum;

pub(in crate::native_artifact::program) fn carry_branch_outcomes(
    context: &mut Context,
    isa: &dyn TargetIsa,
    fold_inverted_uses: bool,
) -> Result<usize, NativeCompileError> {
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let joins = branch_outcomes::carry(
        &mut context.func,
        &context.cfg,
        &context.domtree,
        fold_inverted_uses,
    );
    if joins != 0 {
        if fold_inverted_uses {
            context.resolve_all_aliases();
        }
        context.verify(isa).map_err(backend)?;
    }
    Ok(joins)
}

pub(in crate::native_artifact::program) fn specialize_tagged_store_tails(
    context: &mut Context,
    isa: &dyn TargetIsa,
    mut observe: impl FnMut(cranelift_codegen::ir::Inst, [cranelift_codegen::ir::Inst; 2]),
) -> Result<usize, NativeCompileError> {
    context.resolve_all_aliases();
    context.compute_cfg();
    let mut changed = 0;
    // Each specialization copies a bounded tail. Cap growth per function.
    for _ in 0..MAX_ROUNDS {
        let Some((source, copies)) = tagged_store_tail::specialize(&mut context.func, &context.cfg) else {
            break;
        };
        observe(source, copies);
        context.flowgraph();
        context.eliminate_unreachable_code(isa).map_err(backend)?;
        changed += 1;
    }
    if changed != 0 {
        context.verify(isa).map_err(backend)?;
    }
    Ok(changed)
}

const MAX_ROUNDS: usize = 8;
const MAX_CONSTANT_DEPTH: usize = 16;
const MAX_CONSTANT_STEPS: usize = 64;

mod boolean_conditions;
pub(in crate::native_artifact::program) use boolean_conditions::{masked_integer_comparison, widened_integer_comparison};

fn counts(function: &Function) -> (usize, usize) {
    (
        function.layout.blocks().count(),
        function
            .layout
            .blocks()
            .map(|block| function.layout.block_insts(block).count())
            .sum(),
    )
}
fn integer_mask(bits: u32) -> Option<u64> {
    (bits > 0 && bits <= 64).then(|| u64::MAX >> (64 - bits))
}

fn signed_word(value: u64, bits: u32) -> i64 {
    ((value << (64 - bits)) as i64) >> (64 - bits)
}

fn integer_comparison(condition: IntCC, left: u64, right: u64, bits: u32) -> bool {
    use IntCC::*;
    match condition {
        Equal => left == right,
        NotEqual => left != right,
        UnsignedLessThan => left < right,
        UnsignedGreaterThanOrEqual => left >= right,
        UnsignedGreaterThan => left > right,
        UnsignedLessThanOrEqual => left <= right,
        SignedLessThan => signed_word(left, bits) < signed_word(right, bits),
        SignedGreaterThanOrEqual => signed_word(left, bits) >= signed_word(right, bits),
        SignedGreaterThan => signed_word(left, bits) > signed_word(right, bits),
        SignedLessThanOrEqual => signed_word(left, bits) <= signed_word(right, bits),
    }
}

// Only actual constant integer expressions qualify. This evaluator never
// reads a source home, memory, a block parameter or a call result; each root
// has both a depth bound and a shared step budget. Unsupported/trapping
// expressions retain their branch. Work/debits are separate emitted effects.
pub(super) fn constant_integer(
    function: &Function,
    value: Value,
    depth: usize,
    steps: &mut usize,
) -> Option<u64> {
    constant_integer_with(function, value, depth, steps, &|_| None)
}

fn constant_integer_with(
    function: &Function,
    value: Value,
    depth: usize,
    steps: &mut usize,
    bound: &impl Fn(Value) -> Option<u64>,
) -> Option<u64> {
    if depth == 0 || *steps == 0 {
        return None;
    }
    *steps -= 1;
    let value = function.dfg.resolve_aliases(value);
    let ty = function.dfg.value_type(value);
    if !ty.is_int() {
        return None;
    }
    let mask = integer_mask(ty.bits())?;
    if let Some(known) = bound(value) {
        return Some(known & mask);
    }
    let ValueDef::Result(inst, 0) = function.dfg.value_def(value) else {
        return None;
    };
    let mut get = |argument| constant_integer_with(function, argument, depth - 1, steps, bound);
    let result = match function.dfg.insts[inst] {
        InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
            ..
        } => imm.bits() as u64,
        InstructionData::Unary { opcode, arg } => match opcode {
            Opcode::Uextend | Opcode::Ireduce => get(arg)?,
            Opcode::Sextend => signed_word(get(arg)?, function.dfg.value_type(arg).bits()) as u64,
            _ => return None,
        },
        InstructionData::IntCompare { cond, args, .. } => {
            let [left, right] = args;
            if function.dfg.value_type(left) != function.dfg.value_type(right) {
                return None;
            }
            let bits = function.dfg.value_type(left).bits();
            integer_mask(bits)?;
            if function.dfg.resolve_aliases(left) == function.dfg.resolve_aliases(right) {
                // The two uses refer to the same already-computed scalar.
                // Its producer, including any load/call/trap, stays in place.
                return Some(u64::from(integer_comparison(cond, 0, 0, bits)));
            }
            u64::from(integer_comparison(cond, get(left)?, get(right)?, bits))
        }
        InstructionData::IntCompareImm { cond, arg, imm, .. } => {
            let bits = function.dfg.value_type(arg).bits();
            let right = imm.bits() as u64 & integer_mask(bits)?;
            u64::from(integer_comparison(cond, get(arg)?, right, bits))
        }
        InstructionData::Binary { opcode, args } => {
            let [left, right] = args.map(&mut get);
            let (left, right) = (left?, right?);
            match opcode {
                Opcode::Iadd => left.wrapping_add(right),
                Opcode::Isub => left.wrapping_sub(right),
                Opcode::Imul => left.wrapping_mul(right),
                Opcode::Band => left & right,
                Opcode::Bor => left | right,
                Opcode::Bxor => left ^ right,
                _ => return None,
            }
        }
        InstructionData::BinaryImm64 { opcode, arg, imm } => {
            let left = get(arg)?;
            let right = imm.bits() as u64 & mask;
            match opcode {
                Opcode::IaddImm => left.wrapping_add(right),
                Opcode::ImulImm => left.wrapping_mul(right),
                Opcode::BandImm => left & right,
                Opcode::BorImm => left | right,
                Opcode::BxorImm => left ^ right,
                _ => return None,
            }
        }
        InstructionData::Ternary {
            opcode: Opcode::Select,
            args,
        } => {
            match get(args[0]) {
                Some(condition) => get(if condition == 0 { args[2] } else { args[1] })?,
                None => {
                    let [yes, no] = [get(args[1])?, get(args[2])?];
                    (yes == no).then_some(yes)?
                }
            }
        }
        _ => return None,
    };
    Some(result & mask)
}

pub(in crate::native_artifact::program) fn exact_integer(function: &Function, value: Value) -> Option<u64> {
    let mut steps = MAX_CONSTANT_STEPS;
    constant_integer(function, value, MAX_CONSTANT_DEPTH, &mut steps)
}

pub(in crate::native_artifact::program) fn exact_integer_with(
    function: &Function,
    value: Value,
    bound: impl Fn(Value) -> Option<u64>,
) -> Option<u64> {
    let mut steps = MAX_CONSTANT_STEPS;
    constant_integer_with(function, value, MAX_CONSTANT_DEPTH, &mut steps, &bound)
}

fn constant_condition(function: &Function, value: Value) -> Option<bool> {
    exact_integer(function, value).map(|value| value != 0)
}
fn fold(function: &mut Function) -> usize {
    let mut facts = word_ranges::Facts::new(function);
    let changes = function
        .layout
        .blocks()
        .filter_map(|block| {
            let inst = function.layout.last_inst(block)?;
            let InstructionData::Brif { arg, blocks, .. } = &function.dfg.insts[inst] else {
                return None;
            };
            let condition = constant_condition(function, *arg).or_else(|| facts.condition(*arg))?;
            let selected = &blocks[usize::from(!condition)];
            Some((
                inst,
                selected.block(&function.dfg.value_lists),
                selected.args(&function.dfg.value_lists).collect::<Vec<_>>(),
            ))
        })
        .collect::<Vec<_>>();
    for (inst, target, args) in &changes {
        function.dfg.replace(*inst).jump(*target, args);
    }
    changes.len()
}

// Backend data optimization also knows these identities, but it runs after
// invariant block-parameter removal. Resolve them first so a loop's x+0
// recurrence does not look like a new independent value to that earlier pass.
// Only one-result, same-width, scalar wrapping integer operations qualify.
// Operand producers and every separately emitted check/debit remain intact.
fn identity_operand(function: &Function, inst: cranelift_codegen::ir::Inst) -> Option<Value> {
    let &[result] = function.dfg.inst_results(inst) else {
        return None;
    };
    let ty = function.dfg.value_type(result);
    if !ty.is_int() {
        return None;
    }
    let mask = integer_mask(ty.bits())?;
    let literal = |value| {
        let mut steps = MAX_CONSTANT_STEPS;
        constant_integer(function, value, MAX_CONSTANT_DEPTH, &mut steps)
    };
    let identity = |opcode, value, constant, right| {
        let neutral = match opcode {
            Opcode::Iadd
            | Opcode::IaddImm
            | Opcode::Bor
            | Opcode::BorImm
            | Opcode::Bxor
            | Opcode::BxorImm => constant == 0,
            Opcode::Isub => right && constant == 0,
            Opcode::Imul | Opcode::ImulImm => constant == 1,
            Opcode::Band | Opcode::BandImm => constant == mask,
            _ => false,
        };
        (neutral && function.dfg.value_type(value) == ty)
            .then(|| function.dfg.resolve_aliases(value))
    };
    match function.dfg.insts[inst] {
        InstructionData::BinaryImm64 { opcode, arg, imm } => {
            identity(opcode, arg, imm.bits() as u64 & mask, true)
        }
        InstructionData::Binary {
            opcode,
            args: [left, right],
        } => {
            if let Some(constant) = literal(right) {
                if let Some(value) = identity(opcode, left, constant, true) {
                    return Some(value);
                }
            }
            literal(left).and_then(|constant| identity(opcode, right, constant, false))
        }
        _ => None,
    }
}

fn fold_identities(function: &mut Function) -> usize {
    let instructions = function
        .layout
        .blocks()
        .flat_map(|block| function.layout.block_insts(block))
        .collect::<Vec<_>>();
    let mut changed = 0;
    for inst in instructions {
        let Some(source) = identity_operand(function, inst) else {
            continue;
        };
        let result = function.dfg.inst_results(inst)[0];
        if result == source {
            continue;
        }
        function.dfg.detach_inst_results(inst);
        function.dfg.change_to_alias(result, source);
        function.layout.remove_inst(inst);
        changed += 1;
    }
    changed
}

pub(in crate::native_artifact) fn optimize(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<CfgCleanup, NativeCompileError> {
    optimize_with_forwarded_routes(controls, context, isa).map(|(report, _)| report)
}

pub(in crate::native_artifact) fn optimize_with_forwarded_routes(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<(CfgCleanup, Vec<ForwardedRoute>), NativeCompileError> {
    let mut report = optimize_ordered(controls, context, isa, true)?;
    let routes = finish_imported_passes(controls, context, isa, &mut report)?;
    Ok((report, routes))
}

// Optional compact final cleanup can repeat the ordered CFG/phi/liveness
// schedule without rerunning the imported source-specialization searches.
// Every retained fold still derives its facts from the current function.
pub(in crate::native_artifact) fn optimize_final_ordered(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<CfgCleanup, NativeCompileError> {
    optimize_ordered(controls, context, isa, true)
}

pub(in crate::native_artifact::program) fn specialize_fixed_trip_loops(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(0);
    }
    let changed = fixed_trip_loops::specialize(context);
    if changed != 0 {
        optimize_ordered(controls, context, isa, true)?;
        context.verify(isa).map_err(backend)?;
    }
    Ok(changed)
}

// Late compact packet rewrites can expose routes and addresses even after
// the earlier source range/predicate specialization has reached a fixed point.
pub(in crate::native_artifact) fn optimize_final_routes(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<CfgCleanup, NativeCompileError> {
    let mut report = optimize_final_ordered(controls, context, isa)?;
    let mut routes = RouteSequence::new(controls, context, isa, RouteCleanup::Ordered);
    report.loop_edges += routes.thread_loops()?.threaded_edges;
    report.identity_edges += routes
        .forward_identity(IdentityRouteOptions::default())?
        .threaded_edges;
    report.adjacent_addresses_reused += reuse_adjacent_addresses(controls, context, isa)?;
    (report.after_blocks, report.after_instructions) = counts(&context.func);
    Ok(report)
}

pub(in crate::native_artifact) fn optimize_final_batched_routes(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
    ordered_finish: bool,
) -> Result<CfgCleanup, NativeCompileError> {
    let mut report = optimize_final_ordered(controls, context, isa)?;
    if !report.enabled {
        return Ok(report);
    }
    let combine_verification =
        controls.inputs().cleanup_verification() == CleanupVerification::Combined;
    let mut routes = RouteSequence::new(
        controls,
        context,
        isa,
        RouteCleanup::Structural {
            combined_verification: combine_verification,
        },
    );
    report.loop_edges = routes.thread_loops()?.threaded_edges;
    report.identity_edges = routes
        .forward_identity(IdentityRouteOptions::default())?
        .threaded_edges;
    if report.loop_edges != 0 || report.identity_edges != 0 {
        if ordered_finish {
            optimize_final_ordered(controls, context, isa)?;
        } else if controls.enabled(OptimizationPass::DemandLiveness) {
            let dead = dead_values::eliminate(&mut context.func);
            report.dead_parameters_removed += dead.parameters;
            report.dead_instructions_removed += dead.instructions;
            report.dead_loads_removed += dead.loads;
        }
        context.verify(isa).map_err(backend)?;
    }
    report.adjacent_addresses_reused += reuse_adjacent_addresses(controls, context, isa)?;
    (report.after_blocks, report.after_instructions) = counts(&context.func);
    Ok(report)
}

// Numeric range proofs still consume exact equality-to-one facts on phi
// words. Keep that vocabulary until the existing guard pass has finished.
pub(in crate::native_artifact) fn optimize_before_unsigned_guards(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<CfgCleanup, NativeCompileError> {
    optimize_ordered(controls, context, isa, false)
}

pub(in crate::native_artifact) fn finish_boolean_conditions(
    controls: &CompilationControls,
    context: &mut Context,
    report: &mut CfgCleanup,
) {
    if !report.enabled || !controls.enabled(OptimizationPass::BooleanConditions) {
        return;
    }
    let simplified = boolean_conditions::optimize(&mut context.func);
    report.boolean_conditions_simplified += simplified;
    if simplified != 0 {
        // Inverted tests swap successor order. Even with the same edge set,
        // Cranelift's cached postorder must be refreshed.
        context.compute_cfg();
        context.compute_domtree();
    }
}

fn optimize_ordered(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
    early_boolean_conditions: bool,
) -> Result<CfgCleanup, NativeCompileError> {
    let (before_blocks, before_instructions) = counts(&context.func);

    let enabled = !!controls.enabled(OptimizationPass::CfgCleanup);
    let mut report = CfgCleanup {
        enabled,
        rounds: 0,
        constant_branches_removed: 0,
        neutral_operations_removed: 0,
        inverse_bitcasts_removed: 0,
        boolean_conditions_simplified: 0,
        unsigned_intervals_combined: 0,
        selected_range_branches_removed: 0,
        boolean_phi_values: 0,
        known_width_branches_removed: 0,
        current_predicate_branches: 0,
        selected_home_constant_operands: 0,
        selected_home_merge_parameters: 0,
        selected_increment_guards_removed: 0,
        identity_edges: 0,
        loop_edges: 0,
        bitwise_constant_branches: 0,
        window_bounds_combined: 0,
        ordered_capture_spans: 0,
        adjacent_addresses_reused: 0,
        before_blocks,
        before_instructions,
        after_blocks: before_blocks,
        after_instructions: before_instructions,
        fixed_point: !enabled,
        pre_codegen_data_passes: 0,
        local_phi_parameters_removed: 0,
        local_phi_preheaders: 0,
        dead_parameters_removed: 0,
        dead_instructions_removed: 0,
        dead_loads_removed: 0,
    };
    if !enabled {
        return Ok(report);
    }
    // Retire proved source specializations BEFORE data optimization. Running
    // the egraph repeatedly here and once again in define_function can change
    // placement/rematerialization and increase register pressure. Leave exactly
    // one ordinary data/speed pass to the final backend compilation.
    for _ in 0..MAX_ROUNDS {
        if controls.enabled(OptimizationPass::InverseBitcasts) {
            report.inverse_bitcasts_removed += inverse_bitcasts::fold(&mut context.func);
        }
        if controls.enabled(OptimizationPass::EarlyIdentities) {
            report.neutral_operations_removed += fold_identities(&mut context.func);
        }
        context
            .compute_flowgraph_and_cleanup(isa)
            .map_err(backend)?;
        if early_boolean_conditions {
            finish_boolean_conditions(controls, context, &mut report);
        }
        report.rounds += 1;
        let removed = fold(&mut context.func);
        report.constant_branches_removed += removed;
        if removed == 0 {
            report.fixed_point = true;
            break;
        }
    }
    // A zero-fold round already ended with valid reachability and cleaned phi
    // inputs. Repeating that exact sweep cannot expose another branch. Only a
    // final fold at the round limit leaves changed edges requiring cleanup.
    if !report.fixed_point {
        context
            .compute_flowgraph_and_cleanup(isa)
            .map_err(backend)?;
    }
    report.local_phi_preheaders =
        preheaders::normalize(&mut context.func, &context.cfg, &context.domtree);
    if report.local_phi_preheaders != 0 {
        context.compute_cfg();
        context.compute_domtree();
    }
    report.local_phi_parameters_removed =
        local_phis::simplify(&mut context.func, &context.cfg, &context.domtree);
    report.unsigned_intervals_combined = unsigned_intervals::combine(&mut context.func);
    (
        report.selected_range_branches_removed,
        report.boolean_phi_values,
    ) = selected_ranges::fold(&mut context.func, &context.cfg, &context.domtree);
    if report.selected_range_branches_removed != 0 {
        context
            .compute_flowgraph_and_cleanup(isa)
            .map_err(backend)?;
    }
    if controls.enabled(OptimizationPass::ProvedWordWidths) {
        report.known_width_branches_removed =
            known_widths::fold(&mut context.func, &context.cfg, &context.domtree);
        if report.known_width_branches_removed != 0 {
            context
                .compute_flowgraph_and_cleanup(isa)
                .map_err(backend)?;
        }
    }
    if controls.enabled(OptimizationPass::InverseBitcasts) {
        report.inverse_bitcasts_removed += inverse_bitcasts::fold(&mut context.func);
    }
    if controls.enabled(OptimizationPass::DemandLiveness) {
        let dead = dead_values::eliminate(&mut context.func);
        report.dead_parameters_removed = dead.parameters;
        report.dead_instructions_removed = dead.instructions;
        report.dead_loads_removed = dead.loads;
    }
    let (blocks, instructions) = counts(&context.func);
    report.after_blocks = blocks;
    report.after_instructions = instructions;

    Ok(report)
}

#[cfg(test)]
mod tests;

pub(in crate::native_artifact) fn forward_identity_routes(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<identity_routes::Report, NativeCompileError> {
    forward_identity_routes_from(controls, context, isa, None, false)
}

pub(in crate::native_artifact) fn forward_identity_routes_from(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
    origins: Option<&[Block]>,
    equate_transports: bool,
) -> Result<identity_routes::Report, NativeCompileError> {
    RouteSequence::new(controls, context, isa, RouteCleanup::Ordered)
        .forward_identity(IdentityRouteOptions::new(origins, equate_transports))
}

pub(in crate::native_artifact) fn refine_current_predicates(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<current_predicates::Report, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup)
        || !controls.enabled(OptimizationPass::CurrentPredicates)
    {
        return Ok(current_predicates::Report::default());
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let report = current_predicates::fold(&mut context.func, &context.cfg, &context.domtree);
    if report.removed_branches != 0 {
        optimize_ordered(controls, context, isa, true)?;
        context.resolve_all_aliases();
        context.verify(isa).map_err(backend)?;
    }
    Ok(report)
}
pub(in crate::native_artifact) fn reuse_dominating_window_facts(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let replaced = current_predicates::relations::fold(
        controls.inputs(),
        &mut context.func,
        &context.cfg,
        &context.domtree,
    );
    if replaced != 0 {
        context
            .compute_flowgraph_and_cleanup(isa)
            .map_err(backend)?;
        context.verify(isa).map_err(backend)?;
    }
    Ok(replaced)
}

enum ScalarSpanProof {
    CheckedWindow,
    SelectedRead,
    PackedBase { offsets: bool },
}

pub(in crate::native_artifact) fn prove_scalar_spans(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    fold_scalar_span_guards(controls, context, isa, ScalarSpanProof::CheckedWindow)
}

pub(in crate::native_artifact) fn prove_packed_bases(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
    offsets: bool,
) -> Result<usize, NativeCompileError> {
    fold_scalar_span_guards(
        controls,
        context,
        isa,
        ScalarSpanProof::PackedBase { offsets },
    )
}

/// Shrink the arguments live on hot loop edges before single-pass allocation.
#[cfg(feature = "canonical-native-program-host")]
pub(in crate::native_artifact) fn coalesce_text_loop_arguments(context: &mut Context) {
    context.flowgraph();
    local_phis::simplify(&mut context.func, &context.cfg, &context.domtree);
    local_phis::identical_arguments::coalesce(&mut context.func, &context.cfg, &context.domtree);
    local_phis::coalesce_parallel(&mut context.func, &context.cfg);
}

pub(in crate::native_artifact) fn coalesce_equal_join_arguments(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    let removed = local_phis::equal_arguments::simplify(&mut context.func, &context.cfg);
    if removed != 0 {
        context.resolve_all_aliases();
        let branches = fold(&mut context.func);
        if branches != 0 {
            context
                .compute_flowgraph_and_cleanup(isa)
                .map_err(backend)?;
            if controls
                .inputs()
                .var_os("MECH_INSPECT_PHASE_CLIF")
                .is_some()
            {
                eprintln!("constant branches after equal argument coalescing: {branches}");
            }
        }
        context.verify(isa).map_err(backend)?;
    }
    Ok(removed)
}

pub(in crate::native_artifact::program) fn coalesce_parallel_join_arguments(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    let removed = local_phis::coalesce_parallel(&mut context.func, &context.cfg);
    if removed != 0 {
        context.resolve_all_aliases();
        context.verify(isa).map_err(backend)?;
    }
    Ok(removed)
}

pub(in crate::native_artifact::program) fn coalesce_identical_join_arguments(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.flowgraph();
    let removed = local_phis::identical_arguments::coalesce(
        &mut context.func,
        &context.cfg,
        &context.domtree,
    );
    if removed != 0 {
        context.resolve_all_aliases();
        context.verify(isa).map_err(backend)?;
    }
    Ok(removed)
}

pub(in crate::native_artifact::program) fn coalesce_literal_join_arguments(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
    fold_branches: bool,
) -> Result<(usize, usize), NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok((0, 0));
    }
    context.resolve_all_aliases();
    context.flowgraph();
    let literals = local_phis::literal_arguments::coalesce(&mut context.func, &context.domtree);
    if literals == 0 {
        return Ok((0, 0));
    }
    context.eliminate_unreachable_code(isa).map_err(backend)?;
    context.flowgraph();
    let parameters = |function: &Function| {
        function
            .layout
            .blocks()
            .map(|block| function.dfg.block_params(block).len())
            .sum::<usize>()
    };
    let before = parameters(&context.func);
    context.remove_constant_phis(isa).map_err(backend)?;
    context.resolve_all_aliases();
    let removed = before - parameters(&context.func);
    if fold_branches && fold(&mut context.func) != 0 {
        context.flowgraph();
        context.eliminate_unreachable_code(isa).map_err(backend)?;
        context.flowgraph();
        context.remove_constant_phis(isa).map_err(backend)?;
        context.resolve_all_aliases();
    }
    context.verify(isa).map_err(backend)?;
    Ok((literals, removed))
}

pub(in crate::native_artifact::program) fn byte_count_bounds(
    context: &Context,
    counts: &std::collections::BTreeSet<Value>,
) -> std::collections::BTreeMap<Value, u8> {
    if counts.is_empty() {
        return Default::default();
    }
    known_widths::byte_counts(&context.func, &context.cfg, counts)
}

pub(in crate::native_artifact::program) fn zero_words(
    context: &Context,
    words: &std::collections::BTreeSet<Value>,
) -> std::collections::BTreeSet<Value> {
    byte_count_bounds(context, words).into_iter()
        .filter_map(|(word, maximum)| (maximum == 0 && words.contains(&word)).then_some(word))
        .collect()
}

pub(in crate::native_artifact::program) fn fold_proved_byte_counts(
    context: &mut Context,
    isa: &dyn TargetIsa,
    counts: &std::collections::BTreeSet<Value>,
) -> Result<(), NativeCompileError> {
    if counts.is_empty() {
        return Ok(());
    }
    context.flowgraph();
    if known_widths::fold_byte_counts(&mut context.func, &context.cfg, &context.domtree, counts) != 0 {
        context.compute_flowgraph_and_cleanup(isa).map_err(backend)?;
    }
    Ok(())
}

pub(in crate::native_artifact::program) fn positive_word(
    function: &Function,
    cfg: &cranelift_codegen::flowgraph::ControlFlowGraph,
    value: Value,
) -> bool {
    function.dfg.value_type(value) == cranelift_codegen::ir::types::I64
        && word_ranges::Facts::across_edges(function, cfg, None)
            .value_range(value)
            .is_some_and(|range| range.0 > 0)
}

pub(in crate::native_artifact) fn reuse_selected_read_bounds(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    fold_scalar_span_guards(controls, context, isa, ScalarSpanProof::SelectedRead)
}

fn fold_scalar_span_guards(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
    source: ScalarSpanProof,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let replaced = current_predicates::scalar_spans::fold(
        &mut context.func,
        &context.cfg,
        &context.domtree,
        source,
    );
    if replaced != 0 {
        context
            .compute_flowgraph_and_cleanup(isa)
            .map_err(backend)?;
        context.verify(isa).map_err(backend)?;
    }
    Ok(replaced)
}

pub(in crate::native_artifact) fn fold_proved_widths(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup)
        || !controls.enabled(OptimizationPass::ProvedWordWidths)
    {
        return Ok(0);
    }
    context.compute_cfg();
    context.compute_domtree();
    let removed = known_widths::fold(&mut context.func, &context.cfg, &context.domtree);
    if removed != 0 {
        optimize_ordered(controls, context, isa, true)?;
        context.resolve_all_aliases();
        context.verify(isa).map_err(backend)?;
    }
    Ok(removed)
}

pub(in crate::native_artifact) fn fold_selected_value_ranges(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup)
        || !controls.enabled(OptimizationPass::ProvedWordWidths)
    {
        return Ok(0);
    }
    context.compute_cfg();
    context.compute_domtree();
    let ranges = selected_values::fold(&mut context.func, &context.cfg, &context.domtree);
    if ranges != 0 {
        context.compute_cfg();
        context.compute_domtree();
    }
    let widths = known_widths::fold_selected(&mut context.func, &context.cfg, &context.domtree);
    let removed = ranges + widths;
    if removed != 0 {
        optimize_ordered(controls, context, isa, true)?;
        context.resolve_all_aliases();
        context.verify(isa).map_err(backend)?;
    }
    Ok(removed)
}

pub(in crate::native_artifact) fn compose_readonly_lookups<M: cranelift_module::Module>(
    controls: &CompilationControls,
    context: &mut Context,
    module: &mut M,
    tables: &mut composed_reads::DenseTables,
    capture: &composed_reads::Capture<'_>,
    record: impl FnOnce(&mut Context, composed_reads::DenseSelection) -> Result<(), NativeCompileError>,
) -> Result<Option<(composed_reads::Admission, Vec<ForwardedRoute>)>, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(None);
    }
    context.compute_cfg();
    context.compute_domtree();
    let selected = composed_reads::compose(
        controls.inputs(),
        module,
        tables,
        &mut context.func,
        &context.cfg,
        &context.domtree,
        capture,
    )?;
    let Some((admission, loads)) = selected else { return Ok(None) };
    if let Some(loads) = loads {
        record(context, loads)?;
    }
    let (_, routes) = optimize_with_forwarded_routes(controls, context, module.isa())?;
    context.verify(module.isa()).map_err(backend)?;
    Ok(Some((admission, routes)))
}

pub(in crate::native_artifact) fn fold_ordered_capture_spans(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup)
        || !controls.enabled(OptimizationPass::OrderedCaptureSpans)
    {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let selected =
        window_bounds::ordered_spans::fold(&mut context.func, &context.cfg, &context.domtree);
    if selected != 0 {
        context.verify(isa).map_err(backend)?;
    }
    Ok(selected)
}

pub(in crate::native_artifact) fn reuse_adjacent_addresses(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup)
        || !controls.enabled(OptimizationPass::AdjacentAddresses)
    {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let changed = adjacent_addresses::fold(&mut context.func, &context.cfg, &context.domtree);
    if changed != 0 {
        context.verify(isa).map_err(backend)?;
    }
    Ok(changed)
}

pub(in crate::native_artifact) fn combine_window_bounds(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup)
        || !controls.enabled(OptimizationPass::FixedWindowBounds)
    {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let removed = window_bounds::combine(&mut context.func, &context.cfg, &context.domtree);
    if removed != 0 {
        optimize_ordered(controls, context, isa, true)?;
        context.resolve_all_aliases();
        context.verify(isa).map_err(backend)?;
    }
    Ok(removed)
}

/// A current loop edge may bypass proved pure dispatch, carrying live-outs
/// through typed destination phis. Ordinary entries keep their original route.
pub(in crate::native_artifact) fn thread_loop_edges(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<threaded_edges::Report, NativeCompileError> {
    RouteSequence::new(controls, context, isa, RouteCleanup::Ordered).thread_loops()
}

/// Run retained DEFLATE SSA passes after the ordinary checked numeric guard
/// proofs. They consume immutable machine words, never runtime permissions.
pub(in crate::native_artifact) fn finish_imported_passes(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
    report: &mut CfgCleanup,
) -> Result<Vec<ForwardedRoute>, NativeCompileError> {
    if !report.enabled {
        return Ok(Vec::new());
    }
    if controls.enabled(OptimizationPass::ScopedBitwiseConstants) {
        let changed = fold_bitwise_constants(controls, &mut context.func);
        report.bitwise_constant_branches += changed;
        if changed != 0 {
            optimize_ordered(controls, context, isa, true)?;
        }
    }
    let mut routes = RouteSequence::new(controls, context, isa, RouteCleanup::Ordered);
    let threaded = routes.thread_loops()?;
    let forwarded = routes.forward_identity(IdentityRouteOptions::default())?;
    report.loop_edges += threaded.threaded_edges;
    report.identity_edges += forwarded.threaded_edges;
    report.current_predicate_branches +=
        refine_current_predicates(controls, context, isa)?.removed_branches;
    report.known_width_branches_removed += fold_proved_widths(controls, context, isa)?;
    report.window_bounds_combined += combine_window_bounds(controls, context, isa)?;
    report.ordered_capture_spans += fold_ordered_capture_spans(controls, context, isa)?;
    report.adjacent_addresses_reused += reuse_adjacent_addresses(controls, context, isa)?;
    let homes = rematerialize_boolean_homes(controls, context, isa)?;
    report.selected_home_constant_operands += homes.constant_operands;
    report.selected_home_merge_parameters += homes.merge_parameters;
    if controls.enabled(OptimizationPass::SelectedUnsignedIncrements) {
        context.compute_cfg();
        context.compute_domtree();
        let removed = selected_increments::optimize(
            controls.inputs(),
            &mut context.func,
            &context.cfg,
            &context.domtree,
        );
        report.selected_increment_guards_removed += removed;
        if removed != 0 {
            optimize_ordered(controls, context, isa, true)?;
            context.resolve_all_aliases();
            context.verify(isa).map_err(backend)?;
        }
    }
    (report.after_blocks, report.after_instructions) = counts(&context.func);
    Ok(threaded.rewrites.into_iter().chain(forwarded.rewrites).collect())
}

pub(in crate::native_artifact) fn rematerialize_boolean_homes(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<selected_homes::Report, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup)
        || !controls.enabled(OptimizationPass::ScalarEdgeHomes)
    {
        return Ok(selected_homes::Report::default());
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let report = selected_homes::optimize(&mut context.func, &context.cfg, &context.domtree);
    if report.constant_operands != 0 || report.merge_parameters != 0 {
        optimize_ordered(controls, context, isa, true)?;
        context.resolve_all_aliases();
        context.verify(isa).map_err(backend)?;
    }
    Ok(report)
}

pub(in crate::native_artifact) fn fold_bitwise_constants(
    controls: &CompilationControls,
    function: &mut Function,
) -> usize {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return 0;
    }
    let mut facts = word_ranges::Facts::with_bitwise_constants(function);
    let changes = function
        .layout
        .blocks()
        .filter_map(|block| {
            let inst = function.layout.last_inst(block)?;
            let InstructionData::Brif { arg, blocks, .. } = &function.dfg.insts[inst] else {
                return None;
            };
            let selected = &blocks[usize::from(!facts.condition(*arg)?)];
            Some((
                inst,
                selected.block(&function.dfg.value_lists),
                selected.args(&function.dfg.value_lists).collect::<Vec<_>>(),
            ))
        })
        .collect::<Vec<_>>();
    for (inst, target, args) in &changes {
        function.dfg.replace(*inst).jump(*target, args);
    }
    changes.len()
}

/// Route a repeated unsigned check to its original rejection on the first false edge.
pub(in crate::native_artifact) fn share_repeated_bounds(
    controls: &CompilationControls,
    context: &mut Context,
    isa: &dyn TargetIsa,
) -> Result<usize, NativeCompileError> {
    if !controls.enabled(OptimizationPass::CfgCleanup) {
        return Ok(0);
    }
    context.resolve_all_aliases();
    context.compute_cfg();
    context.compute_domtree();
    let changed = repeated_bounds::fold(&mut context.func, &context.domtree);
    if changed != 0 {
        context
            .compute_flowgraph_and_cleanup(isa)
            .map_err(backend)?;
        context.verify(isa).map_err(backend)?;
    }
    Ok(changed)
}

#[cfg(test)]
mod verified_cleanup_tests;

#[cfg(all(test, target_arch = "aarch64"))]
#[path = "i32_arithmetic_extensions_tests.rs"]
mod arithmetic_word_extensions_tests;

#[cfg(all(test, target_arch = "aarch64"))]
#[path = "byte_definition_extensions_tests.rs"]
mod byte_definition_extensions_tests;
