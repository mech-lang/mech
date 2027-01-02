from __future__ import annotations

import importlib.util
import json
import re
import sys
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CHECKER_PATH = ROOT / "scripts/check-program-artifact-contract.py"
SPEC = importlib.util.spec_from_file_location("program_artifact_contract", CHECKER_PATH)
assert SPEC is not None and SPEC.loader is not None
CHECKER = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CHECKER
SPEC.loader.exec_module(CHECKER)


class ProgramArtifactContractTests(unittest.TestCase):
    def test_repository_contract_passes(self) -> None:
        self.assertEqual(CHECKER.run(ROOT), [])

    def test_document_roots_share_one_checked_compiler(self) -> None:
        engine = ROOT / "src/engine/src/source_semantics"
        frontend = (engine / "frontend.rs").read_text()
        lowering = (engine / "document_lowering.rs").read_text()
        for before, after in (
            ("self.compile(document)", "self.compile_other(document)"),
            ("pub fn compile(", '#[cfg(feature = "source")] pub fn compile('),
            ("document_lowering::compile_fragment(self, expression.syntax())", "old.expression(expression)"),
            ("document_lowering::compile_fragment(self, definition.syntax())", "old.definition(definition)"),
            (".inputs(input_schemas)", ".inputs(Default::default())"),
            (".modules(resolved_source_modules)", ".modules(&empty)"),
            ("self.frontend.interactive_bindings = true", "self.frontend.interactive_bindings = false"),
            (".retain_at(boundary)", ".retain_at(other)"),
            ("ProjectionResources::Resolved(&inputs.writes)", "ProjectionResources::Runtime"),
            ("inputs.modules,", "None,"),
            ("live.bind_resource_input(", "live.discard("),
        ):
            with self.subTest(before=before):
                self.assertIn(before, frontend)
                changed = frontend.replace(before, after, 1)
                self.assertTrue(CHECKER.validate_document_roots(changed, lowering))
        for changed in (
            lowering + "\nfn compile_document_with_capture_options() {}",
            lowering.replace("program.link(module)?", "Ok(())?", 1),
        ):
            self.assertTrue(CHECKER.validate_document_roots(frontend, changed))

    def test_selected_roots_cannot_skip_admission_or_change_owners(self) -> None:
        engine = ROOT / "src/engine/src/source_semantics"
        frontend = (engine / "frontend.rs").read_text()
        lowering = (engine / "document_lowering.rs").read_text()
        self.assertEqual(CHECKER.validate_document_roots(frontend, lowering), [])
        for before in (
            "self.check_projection_grants(", "module.requirements()", "local.collect_checked_module(",
            "local.check_projection_grants(", "device.compile_selection(", "self.frontend.compile_selection(",
            "compute.require_outputs(", "local.compile_selection(", ".isolated(frontend)",
            "DocumentUnit::Statement(source.clone())",
        ):
            with self.subTest(before=before):
                self.assertIn(before, lowering)
                changed = lowering.replace(before, f"/* {before} */ bypass(", 1)
                self.assertTrue(CHECKER.validate_document_roots(frontend, changed))
        for retired in ("compile_collected_document", "compile_document_units"):
            self.assertTrue(CHECKER.validate_document_roots(frontend, lowering + f"\nfn {retired}() {{}}"))

    def test_statements_and_machine_operands_cannot_bypass_the_checked_receiver(self) -> None:
        engine = ROOT / "src/engine/src/source_semantics"
        bindings = (engine / "emission/bindings.rs").read_text()
        machines = (engine / "document_fsms.rs").read_text()
        check = CHECKER.validate_checked_statements
        self.assertEqual(check(bindings, machines), [])
        for use in ("graph.receive_statement(", "self.receive_statement(", "self.checked_value("):
            with self.subTest(use=use):
                self.assertTrue(check(bindings.replace(use, "bypass("), machines))
        for use in ("emit(self, pattern.syntax())", "emit(builder, condition.syntax())",
                    "emit(self, &item)", "emit(self, &value)"):
            with self.subTest(use=use):
                self.assertTrue(check(bindings, machines.replace(use, "bypass()")))
        self.assertTrue(check(bindings, machines + "fn inline_document_fsm() {}"))

    def test_retained_graph_requires_verification_and_exact_outputs(self) -> None:
        engine = ROOT / "src/engine/src/source_semantics"
        emitter = (engine / "emission/mod.rs").read_text()
        outputs = (engine / "output_projection.rs").read_text()
        self.assertEqual(CHECKER.validate_graph_emission(emitter, outputs), [])
        for before in ("module.matches_source(", "module.follows(previous)", "module.follows(None)",
                       ".ordered_dependencies(", "program.verify_checked(", "inliner.emit_documents("):
            with self.subTest(before=before):
                self.assertIn(before, emitter)
                changed = emitter.replace(before, "bypass(", 1)
                self.assertTrue(CHECKER.validate_graph_emission(changed, outputs))
        changed = outputs.replace("self.named_output(name).is_none()", "false", 1)
        self.assertTrue(CHECKER.validate_graph_emission(emitter, changed))

    def canonical_product_sources(self) -> tuple[str, str]:
        return (
            (ROOT / "src/engine/src/program/compiler_planning.rs").read_text(),
            (ROOT / "src/runtime/src/runtime/program/compiler.rs").read_text(),
        )

    def test_canonical_product_encodes_the_actual_artifact(self) -> None:
        program, runtime = self.canonical_product_sources()
        self.assertIn("encode_program_artifact_bytecode_v1(&artifact)", program)
        changed = program.replace("encode_program_artifact_bytecode_v1(&artifact)", "encode_program_artifact_bytecode_v1(&other_artifact)", 1)
        failures = CHECKER.validate_canonical_compilation_product(changed, runtime)
        self.assertTrue(any("encode the exact supplied artifact" in failure for failure in failures), failures)

    def test_canonical_product_requires_the_real_encoder(self) -> None:
        program, runtime = self.canonical_product_sources()
        changed = program.replace("encode_program_artifact_bytecode_v1(&artifact)", "Ok(Vec::new())", 1)
        failures = CHECKER.validate_canonical_compilation_product(changed, runtime)
        self.assertTrue(any("encode the exact supplied artifact" in failure for failure in failures), failures)

    def test_canonical_product_retains_the_actual_artifact(self) -> None:
        program, runtime = self.canonical_product_sources()
        constructor = CHECKER.function_body(program, "pub fn from_canonical_artifact(")
        self.assertIsNotNone(constructor)
        self.assertIn("            artifact,", constructor)
        changed = program.replace(constructor, constructor.replace("            artifact,", "            artifact: other_artifact,", 1), 1)
        failures = CHECKER.validate_canonical_compilation_product(changed, runtime)
        self.assertTrue(any("retain the supplied artifact" in failure for failure in failures), failures)

    def assert_owner_rejects(self, owner: str, before: str, after: str, file: str = "compiler.rs") -> None:
        directory = ROOT / "src/runtime/src/runtime/program"
        original = (directory / file).read_text()

        def check(source: str) -> list[str]:
            if file == "compiler.rs":
                program, _ = self.canonical_product_sources()
                return CHECKER.validate_canonical_compilation_product(program, source)

            def read(name: str) -> str:
                return source if name == file else (directory / name).read_text()

            return CHECKER.validate_import_resolution(read("compiler_documents.rs"), read("compiler_execution.rs"))

        self.assertEqual(check(original), [])
        body = CHECKER.function_body(original, owner)
        self.assertIsNotNone(body)
        self.assertIn(before, body)
        modified = body.replace(before, after, 1)
        self.assertNotEqual(body, modified)
        changed = original.replace(body, modified, 1)
        failures = check(changed)
        self.assertTrue(any(owner in failure for failure in failures), failures)

    def test_projection_must_preserve_runtime_admission_and_explicit_grants(self) -> None:
        for before, after in [
            ("Some(_) => mech_engine::ProjectionResources::Runtime", "None => mech_engine::ProjectionResources::Runtime"),
            ("None => mech_engine::ProjectionResources::Granted", "None => mech_engine::ProjectionResources::Runtime"),
            ("reads: Some(&requests.reads)", "reads: None"),
            ("reads: Some(&requests.reads),\n                        writes,", "reads: Some(&requests.reads), writes: None,"),
        ]:
            with self.subTest(binding=before):
                self.assert_owner_rejects("fn compile_projection(", before, after)

    def test_projection_cannot_discard_the_runtime_catalog(self) -> None:
        self.assert_owner_rejects(
            "fn compile_projection(", "Some(Arc::clone(&self.function_catalog))", "None"
        )

    def test_document_compilation_forwards_the_actual_artifact(self) -> None:
        for before, after in [
            ("from_canonical_artifact(artifact)", "from_canonical_artifact(other_artifact)"),
            ("with_source_dependencies(dependencies)", "with_source_dependencies(empty)"),
        ]:
            with self.subTest(before=before):
                self.assert_owner_rejects("fn source_product(", before, after)
        self.assert_owner_rejects("pub(crate) fn compile_document_artifact(",
                                  "from_artifact(artifact)", "from_artifact(other_artifact)")

    def test_document_compilation_requires_canonical_preparation(self) -> None:
        for owner, call in [
            ("pub(crate) fn compile_document(", "compile_document_parts"),
            ("pub(crate) fn compile_interactive_document(", "compile_document_parts"),
            ("pub(crate) fn compile_canonical_resolved_root(", "compile_canonical_resolved_root_artifact"),
        ]:
            with self.subTest(owner=owner):
                self.assert_owner_rejects(owner, call, "unchecked_preparation")

    def test_inline_and_rooted_artifacts_share_planning_and_finalization(self) -> None:
        for owner in (
            "fn compile_document_parts(",
            "fn compile_canonical_resolved_root_artifact(",
            "fn compile_canonical_roots_parts(",
        ):
            for call in ("compile_canonical_graph_document", "finish_source_artifact"):
                with self.subTest(owner=owner, call=call):
                    self.assert_owner_rejects(owner, call, "alternate")

    def test_document_compilation_retains_the_selected_function_catalog(self) -> None:
        for owner, file in [
            ("fn compile_projection(", "compiler.rs"),
            ("fn check_source_modules(", "compiler_execution.rs"),
            ("fn emit_linked(", "compiler_execution.rs"),
        ]:
            with self.subTest(owner=owner):
                self.assert_owner_rejects(owner, "Arc::clone(&self.function_catalog)", "default_catalog()", file)

    def test_document_compilation_retains_external_contract_resolution(self) -> None:
        for before in (
            "compile_artifact_with_external_contracts",
            "ResidentExternalContractResolver::new",
            "preflight_canonical_artifact",
            "planned_reads, &context.checked_reads",
            "artifact, context.source_dependencies",
        ):
            with self.subTest(before=before):
                self.assert_owner_rejects("fn finish_source_artifact(", before, "alternate")

    def test_step_limits_apply_to_the_final_graph_and_dependencies(self) -> None:
        for owner, before in [
            ("fn compile_canonical_graph_document(", "validate_canonical_planning_step_limit(&result.0)"),
            ("fn compile_canonical_graph_document(", "validate_canonical_planning_candidate"),
            ("fn lower_document_bindings(", "validate_canonical_planning_candidate"),
            ("fn validate_canonical_planning_candidate(", "validate_canonical_planning_step_limit"),
            ("fn validate_canonical_planning_step_limit(", "self.max_planning_steps"),
        ]:
            with self.subTest(owner=owner, before=before):
                self.assert_owner_rejects(owner, before, "unlimited")

    def test_admission_precedes_planning_on_the_shared_graph(self) -> None:
        for call in (
            "resolve_documents", "with_interactive_bindings", "!interactive", "first.source.is_some()", "check_source_modules",
            "admit_document_inputs", "let mut admitted", "admitted.remove(&0)",
            "snapshot_imports", "lower_document_bindings",
        ):
            with self.subTest(call=call):
                self.assert_owner_rejects("fn compile_canonical_graph_document(", call, "alternate")
        self.assert_owner_rejects("fn lower_document_bindings(", "bind_canonical_live_reads", "unchecked_reads")
        self.assert_owner_rejects("fn admit_document_inputs(", "canonical_document_requests", "unchecked")
        self.assert_owner_rejects("fn admit_document_inputs(", "materialize_inline_context_imports", "unchecked")
        self.assert_owner_rejects("fn admit_document_inputs(", "has_imported_reads", "unchecked")
        self.assert_owner_rejects("fn canonical_document_requests(", "resolve_imported_read_paths", "unchecked")
        for token in ("resolve_optional", "context_export", "register_context_import"):
            with self.subTest(token=token):
                self.assert_owner_rejects("fn materialize_inline_context_imports(", token, "unchecked")

    def test_linked_dispatch_depends_on_the_resolved_graph(self) -> None:
        owner = "fn compile_canonical_graph_document("
        for before, after in (
            ("graph.requested > 1 || graph.requires_source_linking()?", "graph.requested > 1"),
            ("graph.requires_source_linking()?", "graph.requires_source_linking()? && needs_syntax"),
            ("if linked {", "if ordered {"),
            ("if linked {", "if linked && frontend.needs_type_environment(doc) {"),
            ("if linked {", "if linked && !interactive {"),
            ("&frontend, context, ordered", "&frontend, context, true"),
            ("with_retained_result_boundary", "ignore_boundary"),
        ):
            with self.subTest(before=before, after=after):
                self.assert_owner_rejects(owner, before, after)
        for token in ("self.requested..", ".requires_source_linking(", "Ok(false)"):
            with self.subTest(token=token):
                self.assert_owner_rejects(
                    "fn requires_source_linking(", token, "unchecked", "compiler_documents.rs"
                )

    def test_source_routes_have_one_unconditional_implementation(self) -> None:
        program, runtime = self.canonical_product_sources()
        directory = ROOT / "src/runtime/src/runtime/program"
        execution = (directory / "compiler_execution.rs").read_text()
        documents = (directory / "compiler_documents.rs").read_text()

        def product(source: str) -> list[str]:
            return CHECKER.validate_canonical_compilation_product(program, source)

        for owner, source, validate in (
            ("fn compile_canonical_graph_document(", runtime, product),
            ("fn compile_projection(", runtime, product),
            ("pub(super) fn check_source_modules(", execution,
             lambda changed: CHECKER.validate_import_resolution(documents, changed)),
        ):
            for gate in ('#[cfg(feature = "compiler")]', '#[cfg(not(feature = "compiler"))]'):
                with self.subTest(owner=owner, gate=gate):
                    changed = source.replace(owner, f"{gate}\n    {owner}", 1)
                    self.assertTrue(any(owner in f for f in validate(changed)))
                    commented = source.replace(owner, f"// {gate}\n    {owner}", 1)
                    self.assertEqual(validate(commented), [])
            with self.subTest(owner=owner, mutation="second body"):
                self.assertTrue(any(owner in f for f in validate(source + f"\n{owner}) {{}}")))
            with self.subTest(owner=owner, mutation="feature switch"):
                body = CHECKER.function_body(source, owner)
                self.assertIsNotNone(body)
                changed = source.replace(body, 'if cfg!(feature = "compiler") { return alternate(); }\n' + body, 1)
                self.assertTrue(any(owner in f for f in validate(changed)))

    def test_source_routes_reject_retired_lowering(self) -> None:
        program, runtime = self.canonical_product_sources()
        for retired in (
            "compile_linked_resolved_roots",
            "compile_resolved_documents",
            "compile_document_with_input_defaults",
            "compile_interactive_document_with_planning_contract_schema_drafts",
            "compile_document_with_planning_contract_schema_drafts",
        ):
            with self.subTest(retired=retired):
                changed = runtime + f"\nfn alternate() {{ frontend.{retired}(); }}"
                failures = CHECKER.validate_canonical_compilation_product(program, changed)
                self.assertTrue(any(retired in failure for failure in failures), failures)

    def test_projection_admission_covers_sources_dependencies_and_host_inputs(self) -> None:
        for owner, call in [
            ("fn plan_document_inputs(", "input.validate_finite"),
            ("fn plan_document_inputs(", "self.compile_projection"),
            ("fn lower_document_bindings(", "self.compile_projection"),
            ("fn lower_document_bindings(", "bind(&compilation)"),
            ("fn compile_projection(", "Some(unit.entry_name())"),
            ("fn compile_projection(", "unit.imports.is_empty()"),
            ("fn compile_projection(", "pending.take()"),
            ("fn compile_projection(", "self.canonical_document_requests"),
            ("fn compile_projection(", "inferred.as_ref().unwrap_or(requests)"),
            ("fn compile_projection(", "!requests.writes.is_empty()"),
            ("fn compile_projection(", "then_some(&requests.writes)"),
            ("fn compile_projection(", "let Some(writes) = writes else"),
            ("fn compile_projection(", "for request in writes.values()"),
            ("fn compile_projection(", "resolve_external_contract"),
            ("fn compile_projection(", "compile_document_projection"),
            ("fn compile_projection(", "checked_observation_schema"),
            ("fn compile_projection(", "retain_static_outputs"),
            ("fn compile_projection(", "checked_observation_value"),
            ("fn compile_projection(", ".rebind(input.schema, value.shape(), live.schemas())"),
        ]:
            with self.subTest(owner=owner, call=call):
                self.assert_owner_rejects(owner, call, "unchecked")

    def test_value_imports_are_admitted_before_provider_planning(self) -> None:
        self.assert_owner_rejects("fn snapshot_imports(", "graph.declared_imports", "unchecked")
        self.assert_owner_rejects("fn snapshot_imports(", ".apply(&exports)", ".apply(&other)")
        for owner, call in (
            ("fn declared_imports(", "program_exports()"),
            ("fn declared_imports(", "dependency: *dep"),
            ("fn select_exports(", "canonical_import_values("),
            ("fn apply(", "get(&key.dependency)"),
            ("fn apply(", "current.get(&key.export)"),
            ("fn bind(", "bind_import_environment"),
        ):
            with self.subTest(owner=owner, call=call):
                self.assert_owner_rejects(owner, call, "unchecked", "compiler_documents.rs")

    def test_selected_imports_are_not_resolved_again_during_lowering(self) -> None:
        self.assert_owner_rejects(
            "fn lower_document_bindings(", "let document =",
            "canonical_import_values(index, scope, imports); let document =",
        )

    def test_resolver_retains_each_owner_hash_and_dependency_order(self) -> None:
        for token in (
            "retain_compilation_source", "import_requires_source_dependency", "uri.as_deref(), ieee",
            "canonical_document_dependency_hash(&units[id].document)", "source_dependencies",
            "active.insert(id)", "visit(*target", "canonical_graph_module_identity",
        ):
            with self.subTest(token=token):
                self.assert_owner_rejects("fn resolve_documents(", token, "alternate", "compiler_documents.rs")

    def test_cached_admission_and_checked_grants_are_required(self) -> None:
        for owner, token in (
            ("fn admitted_import(", "entry.insert(source)"),
            ("fn admitted_import(", "admit_resolved_source"),
            ("fn resolve_import(", "source_request_for_import(declaration, uri)"),
            ("fn resolve_import(", "self.admitted_import(request.clone(), ieee, cache)"),
            ("fn nested_selector(", "declaration.specifier.as_str()"),
            ("fn nested_selector(", "name.as_str()"),
            ("fn require_named_export(", "published.contains(&selector)"),
            ("fn preflight_linked_imports(", "Self::nested_selector"),
            ("fn preflight_linked_imports(", "Self::require_named_export"),
            ("fn preflight_linked_imports(", "check_selector_alias"),
            ("fn preflight_ordered_dependencies(", "value || prior_value"),
            ("fn checked_observation_schema(", "checked_observation_value"),
            ("fn checked_observation_schema(", "canonical_planned_read_schema"),
            ("fn checked_observation_schema(", "request.context_name.clone(), schema"),
            ("fn check_source_modules(", "materialize_inline_context_imports"),
            ("fn check_source_modules(", "has_imported_reads"),
            ("fn check_source_modules(", "resolve_imported_read_paths"),
            ("fn check_source_modules(", "Self::nested_selector"),
            ("fn check_source_modules(", "Self::require_named_export"),
            ("fn check_source_modules(", "selectors.push"),
            ("fn check_source_modules(", "names.insert(*target, name.to_owned())"),
            ("fn check_source_modules(", "nested.push(selectors)"),
            ("fn check_source_modules(", "std::mem::take(&mut nested[id])"),
            ("fn check_source_modules(", "nested: selectors"),
            ("fn check_source_modules(", "multiple || id >= documents.requested"),
            ("fn check_source_modules(", "preflight_ordered_dependencies"),
            ("fn preflight_ordered_dependencies(", "declared_root_values"),
            ("fn preflight_ordered_dependencies(", "declaration.selected_binding(export)"),
            ("fn preflight_ordered_dependencies(", "values.contains(name)"),
            ("fn preflight_ordered_dependencies(", "edges[id].insert(*target)"),
            ("fn preflight_ordered_dependencies(", "live.contains(&id)"),
            ("fn preflight_ordered_dependencies(", "require_declaration_dependency"),
            ("fn require_declaration_dependency(", "SyntaxKind::ActivationScope"),
            ("fn require_declaration_dependency(", "SourceImportAlias::Context"),
            ("fn check_source_modules(", "preflight_linked_imports"),
            ("fn check_source_modules(", "canonical_document_requests"),
            ("fn check_source_modules(", "&requests[id]"),
            ("fn check_source_modules(", "Interface::decode(&bytes)"),
            ("fn check_source_modules(", "producer.owner().canonical_uri"),
            ("fn check_source_modules(", "canonical_import_values"),
            ("fn check_source_modules(", "targets[slot]"),
            ("fn check_source_modules(", "std::mem::take(&mut files[id])"),
            ("fn check_source_modules(", "FileImport {"),
            ("fn check_source_modules(", "ordered && id < documents.requested"),
            ("fn check_source_modules(", "ModuleScope::Ordered(previous)"),
            ("fn check_source_modules(", "ModuleScope::Independent"),
            ("fn check_source_modules(", "check_resolved_module"),
            ("fn check_source_modules(", "named: &dependencies"),
            ("fn check_source_modules(", "roots.push"),
            ("fn check_source_modules(", "emit_linked"),
            ("fn emit_linked(", "compile_resolved_sources"),
            ("fn emit_linked(", "self.graph_options"),
            ("fn compile_linked_artifact(", "enforce_source_byte_limit"),
            ("fn compile_linked_artifact(", "view.ieee_for(doc)"),
            ("fn compile_linked_artifact(", "doc.index_with_diagnostics"),
            ("fn compile_linked_artifact(", "requested, program"),
            ("fn compile_linked_artifact(", "view.validate_canonical_planning_step_limit"),
            ("fn compile_linked_artifact(", "view.finish_source_artifact"),
            ("fn compile_linked_artifact(", "from_artifact(artifact)"),
        ):
            with self.subTest(owner=owner, token=token):
                self.assert_owner_rejects(owner, token, "unchecked", "compiler_execution.rs")

    def test_linked_emission_cannot_recheck_or_relink_the_client(self) -> None:
        for owner, marker in (("fn compile_linked_artifact(", "let view = self.view();"),
                              ("fn emit_linked(", "frontend")):
            for extra in ("host.check_module()", "program.link(client)", "self.source_resolver.resolve(key)"):
                with self.subTest(owner=owner, extra=extra):
                    self.assert_owner_rejects(owner, marker, f"{extra}; {marker}", "compiler_execution.rs")

    def test_import_resolution_cannot_run_twice_or_touch_providers(self) -> None:
        owner = "fn resolve_documents("
        marker = "let requested = units.len();"
        for extra in ("self.resolve_import()", "self.resources.plan_read(request)"):
            with self.subTest(extra=extra):
                self.assert_owner_rejects(owner, marker, f"{marker}\n{extra};", "compiler_documents.rs")

    def test_grant_collection_cannot_sample_a_provider(self) -> None:
        marker = "let mut observations = Vec::new();"
        self.assert_owner_rejects("fn canonical_document_requests(", marker,
                                  f"{marker} self.resources.plan_read(request)?;")

    def test_a_comment_cannot_supply_a_missing_step_limit(self) -> None:
        call = "self.validate_canonical_planning_step_limit(&result.0)?;"
        self.assert_owner_rejects("fn compile_canonical_graph_document(", call, f"// {call}")

    def test_tokens_outside_the_product_constructor_do_not_satisfy_the_guard(self) -> None:
        program, runtime = self.canonical_product_sources()
        changed = program.replace("pub fn from_canonical_artifact(", "pub fn unchecked_product(", 1)
        failures = CHECKER.validate_canonical_compilation_product(changed, runtime)
        self.assertTrue(any("missing the immutable canonical artifact product constructor" in failure for failure in failures), failures)

    def test_canonical_source_proof_rejects_missing_field_assertions(self) -> None:
        source = (ROOT / "src/engine/tests/canonical_document_state.rs").read_text()
        for field in (
            "requirements", "compute_regions", "source_nominal_declarations", "contracts", "inputs",
            "slots", "bindings", "outputs", "constraints", "nodes",
        ):
            pattern = rf"assert_eq!\(\s*artifact\.{field}\(\),\s*decoded\.{field}\(\)\s*\);"
            with self.subTest(field=field):
                changed, count = re.subn(pattern, "", source, count=1)
                self.assertEqual(count, 1)
                self.assertTrue(CHECKER.validate_ordinary_source_proof(changed))
        for assertion in (
            "assert_eq!(artifact.schemas().len(), decoded.schemas().len());",
            "assert_eq!(left.key(), right.key());",
            "assert_eq!(left.canonical_bytes(), right.canonical_bytes());",
            "assert_eq!(artifact.constants().len(), decoded.constants().len());",
            "assert_eq!(artifact_constant, decoded_constant);",
        ):
            with self.subTest(assertion=assertion):
                self.assertTrue(CHECKER.validate_ordinary_source_proof(source.replace(assertion, "")))

    def test_canonical_source_proof_accepts_formatted_field_assertions(self) -> None:
        source = (ROOT / "src/engine/tests/canonical_document_state.rs").read_text()
        self.assertEqual(CHECKER.validate_ordinary_source_proof(source), [])
        source = source.replace(
            "assert_eq!(artifact.inputs(), decoded.inputs());",
            "assert_eq!(\n    artifact.inputs(),\n    decoded.inputs()\n);",
        )
        self.assertEqual(CHECKER.validate_ordinary_source_proof(source), [])

    def test_canonical_source_proof_requires_independent_compilation(self) -> None:
        source = (ROOT / "src/engine/tests/canonical_document_state.rs").read_text()
        changed = source.replace("let repeated = compiled(source).compile_artifact().unwrap();", "")
        self.assertTrue(any("independently twice" in failure for failure in CHECKER.validate_ordinary_source_proof(changed)))

    def test_source_proof_tokens_outside_the_test_do_not_satisfy_the_guard(self) -> None:
        source = (ROOT / "src/engine/tests/canonical_document_state.rs").read_text()
        changed = source.replace(
            "fn canonical_documents_emit_complete_equivalent_bytecode_artifacts()",
            "fn renamed_artifact_test()",
        )
        self.assertTrue(CHECKER.validate_ordinary_source_proof(changed))

    def test_unapproved_runtime_identity_is_rejected(self) -> None:
        manifest = {
            "artifact_fields": ["revision"],
            "forbidden_artifact_tokens": ["CellId"],
        }
        source = "pub struct ProgramArtifact {\n revision: CellId,\n}\nimpl ProgramArtifact { pub fn revision(&self) {} }\n"
        failures = CHECKER.validate_model(source, manifest)
        self.assertTrue(any("CellId" in failure for failure in failures))

    def test_legacy_compatibility_source_is_rejected(self) -> None:
        source = (
            "pub fn compile_source_program() {}\n"
            "pub fn compile_executable_program_artifact(_: CompiledBytecode) {}\n"
            "type Input = LegacyCompiledGraph;"
        )
        failures = CHECKER.validate_source_compiler(source)
        self.assertTrue(any("LegacyCompiledGraph" in failure for failure in failures))

    def test_source_adapter_schema_guess_is_rejected(self) -> None:
        source = """
pub fn compile_source_program() {}
pub fn compile_executable_program_artifact(_: CompiledBytecode) {
    let schema = prior.map(|value| value.schema);
}
// CompiledInstructionRole register_kinds symbol_definitions return_register
// integrity_constraints runtime_entry_by_raw MissingRegisterKind
// MissingRegisterSource IntegrityConstraintSchemaMismatch
"""
        failures = CHECKER.validate_source_compiler(source)
        self.assertTrue(any("prior.map" in failure for failure in failures))

    def test_source_adapter_fallback_name_is_rejected(self) -> None:
        source = """
pub fn compile_source_program() {}
pub fn compile_executable_program_artifact(_: CompiledBytecode) {
    let name = format!("runtime-{function:016x}");
}
// CompiledInstructionRole register_kinds symbol_definitions return_register
// integrity_constraints runtime_entry_by_raw MissingRegisterKind
// MissingRegisterSource IntegrityConstraintSchemaMismatch
"""
        failures = CHECKER.validate_source_compiler(source)
        self.assertTrue(any("runtime-" in failure for failure in failures))

    def test_retired_legacy_semantic_context_is_rejected(self) -> None:
        source = """
pub fn compile_source_program() {}
pub fn compile_executable_program_artifact(_: CompiledBytecode) {}
impl LegacySemanticContext for CompilerLegacyContext {
    fn resolve_named_kind() { LegacyNamedKindUnresolved; }
    fn resolve_nominal() {
        LegacyNominalUnresolved;
        let path = "legacy".to_owned();
    }
}
// CompiledInstructionRole register_kinds symbol_definitions return_register
// integrity_constraints runtime_entry_by_raw MissingRegisterKind
// MissingRegisterSource IntegrityConstraintSchemaMismatch
"""
        failures = CHECKER.validate_source_compiler(source)
        self.assertTrue(any("retains retired semantic boundary" in failure for failure in failures))

    def test_reified_kind_without_canonical_round_trip_is_rejected(self) -> None:
        source = """
pub fn from_canonical_bytes(canonical_bytes: Box<[u8]>) {
    decode_canonical_reified_kind(&canonical_bytes);
}
fn structurally_valid_noncanonical_dimensions_are_rejected() {}
"""
        failures = CHECKER.validate_reified_kind_canonicality(source)
        self.assertTrue(any("canonical_closed_kind_bytes" in failure for failure in failures))

    def test_public_finalized_artifact_field_is_rejected(self) -> None:
        manifest = {
            "artifact_fields": ["revision"],
            "forbidden_artifact_tokens": [],
        }
        for visibility in ("pub", "pub(crate)"):
            source = f"pub struct ProgramArtifact {{\n {visibility} revision: u64,\n}}\nimpl ProgramArtifact {{ pub fn revision(&self) {{}} }}\n"
            failures = CHECKER.validate_model(source, manifest)
            self.assertTrue(any("must be private" in failure for failure in failures))

    def test_namespace_qualified_multiline_types_are_not_extra_fields(self) -> None:
        self.assertEqual(CHECKER.declared_fields("""
    cache:
        crate::resident::Cache,
    hints: std::collections::BTreeMap<u64, u64>,
"""), ["cache", "hints"])

    def test_semantic_contracts_are_private_borrows_and_part_of_revision(self) -> None:
        manifest = json.loads(CHECKER.MANIFEST.read_text())
        model = (ROOT / "src/engine/src/artifact/model.rs").read_text()
        encoding = (ROOT / "src/engine/src/artifact/encoding.rs").read_text()
        for field in ("slot_units", "sample_producers", "opaque_outputs", "callback_selectors"):
            with self.subTest(field=field):
                method = f"pub(crate) fn {field}("
                for changed in (
                    model.replace(method, f"pub fn {field}("),
                    model.replace(f"&self.semantics.{field}", "&self.semantics.other"),
                ):
                    self.assertTrue(any(field in f for f in CHECKER.validate_model(changed, manifest)))
                payload = {
                    "slot_units": "writer.bytes(&key.key());",
                    "sample_producers": "writer.string(&requirement.producer.1);",
                    "opaque_outputs": "writer.bytes(key);",
                    "callback_selectors": "writer.bytes(&selector.contract);",
                }[field]
                for changed in (
                    encoding.replace(f"in &semantics.{field} {{", "in empty {"),
                    encoding.replace(payload, "// " + payload),
                ):
                    self.assertNotEqual(changed, encoding)
                    failures = CHECKER.validate_semantic_contracts(manifest, model, changed)
                    self.assertTrue(any(field in f for f in failures), failures)

    def test_validated_graph_and_semantics_reach_the_same_revision(self) -> None:
        manifest = json.loads(CHECKER.MANIFEST.read_text())
        model = (ROOT / "src/engine/src/artifact/model.rs").read_text()
        encoding = (ROOT / "src/engine/src/artifact/encoding.rs").read_text()
        for before, after in (
            ("pub requirements: super::ApplicationRequirementTable,", ""),
            ("graph: ProgramArtifactDraft,", "pub graph: ProgramArtifactDraft,"),
            ("pub schemas: SchemaTable,", "pub schemas: SchemaTable,\n    cache: RuntimeCache,"),
            ("pub(crate) slot_units: SlotUnitKeys,", "pub slot_units: SlotUnitKeys,"),
            ("&self.graph.requirements", "&self.graph.constants"),
        ):
            with self.subTest(before=before):
                changed = model.replace(before, after)
                self.assertNotEqual(changed, model)
                self.assertTrue(CHECKER.validate_model(changed, manifest))
        for before, after in (
            ("program_revision(&self, &semantics)", "program_revision(&self, &other)"),
            ("self.validate_samples(&semantics.sample_producers)?", ""),
            ("graph: self,", "graph: other,"),
        ):
            with self.subTest(before=before):
                changed = model.replace(before, after)
                self.assertNotEqual(changed, model)
                self.assertTrue(CHECKER.validate_semantic_contracts(manifest, changed, encoding))

    def test_shared_owners_reject_gated_body_and_declaration(self) -> None:
        for code in (
            '#[cfg(test)] pub(super) fn shared() { compile() }',
            'fn shared() { #[cfg(feature = "alt")] compile() }',
            'fn shared() { if cfg!(test) { compile() } }',
        ):
            self.assertTrue(CHECKER.validate_shared_owners(code, "fn shared("), code)

    def test_internal_cache_accessor_keeps_its_declared_visibility(self) -> None:
        manifest = {
            "artifact_fields": ["revision"],
            "artifact_internal_sidecars": [{
                "field": "cache", "read_accessor": "cache", "read_visibility": "crate",
            }],
            "forbidden_artifact_tokens": [],
        }
        source = """
pub struct ProgramArtifact {
    revision: u64,
    cache:
        crate::resident::Cache,
}
impl ProgramArtifact {
    pub fn revision(&self) {}
    pub(crate) fn cache(&self) {}
}
"""
        self.assertEqual(CHECKER.validate_model(source, manifest), [])
        failures = CHECKER.validate_model(source.replace("pub(crate)", "pub"), manifest)
        self.assertTrue(any("cache() is missing" in failure for failure in failures))

    def test_declared_nonwire_sidecar_is_accepted(self) -> None:
        manifest = {
            "artifact_fields": ["revision"],
            "artifact_internal_sidecars": [
                {"field": "shape_hints", "read_accessor": "shape_hint"}
            ],
            "forbidden_artifact_tokens": [],
        }
        source = """
pub struct ProgramArtifact {
    revision: u64,
    shape_hints: Vec<u64>,
}
impl ProgramArtifact {
    pub fn revision(&self) {}
    pub fn shape_hint(&self, slot: usize) { let _ = slot; }
}
"""
        self.assertEqual(CHECKER.validate_model(source, manifest), [])

    def test_unlisted_nonwire_sidecar_is_rejected(self) -> None:
        manifest = {
            "artifact_fields": ["revision"],
            "forbidden_artifact_tokens": [],
        }
        source = """
pub struct ProgramArtifact {
    revision: u64,
    shape_hints: Vec<u64>,
}
impl ProgramArtifact { pub fn revision(&self) {} }
"""
        failures = CHECKER.validate_model(source, manifest)
        self.assertTrue(any("fields changed" in failure for failure in failures))


if __name__ == "__main__":
    unittest.main()
