#!/usr/bin/env python3
"""Check deterministic memory planning and admission."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path


sys.path.insert(0, str(Path(__file__).resolve().parent))
from rust_source import rust_code


ROOT = Path(__file__).resolve().parents[1]
REQUIRED = (
    "src/core/src/memory_plan/mod.rs",
    "src/core/src/memory_plan/model.rs",
    "src/core/src/memory_plan/target.rs",
    "src/core/src/memory_plan/derive.rs",
    "src/core/src/memory_plan/implementation.rs",
    "src/core/src/memory_plan/budget.rs",
    "src/core/src/memory_plan/error.rs",
    "src/core/src/program/bytecode/writer.rs",
    "src/core/src/program/compiler/context.rs",
    "src/core/src/function/catalog.rs",
    "src/core/src/function/mod.rs",
    "src/core/src/function/specialization.rs",
    "src/engine/src/artifact/model.rs",
    "src/engine/src/artifact/compiler.rs",
    "src/engine/src/memory_planner/mod.rs",
    "src/engine/src/memory_planner/program.rs",
    "src/engine/src/memory_planner/turn.rs",
    "src/engine/src/memory_planner/resident.rs",
    "src/engine/src/memory_planner/audit.rs",
    "src/engine/src/resident/budget.rs",
    "src/engine/src/resident/general/execution.rs",
    "src/engine/src/resident/general/live.rs",
    "src/engine/src/resident/general/mod.rs",
    "src/engine/src/resident/matrix_literal.rs",
    "src/engine/src/resident/numeric/mod.rs",
    "src/compute/src/memory.rs",
    "src/compute/src/program.rs",
    "hosts/gpu/src/execution_plan.rs",
    "hosts/gpu/src/memory.rs",
    "hosts/gpu/src/batched/mod.rs",
    "src/build/src/plan/model.rs",
    "src/core/tests/memory_plan.rs",
    "src/engine/tests/memory_plan.rs",
    "src/stdlib/tests/memory_contract.rs",
    "src/compute/tests/memory_plan.rs",
    "hosts/gpu/tests/memory_plan.rs",
)

PLAN_AUTHORITIES = (
    "ProgramMemoryPlanTemplate",
    "ProgramMemoryPlan",
    "TurnMemoryPlan",
    "CallMemoryPlan",
    "ValueLayoutPlan",
    "CapacityRequirement",
    "TargetMemoryProfile",
    "ImplementationMemoryClass",
    "MemoryLifetime",
    "AliasDecision",
    "ReuseGroupId",
    "TransactionRequirement",
    "TransferPlan",
    "MemoryPlanAuditReport",
    "plan_call_memory",
    "plan_program_memory_template",
    "instantiate_program_memory_plan",
    "plan_turn_memory",
    "GpuBackingMemoryPlan",
    "plan_scalar_instruction_expansion",
)

PLANNER_ROOTS = (
    "src/core/src/memory_plan",
    "src/engine/src/memory_planner",
    "src/compute/src/memory.rs",
    "hosts/gpu/src/memory.rs",
)
PRODUCTION_ROOTS = (
    "src/core/src",
    "src/engine/src",
    "src/compute/src",
    "src/stdlib/src",
    "hosts/gpu/src",
    "machines",
)
WIRE_TYPES = {
    "src/core/src/program/bytecode/writer.rs": "BytecodeProgram",
    "src/engine/src/artifact/model.rs": "ProgramArtifact",
    "src/build/src/plan/model.rs": "NativeBuildPlan",
    "hosts/gpu/src/execution_plan.rs": "GpuExecutionPlan",
}
MEMORY_PLAN_NAMES = (
    "ProgramMemoryPlanTemplate",
    "ProgramMemoryPlan",
    "TurnMemoryPlan",
    "CallMemoryPlan",
    "ValueLayoutPlan",
    "AllocationPlan",
    "ArenaPlan",
    "TransferPlan",
)
CORE_PLANNER_FORBIDDEN = (
    "ValueCell",
    "ProgramArtifact",
    "wgpu",
    "nalgebra",
    "Rc",
    "RefCell",
)
RUNTIME_ALLOCATION_FORBIDDEN = (
    "AllocationHandle",
    "AllocatorPool",
    "ArenaPool",
    "FreeList",
    "reclaim_allocation",
    "copy_on_write_backing",
    "replace_value_cell_backing",
)

def balanced_body(source: str, declaration: str) -> str | None:
    match = re.search(rf"\b(?:pub\s+)?(?:struct|enum)\s+{re.escape(declaration)}\b", source)
    if match is None:
        return None
    start = source.find("{", match.end())
    if start < 0:
        return None
    depth = 1
    for index in range(start + 1, len(source)):
        if source[index] == "{":
            depth += 1
        elif source[index] == "}":
            depth -= 1
            if depth == 0:
                return source[start + 1 : index]
    return None


def rust_files(root: Path, entries: tuple[str, ...]):
    seen: set[Path] = set()
    for entry in entries:
        path = root / entry
        candidates = path.rglob("*.rs") if path.is_dir() else (path,)
        for candidate in candidates:
            if candidate.is_file() and candidate not in seen:
                seen.add(candidate)
                yield candidate.relative_to(root).as_posix(), candidate.read_text(encoding="utf-8")


def impl_blocks(source: str, trait: str):
    code = rust_code(source)
    for match in re.finditer(rf"\bimpl\b[^{{;]*\b{re.escape(trait)}\s+for\b[^{{;]*\{{", code):
        start = code.find("{", match.start())
        depth = 1
        for index in range(start + 1, len(code)):
            if code[index] == "{":
                depth += 1
            elif code[index] == "}":
                depth -= 1
                if depth == 0:
                    yield code[start + 1 : index]
                    break


def function_bodies(source: str, prefix: str):
    code = rust_code(source)
    for match in re.finditer(rf"\bfn\s+(?P<name>{re.escape(prefix)}\w*)\b[^{{;]*\{{", code):
        start = code.find("{", match.start())
        depth = 1
        for index in range(start + 1, len(code)):
            if code[index] == "{":
                depth += 1
            elif code[index] == "}":
                depth -= 1
                if depth == 0:
                    yield match.group("name"), code[start + 1 : index]
                    break


def function_code(source: str, name: str) -> str:
    """Restrict a check to one named function, independent of line wrapping."""
    bodies = [body for key, body in function_bodies(source, name) if key == name]
    if len(bodies) != 1:
        return ""
    return re.sub(r",(?=[)}])", "", re.sub(r"\s+", "", bodies[0]))


def in_order(body: str, *pieces: str) -> bool:
    for piece in pieces:
        _, match, body = body.partition(piece)
        if not match:
            return False
    return True


def failures(root: Path) -> list[str]:
    root = root.resolve()
    found: list[str] = []
    sources: dict[str, str] = {}
    for relative in REQUIRED:
        path = root / relative
        if not path.is_file():
            found.append(f"required file is missing: {relative}")
            sources[relative] = ""
        else:
            sources[relative] = path.read_text(encoding="utf-8")

    all_required = "\n".join(
        source
        for relative, source in sources.items()
        if relative.startswith(("src/", "hosts/")) and "/tests/" not in relative
    )
    for authority in PLAN_AUTHORITIES:
        if not re.search(rf"\b{re.escape(authority)}\b", all_required):
            found.append(f"required memory planner authority is missing: {authority}")

    # 1. Plans are process-local and non-wire.
    for relative, source in rust_files(root, ("src/core/src/memory_plan", "src/engine/src/memory_planner")):
        code = rust_code(source)
        if re.search(r"\b(?:Serialize|Deserialize)\b", code):
            found.append(f"{relative}: memory planner plan derives serialization")

    # 2-5. Existing wire/build schemas may not acquire plan fields.
    for relative, declaration in WIRE_TYPES.items():
        body = balanced_body(rust_code(sources.get(relative, "")), declaration)
        if body is None:
            found.append(f"{relative}: {declaration} declaration is missing")
            continue
        for plan_name in MEMORY_PLAN_NAMES:
            if re.search(rf"\b{re.escape(plan_name)}\b", body):
                found.append(f"{relative}: {declaration} carries memory planner plan field {plan_name}")

    # 6. BoundCall remains semantic/physical selection, not memory policy.
    bound = balanced_body(
        rust_code(sources.get("src/core/src/function/specialization.rs", "")), "BoundCall"
    )
    for field in ("layout", "capacity", "lifetime", "allocation", "reuse", "transaction", "transfer"):
        if bound is not None and re.search(rf"\b{field}\w*\s*:", bound, re.IGNORECASE):
            found.append(f"BoundCall carries forbidden memory field {field}")

    # 7. Shared vocabulary stays below runtime/backing implementations.
    for relative, source in rust_files(root, ("src/core/src/memory_plan",)):
        code = rust_code(source)
        for identifier in CORE_PLANNER_FORBIDDEN:
            if re.search(rf"\b{re.escape(identifier)}\b", code):
                found.append(f"{relative}: core memory planner imports or names {identifier}")

    # 8-10. Deterministic inputs only.
    for relative, source in rust_files(root, PLANNER_ROOTS):
        code = rust_code(source)
        if re.search(r"\bHashMap\b", code):
            found.append(f"{relative}: memory planner planner uses nondeterministic HashMap")
        if re.search(r"\b(?:as_ptr|from_ptr|pointer_identity|CanonicalCellId|cell_identity)\b", code):
            found.append(f"{relative}: plan identity derives from pointer or cell identity")
        if re.search(r"\b(?:factory_name|runtime_factory_name)\b", code):
            found.append(f"{relative}: runtime factory name is used as memory policy")

    # 11. Implementation classes are a closed vocabulary.
    implementation = rust_code(sources.get("src/core/src/memory_plan/implementation.rs", ""))
    class_body = balanced_body(implementation, "ImplementationMemoryClass")
    for variant in ("Custom", "Unknown", "Opaque"):
        if class_body is not None and re.search(rf"\b{variant}\b", class_body):
            found.append(f"ImplementationMemoryClass has forbidden escape hatch {variant}")

    # 12. Every concrete runtime implementation declares its memory class.
    for relative, source in rust_files(root, PRODUCTION_ROOTS):
        for body in impl_blocks(source, "MechFunctionFactory"):
            if "implementation_memory_class" not in body:
                found.append(f"{relative}: MechFunctionFactory omits implementation_memory_class")

    # 13. Specialized functions cannot drop their call plan.
    specialization = rust_code(sources.get("src/core/src/function/specialization.rs", ""))
    specialized = balanced_body(specialization, "SpecializedFunction") or ""
    function_runtime_path = root / "src/core/src/function/mod.rs"
    function_runtime = rust_code(
        function_runtime_path.read_text(encoding="utf-8")
        if function_runtime_path.is_file()
        else ""
    )
    specialized_impl = specialization[
        specialization.find("impl SpecializedFunction") :
    ]

    def constructor_requires_call_plan(name: str) -> bool:
        match = re.search(rf"\bfn\s+{re.escape(name)}\b", specialized_impl)
        if match is None:
            return False
        body = specialized_impl.find("{", match.end())
        return body >= 0 and re.search(
            r"\bmemory_plan\s*:\s*CallMemoryPlan\b",
            specialized_impl[match.start() : body],
        ) is not None

    constructor_names = ["new"]
    if "fn new_with_managed_inputs" in specialized_impl:
        constructor_names.append("new_with_managed_inputs")
    managed_constructor_retains_plan = (
        all(constructor_requires_call_plan(name) for name in constructor_names)
        and "let memory_plan = Rc::new(memory_plan);" in specialized_impl
        and "FunctionInstance::new(implementation, invocation, memory_plan)"
        in specialized_impl
        and (
            "fn new_with_managed_inputs" not in specialized_impl
            or "FunctionInstance::new_with_managed_inputs" in specialized_impl
        )
    )
    if not (
        re.search(r"\binstance\s*:\s*FunctionInstance\b", specialized)
        and re.search(r"struct\s+ManagedFunctionBinding\s*\{[^}]*\bplan\s*:\s*Rc<CallMemoryPlan>", function_runtime, re.DOTALL)
        and managed_constructor_retains_plan
    ):
        found.append("SpecializedFunction omits CallMemoryPlan")
    if not managed_constructor_retains_plan:
        found.append("production SpecializedFunction constructor omits CallMemoryPlan")

    # 14. Executable compiler bindings retain the matching non-wire sidecar.
    context = sources.get("src/core/src/program/compiler/context.rs", "")
    for required in (
        "instruction_memory_plans",
        "instruction_memory_plans.len() != self.instructions.len()",
        ".push(self.current_node_memory_plan.clone())",
    ):
        if required not in context:
            found.append(f"compiler executable binding omits memory sidecar authority: {required}")

    # 15. Resident sizing is projected from a checked plan only.
    resident = rust_code(sources.get("src/engine/src/resident/general/mod.rs", ""))
    for forbidden in (
        "TypedResidentArena::allocate(",
        "ResidentArenaSizes::from_artifact",
        "ResidentArenaSizes::from_dimensions",
    ):
        if forbidden in resident:
            found.append(f"resident arena sizing bypasses memory planner plan: {forbidden}")

    # 16. GPU Cartesian expansion is admitted before appending.
    batched = rust_code(sources.get("hosts/gpu/src/batched/mod.rs", ""))
    if "plan_scalar_instruction_expansion(" not in batched or "reserve_scalar_instructions(" not in batched:
        found.append("GPU scalar instructions can append without expansion planning")
    reserve = re.search(
        r"fn\s+reserve_scalar_instructions\b(?P<body>.*?)(?:\n\s*fn\s+emit\b)",
        batched,
        re.DOTALL,
    )
    if reserve is None or reserve.group("body").find("plan_scalar_instruction_expansion") > reserve.group("body").find("try_reserve_exact"):
        found.append("GPU instruction reserve occurs before scalar-expansion validation")
    for required in (
        "scalar_instruction_work",
        "sum_products_work(left.elements())",
        "sum_products_work(left.columns)",
    ):
        if required not in batched:
            found.append(f"GPU reduction expansion omits complete pre-allocation work: {required}")

    # 17. Adapter limits remain external facts.
    gpu_memory = rust_code(sources.get("hosts/gpu/src/memory.rs", ""))
    if re.search(r"\bmax_(?:buffer_size|storage_buffer_binding_size)\s*:\s*[1-9][0-9_]*", gpu_memory):
        found.append("GPU memory planner hardcodes an adapter buffer limit")

    # 18. Resident compatibility accounting has exactly one shared demand.
    budget = rust_code(sources.get("src/engine/src/resident/budget.rs", ""))
    estimate = balanced_body(budget, "KernelCostEstimate") or ""
    fields = re.findall(r"\b\w+\s*:\s*[^,]+", estimate)
    if fields != ["demand: ResourceDemand"]:
        found.append("KernelCostEstimate remains a second Resident resource authority")

    # 19. Review-closure invariants remain centralized and fail closed.
    target = rust_code(sources.get("src/core/src/memory_plan/target.rs", ""))
    derive = rust_code(sources.get("src/core/src/memory_plan/derive.rs", ""))
    core_budget = rust_code(sources.get("src/core/src/memory_plan/budget.rs", ""))
    for required in (
        "evaluate_call_memory_budget",
        "evaluate_aggregate_memory_budget",
    ):
        if not re.search(rf"\bpub\s+fn\s+{required}\s*\(", core_budget):
            found.append(f"memory budget scope is not checked by construction: {required}")
    if "c32_slot" not in target or "Complex64Bits" not in target or "Complex(FloatWidth::W64) => layouts.c64_slot" not in derive:
        found.append("target primitive layouts conflate C32 and C64 storage")
    program = rust_code(sources.get("src/engine/src/memory_planner/program.rs", ""))
    for required in (
        "CallSiteMemoryTemplate",
        "execution_nodes",
        "validate_complete_execution_schedule",
        "fn remap_transaction",
        "validate_global_object_namespace",
        "safe_destructive_alias",
        "attach_resident_call_memory_template",
        "PlannedValueClass::PublishedOutput",
        "instantiate_program_memory_plan_with_target_overrides",
        "fn transaction_stage_object",
        "node_positions",
    ):
        if required not in program:
            found.append(f"program planning omits global identity/liveness closure: {required}")
    complete_schedule = "validate_complete_execution_schedule(artifact, execution_nodes)?;"
    if (
        complete_schedule not in program
        or program.find(complete_schedule) > program.find("let mut calls = Vec::new();")
    ):
        found.append(
            "program planning omits global identity/liveness closure: complete execution schedule"
        )
    for owner in ("instantiate_program_memory_plan_with_target_overrides", "attach_resident_call_memory_template"):
        body = function_code(program, owner)
        if body.count("remap_call_allocations(") != 1 or not re.search(
            r"remap_call_allocations\(node,template\.node_points\(node\)\?,&?call,&object_map,&mutnext_id\)\?",
            body,
        ):
            found.append(f"program planning omits global identity/liveness closure: scheduled call remapping in {owner}")
    if not re.search(
        r"SlotRole\s*::\s*Output\s*=>\s*PlannedValueClass\s*::\s*PublishedOutput",
        program,
    ):
        found.append("program planning collapses published outputs into state")
    turn = rust_code(sources.get("src/engine/src/memory_planner/turn.rs", ""))
    for required in (
        "resolved_footprints",
        "published_footprints",
        "apply_observed_turn_demand",
        "grow_transaction_family",
        "grow_transaction_stage_total",
        "arenas",
        "evaluate_call_memory_budget",
        "budget_limits",
    ):
        if required not in turn:
            found.append(f"turn planning omits deferred budget closure: {required}")
    # Follow limits and facts across each projection. Indexed turns skip
    # selection work, but must enter the same demand and budget calculation.
    def turn_body(name: str) -> str:
        return function_code(turn, name)

    source = turn_body("program")
    public = turn_body("plan_turn_memory")
    projected = turn_body("plan_turn_memory_with_facts")
    single = turn_body("plan_single_call_turn_memory")
    indexed = turn_body("plan_resident_turn_with_text")
    select = turn_body("derive_turn_memory")
    selected = turn_body("derive_selected_turn_memory")
    if (
        "call:plan.call_for_node(node)" not in source
        or "budget_limits:plan.budget_limits," not in source
        or public != "plan_turn_memory_with_facts(plan,node,Cow::Borrowed(facts))"
        or projected != "derive_turn_memory(TurnPlanSource::program(plan,node),node,facts)"
    ):
        found.append("turn planning omits deferred budget closure: plan_turn_memory plan.budget_limits")
    if not in_order(
        single,
        "derive_turn_memory(TurnPlanSource{",
        "call:Some(call),",
        "budget_limits:call.target.limits,",
        "},node,Cow::Borrowed(facts))",
    ):
        found.append("turn planning omits deferred budget closure: plan_single_call_turn_memory call.target.limits")
    if not in_order(
        indexed,
        "letsource=TurnPlanSource::program(plan,node);",
        "derive_selected_turn_memory(source,node,Cow::Owned(facts),allocations,transactions)?",
        "plan_turn_memory_with_facts(plan,node,Cow::Owned(facts))?",
    ):
        found.append("turn planning omits deferred budget closure: plan_resident_turn_with_text")
    if not in_order(
        select,
        "letallocations=select_turn_allocations(&plan,node,&value_transactions);",
        "derive_selected_turn_memory(plan,node,facts,allocations,value_transactions)",
    ) or not in_order(
        selected,
        "letarenas=place_allocations(&mutallocations)?;",
        "budget_violations.extend(mech_core::evaluate_call_memory_budget(MemoryObjectOwner::NodeOutput"
        "{node,port:0},demand,output_bytes,storage_buffer_bytes,plan.budget_limits))",
        "budget_limits:plan.budget_limits,budget_violations:budget_violations.into_boxed_slice()",
    ):
        found.append("turn planning omits deferred budget closure: derive_turn_memory plan.budget_limits")

    # Current and published footprints are distinct inputs to core demand.
    # Charge the resolved call and retain its original target limits.
    node_call = turn_body("derive_node_turn_call")
    resolve = turn_body("derive_turn_call")
    if (
        not in_order(
            selected,
            "letresolved_call=derive_node_turn_call(call,&regions,node,&facts,call.implementation_memory)?",
            "refresh_turn_allocations(&mutallocations,call,&resolved_call,node,&facts)?",
            "demand=checked_demand_add(demand,resolved_call.demand)?",
        )
        or "CallFootprints::Node{node,entries:&facts.resolved_footprints}" not in node_call
        or "facts.published_footprints.get(&(node,ordinal))" not in node_call
        or not all(
            f"derive_turn_call(template,implementation,regions,footprints,Some({published}))" in node_call
            for published in ("&[]", "&[published(0)]", "&published")
        )
        or not in_order(
            resolve,
            "mech_core::resolve_call_memory_for_implementation("
            "template,&template.bound_call,resolved,published,regions,&target,implementation)?",
            "call.target.limits=template.target.limits;",
        )
    ):
        found.append("turn planning omits deferred budget closure: derive_node_turn_call")

    # Packed publication supplies an implementation override directly. All
    # other measurements forward the complete observation without an override.
    if turn_body("apply_observed_turn_demand") != "refine_turn_demand(plan.borrow(),observed,final_output,None)":
        found.append("turn planning omits deferred budget closure: apply_observed_turn_demand")
    if not in_order(
        turn_body("refine_turn_demand"),
        "letcomplete=derive_node_turn_call(call,&call.output_regions,base.node,&facts,"
        "implementation.unwrap_or(call.implementation_memory))?",
        "refresh_turn_allocations(&mutallocations,call,&complete,base.node,&facts)?",
        "demand=checked_demand_add(complete.demand,facts.additional_demand)?",
        "letobserved=checked_demand_add(observed,facts.additional_demand)?",
        "demand=demand_max(demand,observed);",
        "letoutput_bytes=base.output_bytes.max(observed.persistent_bytes);",
        "if!base.arenas.is_empty()&&allocations.iter().zip(&base.allocations).all(|(a,b)|{"
        "a.capacity_bytes==b.capacity_bytes&&a.alignment==b.alignment"
        "&&a.payload_block_capacity==b.payload_block_capacity})"
        "{base.arenas.clone()}else{place_allocations(&mutallocations)?}",
        "letmutviolations=mech_core::evaluate_call_memory_budget(MemoryObjectOwner::NodeOutput"
        "{node:base.node,port:0},demand,output_bytes,storage_buffer_bytes,base.budget_limits).into_vec()",
        "budget_limits:base.budget_limits,budget_violations:violations.into_boxed_slice()",
    ):
        found.append("turn planning omits deferred budget closure: refine_turn_demand base.budget_limits")
    for name, output in (
        ("check_turn_planning_progress", "plan.output_bytes"),
        ("try_admit_fixed_turn_memory", "plan.output_bytes.max(observed.persistent_bytes)"),
    ):
        if (
            "ifletSome(violation)=mech_core::first_call_memory_budget_violation("
            "MemoryObjectOwner::NodeOutput{node:plan.node,port:0},demand,"
            f"{output},plan.storage_buffer_bytes,plan.budget_limits)"
            "{returnErr(MemoryPlanError::TargetLimitExceeded{violation})"
        ) not in turn_body(name):
            found.append(f"turn planning omits deferred budget closure: {name} plan.budget_limits")
    if not in_order(
        turn_body("select_turn_allocations"),
        "letcall_transactions=plan.call.map(|call|call.transactions.as_ref()).unwrap_or_default();",
        "value_transactions.iter().chain(call_transactions).filter_map(|transaction|transaction_stage(*transaction))",
    ) or "transactions.extend_from_slice(&call.transactions)" not in selected:
        found.append("turn planning loses remapped call transaction stages for RMW writers")
    for required in (
        "input_witnesses",
        "output_witnesses",
        "published_output_witnesses",
        "output_regions",
        "resolve_deferred_call_demand",
        "canonical_footprint_demand",
        "publication_comparison_work",
    ):
        if required not in derive:
            found.append(f"core call-demand resolution is incomplete: {required}")
    if "output_regions: request.regions.into()" not in derive:
        found.append("core call-demand resolution is incomplete: output_regions")
    if "derive_scratch_allocations(" not in derive or "AllocationRole::OrderedIndex" not in derive:
        found.append("implementation scratch has no physical allocation records")
    if program.count("aggregate_budget_violations(") < 3:
        found.append("program and Resident attachment omit aggregate budget evaluation")
    if "current_port_footprint(" in turn:
        found.append("resident turn facts are reconstructed from activation estimates")
    live = rust_code(sources.get("src/engine/src/resident/general/live.rs", "").split("#[cfg(test)]", 1)[0])
    for required in ("visit_canonical_data_work", "published_footprints", "selected_region", "value.capacity()"):
        if required not in live:
            found.append(f"live Resident measurement is incomplete: {required}")
    if resident.count("attach_resident_call_memory_template") < 2:
        found.append("resident call plans bypass global identity and placement")
    resident_execution = rust_code(
        sources.get("src/engine/src/resident/general/execution.rs", "")
    )
    budget = rust_code(sources.get("src/engine/src/resident/budget.rs", ""))
    if "plan_current_resident_turn" not in resident_execution:
        found.append("resident execution bypasses real turn-plan authority: plan_current_resident_turn")
    if "with_resident_turn_plan" not in resident_execution or "with_resident_turn_plan" not in budget:
        found.append("resident execution bypasses real turn-plan authority: with_resident_turn_plan")
    if re.search(r"\bTurnMemoryPlan\s*\{", budget):
        found.append("resident budget manufactures a synthetic TurnMemoryPlan")
    if "fn detached_turn_plan" in budget and not re.search(
        r"#\[cfg\(test\)\]\s*(?:pub(?:\([^)]*\))?\s+)?fn detached_turn_plan", budget
    ):
        found.append("resident detached turn-plan helper is available in production")
    control_admission = dict(function_bodies(budget, "admit_control")).get("admit_control", "")
    if (
        "detached_turn_plan" in control_admission
        or re.search(r"\b(?:ProgramMemoryPlan|TurnMemoryPlan)\s*\{", control_admission)
    ):
        found.append("resident control admission manufactures a synthetic memory plan")
    for relative in (
        "src/engine/src/resident/matrix_literal.rs",
        "src/engine/src/resident/numeric/mod.rs",
    ):
        for name, body in function_bodies(sources.get(relative, ""), "bind_"):
            if "PreparedKernel" in body or re.search(r"\badmit_\w*\s*\(", body):
                found.append(
                    f"{relative}: Resident binder {name} manufactures an execution permit"
                )

    compiler = rust_code(sources.get("src/engine/src/artifact/compiler.rs", ""))
    if "replan_call_memory(memory_plan, binding)" not in compiler:
        found.append("resolved external contracts retain a stale call memory plan")
    if re.search(r"memory_plan\s*\.\s*bound_call\s*=", compiler):
        found.append("resolved external contracts relabel rather than replan memory")

    compute_memory = rust_code(sources.get("src/compute/src/memory.rs", ""))
    for required in (
        "TargetMemoryProfile::current_native_host()",
        "instantiate_program_memory_plan_with_target_overrides",
    ):
        if required not in compute_memory:
            found.append(f"mixed compute uses one target profile for every space: {required}")
    if compute_memory.count("instantiate_program_memory_plan_with_target_overrides") < 2:
        found.append("mixed compute uses one target profile for every space: target override call")
    if re.search(r"\bProgramMemoryPlan\s*\{", gpu_memory):
        found.append("GPU backing projection masquerades as a semantic ProgramMemoryPlan")
    if "GpuBackingMemoryPlan" not in gpu_memory:
        found.append("GPU backing projection is not explicitly subordinate")
    resident_planner = rust_code(sources.get("src/engine/src/memory_planner/resident.rs", ""))
    if "input.footprint.payload_bytes" not in resident_planner:
        found.append("resident projection ignores concrete retained footprints")
    for required in (
        "finalize_resident_current_footprints",
        "payload_offsets",
    ):
        if required not in resident_planner:
            found.append(f"resident payload finalization is incomplete: {required}")
    if "fn resident_value_observed_footprint" not in resident:
        found.append("resident audit copies planned footprints instead of observing backings")
    realization = function_code(resident, "realize_resident_plan")
    audit = function_code(resident, "finalize_and_audit_resident_backings")
    if (
        "finalize_and_audit_resident_backings(artifact,&mutinstance.plan,&instance.activation,"
        "&instance.state,&instance.workspace)?" not in realization
        or not in_order(
            audit,
            "resident_observation_value(activated,allocation,activation,state,workspace)",
            "letfootprint=resident_value_observed_footprint(artifact,value)?",
            "footprints.insert(allocation.owner.clone(),footprint)",
            "finalize_resident_current_footprints(&mutactivated.memory_plan,&footprints)",
            "letplan=&activated.memory_plan;",
            "ensure_resident_plan_admitted(plan)?",
        )
    ):
        found.append("resident live footprint lifecycle is incomplete: finalize_and_audit_resident_backings")
    if "resident_state_buffer(allocation)" not in resident:
        found.append(
            "resident live footprint lifecycle is incomplete: "
            "resident_state_buffer(allocation)"
        )

    # Runtime backing and allocator concepts remain confined to their memory
    # owners. Planners describe resource needs without allocation authority.
    for relative, source in rust_files(root, PRODUCTION_ROOTS):
        if relative.startswith("src/core/src/memory_runtime/"):
            continue
        code = rust_code(source)
        for identifier in RUNTIME_ALLOCATION_FORBIDDEN:
            allowed_managed_owner = (
                relative,
                identifier,
            ) == ("hosts/gpu/src/memory.rs", "AllocationHandle")
            if re.search(rf"\b{re.escape(identifier)}\b", code) and not allowed_managed_owner:
                found.append(f"{relative}: runtime allocation authority outside its owner: {identifier}")

    return sorted(set(found))


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    found = failures(args.root)
    if found:
        print("memory planner check failed:", file=sys.stderr)
        for failure in found:
            print(f"- {failure}", file=sys.stderr)
        return 1
    print("memory planner check passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
