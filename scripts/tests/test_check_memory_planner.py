from __future__ import annotations

import importlib.util
import shutil
import tempfile
import unittest
from pathlib import Path


SCRIPT = Path(__file__).resolve().parents[1] / "check-memory-planner.py"
SPEC = importlib.util.spec_from_file_location("check_memory_planner", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
CHECKER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECKER)
REPOSITORY = SCRIPT.parents[1]


class MemoryPlannerCheckerTests(unittest.TestCase):
    def fixture(self) -> Path:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        for relative in CHECKER.REQUIRED:
            source = REPOSITORY / relative
            target = root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
        return root

    @staticmethod
    def write(root: Path, relative: str, source: str) -> None:
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source, encoding="utf-8")

    def append(self, root: Path, relative: str, source: str) -> None:
        path = root / relative
        self.write(root, relative, path.read_text(encoding="utf-8") + source)

    def replace(self, root: Path, relative: str, old: str, new: str) -> None:
        path = root / relative
        source = path.read_text(encoding="utf-8")
        self.assertIn(old, source)
        self.write(root, relative, source.replace(old, new, 1))

    def assert_failure(self, root: Path, expected: str) -> None:
        found = CHECKER.failures(root)
        self.assertTrue(any(expected in item for item in found), found)

    def test_00_repository_fixture_passes(self):
        self.assertEqual(CHECKER.failures(self.fixture()), [])

    def test_01_serializable_plan_fails(self):
        root = self.fixture()
        self.append(
            root,
            "src/core/src/memory_plan/model.rs",
            "\n#[derive(Serialize)] struct WireMemoryPlan;\n",
        )
        self.assert_failure(root, "derives serialization")

    def test_02_bytecode_plan_field_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/core/src/program/bytecode/writer.rs",
            "pub register_count: u32,",
            "pub register_count: u32,\n    pub memory: ProgramMemoryPlan,",
        )
        self.assert_failure(root, "BytecodeProgram carries memory planner plan field")

    def test_03_program_artifact_plan_field_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/artifact/model.rs",
            "pub struct ProgramArtifact {",
            "pub struct ProgramArtifact {\n    pub memory: ProgramMemoryPlan,",
        )
        self.assert_failure(root, "ProgramArtifact carries memory planner plan field")

    def test_04_native_build_plan_field_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/build/src/plan/model.rs",
            "pub struct NativeBuildPlan {",
            "pub struct NativeBuildPlan {\n    pub memory: ProgramMemoryPlan,",
        )
        self.assert_failure(root, "NativeBuildPlan carries memory planner plan field")

    def test_05_gpu_execution_plan_field_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "hosts/gpu/src/execution_plan.rs",
            "pub struct GpuExecutionPlan {",
            "pub struct GpuExecutionPlan {\n    pub memory: ProgramMemoryPlan,",
        )
        self.assert_failure(root, "GpuExecutionPlan carries memory planner plan field")

    def test_06_bound_call_memory_policy_field_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/core/src/function/specialization.rs",
            "pub struct BoundCall {",
            "pub struct BoundCall {\n    allocation: AllocationPlan,",
        )
        self.assert_failure(root, "BoundCall carries forbidden memory field")

    def test_07_core_planner_runtime_dependency_fails(self):
        root = self.fixture()
        self.append(root, "src/core/src/memory_plan/model.rs", "\nuse crate::ValueCell;\n")
        self.assert_failure(root, "core memory planner imports or names ValueCell")

    def test_08_hash_map_planner_fails(self):
        root = self.fixture()
        self.append(root, "src/compute/src/memory.rs", "\nuse std::collections::HashMap;\n")
        self.assert_failure(root, "nondeterministic HashMap")

    def test_09_pointer_derived_plan_identity_fails(self):
        root = self.fixture()
        self.append(root, "src/engine/src/memory_planner/program.rs", "\nfn bad() { as_ptr(); }\n")
        self.assert_failure(root, "pointer or cell identity")

    def test_10_factory_name_policy_fails(self):
        root = self.fixture()
        self.append(root, "src/engine/src/memory_planner/program.rs", "\nfn bad() { factory_name(); }\n")
        self.assert_failure(root, "runtime factory name")

    def test_11_open_implementation_memory_class_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/core/src/memory_plan/implementation.rs",
            "pub enum ImplementationMemoryClass {",
            "pub enum ImplementationMemoryClass {\n    Unknown,",
        )
        self.assert_failure(root, "forbidden escape hatch Unknown")

    def test_12_factory_without_memory_class_fails(self):
        root = self.fixture()
        self.write(
            root,
            "machines/planner_probe.rs",
            "struct Bad; impl MechFunctionFactory for Bad { fn new() {} }\n",
        )
        self.assert_failure(root, "MechFunctionFactory omits implementation_memory_class")

    def test_only_trait_implementations_declare_a_memory_class(self):
        source = """
            fn register<F>(key: impl Into<String>) where F: MechFunctionFactory {}
            impl<T> crate::MechFunctionFactory for Typed<T> where T: Sized { fn create() {} }
        """
        blocks = list(CHECKER.impl_blocks(source, "MechFunctionFactory"))
        self.assertEqual([block.strip() for block in blocks], ["fn create() {}"])

    def test_13_specialized_function_without_call_plan_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/core/src/function/specialization.rs",
            "pub fn new(\n"
            "        (implementation, invocation): (Box<dyn crate::MechFunction>, FunctionInvocation),\n"
            "        bound_call: BoundCall,\n"
            "        memory_plan: CallMemoryPlan,",
            "pub fn new(\n"
            "        (implementation, invocation): (Box<dyn crate::MechFunction>, FunctionInvocation),\n"
            "        bound_call: BoundCall,\n"
            "        memory_plan: (),",
        )
        self.assert_failure(root, "SpecializedFunction omits CallMemoryPlan")

    def test_13b_folded_specialized_function_without_call_plan_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/core/src/function/specialization.rs",
            "fn new_with_managed_inputs(\n"
            "        (implementation, invocation): (Box<dyn crate::MechFunction>, FunctionInvocation),\n"
            "        bound_call: BoundCall,\n"
            "        memory_plan: CallMemoryPlan,",
            "fn new_with_managed_inputs(\n"
            "        (implementation, invocation): (Box<dyn crate::MechFunction>, FunctionInvocation),\n"
            "        bound_call: BoundCall,\n"
            "        memory_plan: (),",
        )
        self.assert_failure(root, "SpecializedFunction omits CallMemoryPlan")

    def test_14_compiler_binding_without_sidecar_fails(self):
        root = self.fixture()
        path = "src/core/src/program/compiler/context.rs"
        source = (root / path).read_text(encoding="utf-8")
        self.write(
            root,
            path,
            source.replace(
                ".push(self.current_node_memory_plan.clone())",
                ".push(None)",
            ),
        )
        self.assert_failure(root, "compiler executable binding omits memory sidecar")

    def test_15_direct_resident_arena_sizing_fails(self):
        root = self.fixture()
        self.append(
            root,
            "src/engine/src/resident/general/mod.rs",
            "\nfn bad() { TypedResidentArena::allocate(ResidentArenaSizes::default()); }\n",
        )
        self.assert_failure(root, "resident arena sizing bypasses memory planner plan")

    def test_16_unplanned_gpu_instruction_expansion_fails(self):
        root = self.fixture()
        path = "hosts/gpu/src/batched/mod.rs"
        source = (root / path).read_text(encoding="utf-8")
        self.write(
            root,
            path,
            source.replace("plan_scalar_instruction_expansion", "unchecked_scalar_expansion"),
        )
        self.assert_failure(root, "without expansion planning")

    def test_17_hardcoded_gpu_adapter_limit_fails(self):
        root = self.fixture()
        self.append(
            root,
            "hosts/gpu/src/memory.rs",
            "\nfn bad() { let _ = GpuMemoryLimits { max_buffer_size: 4096 }; }\n",
        )
        self.assert_failure(root, "hardcodes an adapter buffer limit")

    def test_18_second_resident_estimate_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/resident/budget.rs",
            "pub(crate) struct KernelCostEstimate {\n    demand: ResourceDemand,",
            "pub(crate) struct KernelCostEstimate {\n    demand: ResourceDemand,\n    bytes: u64,",
        )
        self.assert_failure(root, "second Resident resource authority")

    def test_18_function_parameters_are_not_a_second_resident_estimate(self):
        root = self.fixture()
        self.append(
            root,
            "src/engine/src/resident/budget.rs",
            "\nfn ordinary_preview(demand: ResourceDemand, bytes: u64) {}\n",
        )
        self.assertEqual(CHECKER.failures(root), [])

    def test_19_managed_allocator_concept_fails(self):
        root = self.fixture()
        self.append(root, "src/compute/src/memory.rs", "\nstruct AllocationHandle;\n")
        self.assert_failure(root, "runtime allocation authority outside its owner")



    def test_22_c64_layout_alias_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/core/src/memory_plan/derive.rs",
            "Complex(FloatWidth::W64) => layouts.c64_slot,",
            "Complex(FloatWidth::W64) => return Err(MemoryPlanError::UnsupportedStorageLayout),",
        )
        self.assert_failure(root, "conflate C32 and C64")

    def test_23_program_identity_remap_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/program.rs",
            "fn remap_transaction(",
            "fn unchecked_transaction(",
        )
        self.assert_failure(root, "global identity/liveness closure")

    def test_complete_execution_schedule_cannot_be_bypassed(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/program.rs",
            "validate_complete_execution_schedule(artifact, execution_nodes)?;",
            "let _ = (artifact, execution_nodes);",
        )
        self.assert_failure(root, "global identity/liveness closure")

    def test_24_turn_budget_recheck_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/turn.rs",
            "plan.budget_limits,",
            "Default::default(),",
        )
        self.assert_failure(root, "deferred budget closure")

    def test_shared_turn_derivation_cannot_drop_the_current_budget(self):
        root = self.fixture()
        path = "src/engine/src/memory_planner/turn.rs"
        source = (root / path).read_text()
        start = source.index("fn derive_selected_turn_memory(")
        prefix, body = source[:start], source[start:]
        self.assertIn("plan.budget_limits,", body)
        self.write(root, path, prefix + body.replace("plan.budget_limits,", "Default::default(),", 1))
        self.assert_failure(root, "derive_turn_memory plan.budget_limits")

    def test_single_call_projection_cannot_replace_the_current_limits(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/turn.rs",
            "budget_limits: call.target.limits,",
            "budget_limits: Default::default(),",
        )
        self.assert_failure(root, "plan_single_call_turn_memory call.target.limits")

    def test_each_turn_projection_must_reach_the_shared_derivation(self):
        for entry in ("plan_turn_memory", "plan_single_call_turn_memory"):
            with self.subTest(entry=entry):
                root = self.fixture()
                path = "src/engine/src/memory_planner/turn.rs"
                source = (root / path).read_text()
                start = source.index(f"fn {entry}(")
                prefix, body = source[:start], source[start:]
                self.assertIn("derive_turn_memory(", body)
                self.write(root, path, prefix + body.replace("derive_turn_memory(", "skip_turn_derivation(", 1))
                self.assert_failure(root, f"deferred budget closure: {entry}")

    def test_each_selection_route_must_use_current_facts_and_limits(self):
        path = "src/engine/src/memory_planner/turn.rs"
        for edge, name in (
            ("plan_turn_memory_with_facts(plan, node, Cow::Borrowed(facts))", "plan_turn_memory"),
            ("derive_selected_turn_memory(plan, node, facts, allocations, value_transactions)", "derive_turn_memory"),
            ("derive_selected_turn_memory(source, node, Cow::Owned(facts), allocations, transactions)",
             "plan_resident_turn_with_text"),
            ("plan_turn_memory_with_facts(plan, node, Cow::Owned(facts))", "plan_resident_turn_with_text"),
        ):
            with self.subTest(edge=edge):
                root = self.fixture()
                self.replace(root, path, edge, "use_stale_result")
                self.assert_failure(root, f"deferred budget closure: {name}")

    def test_observed_demand_and_final_output_must_reach_refinement(self):
        for args in ("plan.borrow(), Default::default(), final_output", "plan.borrow(), observed, None"):
            with self.subTest(args=args):
                root = self.fixture()
                self.replace(root, "src/engine/src/memory_planner/turn.rs",
                             "plan.borrow(), observed, final_output", args)
                self.assert_failure(root, "deferred budget closure: apply_observed_turn_demand")

    def test_refinement_must_charge_current_work_and_return_actual_violations(self):
        for old, new in (
            ("implementation.unwrap_or(call.implementation_memory)", "call.implementation_memory"),
            ("demand = checked_demand_add(complete.demand, facts.additional_demand)?", "demand = base.demand"),
            ("let output_bytes = base.output_bytes.max(observed.persistent_bytes)", "let output_bytes = base.output_bytes"),
            ("a.capacity_bytes == b.capacity_bytes", "true"),
            ("a.alignment == b.alignment", "true"),
            ("a.payload_block_capacity == b.payload_block_capacity", "true"),
            ("base.arenas.clone()\n    } else {\n        place_allocations(&mut allocations)?",
             "base.arenas.clone()\n    } else {\n        Box::new([])"),
            ("base.budget_limits,", "Default::default(),"),
            ("budget_limits: base.budget_limits,", "budget_limits: Default::default(),"),
            ("budget_violations: violations.into_boxed_slice(),", "budget_violations: Box::new([]),"),
        ):
            with self.subTest(edge=old):
                root = self.fixture()
                self.replace(root, "src/engine/src/memory_planner/turn.rs", old, new)
                self.assert_failure(root, "deferred budget closure: refine_turn_demand base.budget_limits")

    def test_call_and_aggregate_budget_scopes_cannot_be_collapsed(self):
        for helper in (
            "evaluate_call_memory_budget",
            "evaluate_aggregate_memory_budget",
        ):
            with self.subTest(helper=helper):
                root = self.fixture()
                self.replace(
                    root,
                    "src/core/src/memory_plan/budget.rs",
                    helper,
                    f"unchecked_{helper}",
                )
                self.assert_failure(root, f"checked by construction: {helper}")

    def test_incremental_progress_cannot_replace_target_limits(self):
        root = self.fixture()
        path = "src/engine/src/memory_planner/turn.rs"
        source = (root / path).read_text(encoding="utf-8")
        start = source.index("pub(crate) fn check_turn_planning_progress(")
        prefix, body = source[:start], source[start:]
        self.assertIn("plan.budget_limits,", body)
        self.write(root, path, prefix + body.replace("plan.budget_limits,", "Default::default(),", 1))
        self.assert_failure(root, "deferred budget closure")

    def test_25_resident_observation_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/resident/general/mod.rs",
            "fn resident_value_observed_footprint",
            "fn copied_planned_footprint",
        )
        self.assert_failure(root, "copies planned footprints")

    def test_26_resident_payload_finalization_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/resident/general/mod.rs",
            "finalize_resident_current_footprints(&mut activated.memory_plan, &footprints)",
            "finalize_resident_current_footprints(&mut activated.memory_plan, &Default::default())",
        )
        self.assert_failure(root, "live footprint lifecycle")

    def test_27_resident_call_identity_attachment_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/resident/general/mod.rs",
            "attach_resident_call_memory_template",
            "attach_raw_resident_calls",
        )
        self.assert_failure(root, "bypass global identity")

    def test_28_deferred_call_demand_resolution_fails(self):
        for edge in (
            "derive_node_turn_call(",
            "entries: &facts.resolved_footprints,",
            "Some(&[published(0)])",
            "Some(&published)",
            "call.target.limits = template.target.limits;",
            "checked_demand_add(demand, resolved_call.demand)",
        ):
            with self.subTest(edge=edge):
                root = self.fixture()
                self.replace(root, "src/engine/src/memory_planner/turn.rs", edge, "lost_deferred_resolution")
                self.assert_failure(root, "deferred budget closure: derive_node_turn_call")

    def test_live_footprints_must_reach_admission(self):
        path = "src/engine/src/resident/general/mod.rs"
        for edge in (
            "finalize_and_audit_resident_backings(",
            "footprints.insert(allocation.owner.clone(), footprint)",
            "let plan = &activated.memory_plan;\n    ensure_resident_plan_admitted(plan)?;",
        ):
            with self.subTest(edge=edge):
                root = self.fixture()
                self.replace(root, path, edge, "bypass_activation_check")
                self.assert_failure(root, "live footprint lifecycle")

    def test_29_turn_replacement_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/turn.rs",
            "place_allocations(&mut allocations)?",
            "Box::new([])",
        )
        self.assert_failure(root, "deferred budget closure")

    def test_30_zero_inner_product_admission_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "hosts/gpu/src/batched/mod.rs",
            "sum_products_work(left.columns)?",
            "left.columns",
        )
        self.assert_failure(root, "complete pre-allocation work")

    def test_31_external_contract_relabel_without_replan_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/artifact/compiler.rs",
            "replan_call_memory(memory_plan, binding)",
            "keep_stale_memory_plan(memory_plan, binding)",
        )
        self.assert_failure(root, "stale call memory plan")

    def test_32_published_outputs_collapsed_into_state_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/program.rs",
            "SlotRole::Output => PlannedValueClass::PublishedOutput,",
            "SlotRole::Output => PlannedValueClass::State,",
        )
        self.assert_failure(root, "collapses published outputs into state")

    def test_33_mixed_compute_single_target_projection_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/compute/src/memory.rs",
            "instantiate_program_memory_plan_with_target_overrides",
            "instantiate_program_memory_plan",
        )
        self.replace(
            root,
            "src/compute/src/memory.rs",
            "instantiate_program_memory_plan_with_target_overrides",
            "instantiate_program_memory_plan",
        )
        self.assert_failure(root, "mixed compute uses one target profile")

    def test_34_gpu_semantic_empty_program_plan_fails(self):
        root = self.fixture()
        self.append(
            root,
            "hosts/gpu/src/memory.rs",
            "\nfn stale() { let _ = ProgramMemoryPlan { values: Box::new([]) }; }\n",
        )
        self.assert_failure(root, "masquerades as a semantic ProgramMemoryPlan")

    def test_35_resident_synthetic_turn_plan_fails(self):
        root = self.fixture()
        self.append(
            root,
            "src/engine/src/resident/budget.rs",
            "\nfn stale() { let _ = TurnMemoryPlan { node: NodeId::new(0) }; }\n",
        )
        self.assert_failure(root, "manufactures a synthetic TurnMemoryPlan")

    def test_35b_resident_synthetic_program_plan_fails(self):
        root = self.fixture()
        admission = (
            "pub(crate) fn admit_control(self) -> Result<AdmittedKernel<P>, ResidentKernelError> {"
        )
        self.replace(
            root,
            "src/engine/src/resident/budget.rs",
            admission,
            admission + "\n        let _ = ProgramMemoryPlan { values: Box::new([]) };",
        )
        self.assert_failure(root, "control admission manufactures a synthetic memory plan")

    def test_35c_detached_turn_plan_must_remain_test_only(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/resident/budget.rs",
            "#[cfg(test)]\npub(crate) fn detached_turn_plan",
            "pub(crate) fn detached_turn_plan",
        )
        self.assert_failure(root, "detached turn-plan helper is available in production")

    def test_36_call_and_value_transaction_stage_duplication_fails(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/program.rs",
            "fn transaction_stage_object(",
            "fn duplicate_transaction_stage(",
        )
        self.assert_failure(root, "global identity/liveness closure")

    def test_37_external_replan_cannot_lose_provisional_output_regions(self):
        root = self.fixture()
        self.replace(
            root,
            "src/core/src/memory_plan/derive.rs",
            "output_regions: request.regions.into(),",
            "forgotten_regions: request.regions.into(),",
        )
        self.assert_failure(root, "output_regions")

    def test_38_rmw_call_transaction_stage_cannot_be_dropped(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/turn.rs",
            ".chain(call_transactions)",
            ".chain(&[])",
        )
        self.assert_failure(root, "loses remapped call transaction stages")

    def test_39_resident_binder_cannot_manufacture_execution_permit(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/resident/numeric/mod.rs",
            "return bound(\n            transpose_dense,",
            "admit_dense_transpose_layout(request.output.kind, request.output.shape)?;\n        return bound(\n            transpose_dense,",
        )
        self.assert_failure(root, "manufactures an execution permit")


    def test_41_scratch_must_have_physical_records(self):
        root = self.fixture()
        path = "src/core/src/memory_plan/derive.rs"
        source = (root / path).read_text().replace("derive_scratch_allocations(", "lost_scratch(")
        self.write(root, path, source)
        self.assert_failure(root, "implementation scratch has no physical allocation records")

    def test_42_aggregate_budget_evaluation_is_mandatory(self):
        root = self.fixture()
        path = "src/engine/src/memory_planner/program.rs"
        source = (root / path).read_text().replace("aggregate_budget_violations(", "lost_aggregate(")
        self.write(root, path, source)
        self.assert_failure(root, "omit aggregate budget evaluation")

    def test_43_stale_resident_turn_measurement_is_forbidden(self):
        root = self.fixture()
        self.append(root, "src/engine/src/memory_planner/turn.rs", "\nfn current_port_footprint() {}\n")
        self.assert_failure(root, "reconstructed from activation estimates")

    def test_44_live_measurements_must_keep_published_values(self):
        root = self.fixture()
        self.replace(root, "src/engine/src/resident/general/live.rs", "published_footprints", "lost_published")
        self.assert_failure(root, "live Resident measurement is incomplete: published_footprints")

    def test_41_call_timeline_cannot_use_node_identity(self):
        path = "src/engine/src/memory_planner/program.rs"
        for entry in ("instantiate_program_memory_plan_with_target_overrides", "attach_resident_call_memory_template"):
            with self.subTest(entry=entry):
                root = self.fixture()
                source = (root / path).read_text()
                offset = source.index("template.node_points(node)?", source.index(f"fn {entry}("))
                self.write(root, path, source[:offset] + "schedule_points(node.get())?" +
                           source[offset + len("template.node_points(node)?"):])
                self.assert_failure(root, f"scheduled call remapping in {entry}")

    def test_fixed_turn_admission_keeps_actual_target_limits(self):
        root = self.fixture()
        self.replace(
            root,
            "src/engine/src/memory_planner/turn.rs",
            "plan.output_bytes.max(observed.persistent_bytes),\n        plan.storage_buffer_bytes,\n        plan.budget_limits,",
            "plan.output_bytes.max(observed.persistent_bytes),\n        plan.storage_buffer_bytes,\n        MemoryBudgetLimits::default(),",
        )
        self.assert_failure(root, "try_admit_fixed_turn_memory plan.budget_limits")


if __name__ == "__main__":
    unittest.main()
