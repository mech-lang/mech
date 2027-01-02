#!/usr/bin/env python3
"""Enforce the ProgramArtifact and bytecode-v1 semantic boundary."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "tests/architecture/program-artifact/boundary.json"
# These maps contribute to ProgramRevision and the wire representation.
# Raw selectors and semantic identities are private to the engine.
ENGINE_CONTRACTS = {
    "slot_units": "SlotUnitKeys",
    "sample_producers": "SampleProducers",
    "opaque_outputs": "OpaqueOutputs",
    "callback_selectors": "CallbackSelectors",
}


def struct_body(source: str, name: str) -> str | None:
    match = re.search(rf"pub(?:\(crate\))? struct {re.escape(name)}\s*\{{(?P<body>.*?)\n\}}", source, re.S)
    return None if match is None else match.group("body")


def declared_fields(body: str) -> list[str]:
    return re.findall(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*:(?!:)",
        body, re.M,
    )


def public_fields(body: str) -> list[str]:
    return re.findall(
        r"^\s*pub(?:\([^)]*\))?\s+([A-Za-z_][A-Za-z0-9_]*)\s*:(?!:)",
        body, re.M,
    )


def function_body(source: str, signature: str) -> str | None:
    start = source.find(signature)
    if start < 0:
        return None
    opening = source.find("{", start + len(signature))
    if opening < 0:
        return None
    depth = 0
    for index in range(opening, len(source)):
        if source[index] == "{":
            depth += 1
        elif source[index] == "}":
            depth -= 1
            if depth == 0:
                return source[opening + 1 : index]
    return None


def validate_model(source: str, manifest: dict[str, object]) -> list[str]:
    failures: list[str] = []
    body = struct_body(source, "ProgramArtifact")
    if body is None:
        return ["ProgramArtifact declaration is missing"]
    durable_fields = list(manifest["artifact_fields"])
    graph = struct_body(source, "ProgramArtifactDraft") or ""
    semantics = struct_body(source, "ArtifactSemantics") or ""
    graph_fields = manifest.get("graph_fields", [])
    semantic_fields = manifest.get("semantic_fields", [])
    for name, inventory, declaration in (
        ("graph", graph_fields, graph), ("semantics", semantic_fields, semantics)
    ):
        if declared_fields(declaration) != inventory:
            failures.append(f"{name} fields changed: expected {inventory}, found {declared_fields(declaration)}")
    if "graph" in durable_fields:
        if durable_fields != ["revision", "graph", "semantics"]:
            failures.append("durable ProgramArtifact wrapper must contain only revision, graph and semantics")
        if semantic_fields != ["source_nominal_declarations", *ENGINE_CONTRACTS]:
            failures.append("semantic fields must contain exactly the source declarations and canonical contracts")
        for name, ty in (("revision", "ProgramRevision"), ("graph", "ProgramArtifactDraft"),
                         ("semantics", "ArtifactSemantics")):
            if not re.search(rf"^\s*{name}:\s*{ty},", body, re.M):
                failures.append(f"ProgramArtifact lost its {name} binding to {ty}")
        if "requirements: super::ApplicationRequirementTable" not in graph:
            failures.append("ProgramArtifactDraft must carry requirements")
        if not re.search(r"pub\(crate\) struct ArtifactSemantics\b", source) or re.search(
            r"^\s*pub\s+\w+\s*:", semantics, re.M
        ):
            failures.append("ArtifactSemantics must remain internal")
    sidecars = list(manifest.get("artifact_internal_sidecars", []))
    expected = durable_fields + [sidecar["field"] for sidecar in sidecars]
    actual = declared_fields(body)
    if actual != expected:
        failures.append(f"ProgramArtifact fields changed: expected {expected}, found {actual}")
    if public_fields(body):
        failures.append("finalized ProgramArtifact fields must be private")
    for field in ["revision", *graph_fields, *semantic_fields]:
        if field in ENGINE_CONTRACTS:
            signature = f"pub(crate) fn {field}(&self) -> &{ENGINE_CONTRACTS[field]}"
            if (function_body(source, signature) or "").strip() != f"&self.semantics.{field}":
                failures.append(f"ProgramArtifact requires a private borrowed accessor for {field}")
            continue
        if re.search(rf"pub\s+(?:const\s+)?fn\s+{re.escape(field)}\s*\(&self\)", source) is None:
            failures.append(f"ProgramArtifact read-only accessor {field}() is missing")
        if field != "revision":
            location = "graph" if field in graph_fields else "semantics"
            method = re.search(rf"pub\s+(?:const\s+)?fn\s+{field}\s*\(&self\)", source)
            if method and (function_body(source, method.group()) or "").strip() != f"&self.{location}.{field}":
                failures.append(f"ProgramArtifact must borrow {location}.{field}")
    for sidecar in sidecars:
        accessor = sidecar["read_accessor"]
        visibility = sidecar.get("read_visibility", "public")
        if visibility not in {"public", "crate"}:
            failures.append(f"unsupported sidecar accessor visibility: {visibility}")
            continue
        prefix = r"pub\(crate\)" if visibility == "crate" else "pub"
        if re.search(rf"{prefix}\s+(?:const\s+)?fn\s+{re.escape(accessor)}\s*\(", source) is None:
            failures.append(
                f"ProgramArtifact internal sidecar accessor {accessor}() is missing"
            )
    public_impl = function_body(source, "impl ProgramArtifact ") or ""
    if re.search(r"pub(?:\([^)]*\))?\s+(?:const\s+)?fn\s+\w+_mut\s*\(", source) or re.search(
        r"\)\s*->\s*&(?:'\w+\s+)?mut\b", public_impl
    ):
        failures.append("finalized ProgramArtifact exposes a mutable accessor")
    for token in manifest["forbidden_artifact_tokens"]:
        if any(token in section for section in (body, graph, semantics)):
            failures.append(f"ProgramArtifact contains forbidden runtime token {token}")
    prefix = source[: source.index("pub struct ProgramArtifact {")]
    derive = prefix.rsplit("#[derive", 1)[-1]
    if "Deserialize" in derive:
        failures.append("ProgramArtifact must not derive unchecked Deserialize")
    node = struct_body(source, "NodeDeclaration") or ""
    operation = struct_body(source, "OperationNodeBody") or ""
    if "requirements" in graph_fields and not (
        "body: ExecutableNodeBody" in node
        and "Operation(OperationNodeBody)" in source
        and "requirement: Option<ApplicationRequirementId>" in operation
    ):
        failures.append("resident external artifact requirement table lacks per-node requirement identity")
    for token in manifest["forbidden_artifact_tokens"]:
        if token in node or token in operation:
            failures.append(f"NodeDeclaration contains forbidden runtime token {token}")
    return failures


def validate_semantic_contracts(manifest: dict[str, object], model: str, encoding: str) -> list[str]:
    failures: list[str] = []
    finalize = function_body(compiler_code(model), "fn finalize_with(") or ""
    revision = function_body(compiler_code(encoding), "fn program_revision(") or ""
    ordered = (
        "super::validation::validate(&self)?",
        "self.validate_identities(&semantics.slot_units, &semantics.opaque_outputs)?",
        "self.validate_samples(&semantics.sample_producers)?",
        "self.validate_selectors(&semantics.callback_selectors, &semantics.slot_units)?",
        "let revision = super::encoding::program_revision(&self, &semantics)?",
        "Ok(ProgramArtifact { revision, graph: self, semantics,",
    )
    rest = re.sub(r"\s+", "", finalize)
    for check in ordered:
        _, matched, rest = rest.partition(re.sub(r"\s+", "", check))
        if not matched:
            failures.append(f"finalize_with must bind validated graph and semantics through {check}")
            break
    if any(field["field"] in revision for field in manifest["artifact_internal_sidecars"]):
        failures.append("artifact sidecars cannot participate in ProgramRevision")
    if "ProgramRevision::from_bytes(writer.hash.finalize().into())" not in revision:
        failures.append("program_revision must finish the canonical writer")
    mappings = {
        "slot_units": ("slot, key", "u32(slot.get())", "bytes(&key.key())"),
        "opaque_outputs": ("output, key", "u32(output.get())", "bytes(key)"),
        "sample_producers": ("slot, requirement", "u32(slot.get())",
                             "string(&requirement.producer.0)", "string(&requirement.producer.1)"),
        "callback_selectors": ("slot, selector", "u32(slot.get())", "string(&selector.name)",
                               "bytes(&selector.contract)", "u64(selector.targets.len() as u64)",
                               "string(module)", "string(name)"),
    }
    samples = function_body(revision, "if !semantics.sample_producers.is_empty()") or ""
    if samples.count("in &semantics.sample_producers") != 2 or not all(
        key in samples for key in ("requirement.at_use", "requirement.activation", "requirement.compositions")
    ):
        failures.append("ProgramRevision must encode sample_producers observation scopes")
    for field, (pair, *writes) in mappings.items():
        if field not in manifest["semantic_fields"]:
            failures.append(f"durable contract {field} must be listed in semantic_fields")
        block = function_body(revision, f"if !semantics.{field}.is_empty()") or ""
        loop = function_body(block, f"for ({pair}) in &semantics.{field}") or ""
        if f"writer.u64(semantics.{field}.len() as u64)" not in block or any(
            f"writer.{write};" not in loop for write in writes
        ):
            failures.append(f"ProgramRevision must include {field}")
    return failures


def validate_source_compiler(source: str) -> list[str]:
    failures: list[str] = []
    for required in (
        "pub fn compile_source_program",
        "pub fn compile_executable_program_artifact",
        "CompiledBytecode",
    ):
        if required not in source:
            failures.append(f"actual source compiler artifact adapter is missing {required}")
    for token in ("LegacyCompiledGraph", "artifact_from_legacy_graph"):
        if token in source:
            failures.append(f"source compiler retains forbidden compatibility token {token}")
    for required in (
        "CompiledInstructionRole",
        "register_schemas",
        "symbol_definitions",
        "return_register",
        "integrity_constraints",
        "runtime_entry_by_raw",
        "MissingRegisterKind",
        "MissingRegisterSource",
        "IntegrityConstraintSchemaMismatch",
    ):
        if required not in source:
            failures.append(f"source compiler semantic sidecar is missing {required}")

    adapter = function_body(source, "pub fn compile_executable_program_artifact")
    if adapter is None:
        failures.append("source compiler artifact adapter body is missing")
        return failures
    for obsolete in (
        'format!("input-{constant_index}")',
        'format!("runtime-{function:016x}")',
        'format!("host-{requirement}")',
        'format!("resource-{requirement}")',
        "unwrap_or(CompiledNodeKind::Combinational)",
        "constraints: Box::new([])",
        "prior.map(|value| value.schema)",
        "inputs.iter().find_map",
        "RuntimeFunctionId::from_raw",
    ):
        if obsolete in adapter:
            failures.append(f"source compiler adapter retains obsolete semantic guess {obsolete}")

    for retired in ("LegacySemanticContext", "CompilerLegacyContext"):
        if retired in source:
            failures.append(f"source compiler retains retired semantic boundary {retired}")
    return failures


def validate_reified_kind_canonicality(source: str) -> list[str]:
    failures: list[str] = []
    constructor = function_body(source, "pub fn from_canonical_bytes")
    if constructor is None:
        return ["ReifiedKind canonical byte constructor is missing"]
    for required in (
        "decode_canonical_reified_kind",
        "canonical_closed_kind_bytes",
        "reencoded.as_ref() != canonical_bytes.as_ref()",
    ):
        if required not in constructor:
            failures.append(
                f"ReifiedKind canonical byte constructor does not prove canonicality with {required}"
            )
    if "structurally_valid_noncanonical_dimensions_are_rejected" not in source:
        failures.append("ReifiedKind noncanonical dimension regression is missing")
    return failures


def validate_bytecode_sections(source: str, required: list[str]) -> list[str]:
    failures = [f"bytecode v1 section {section} is missing" for section in required if section not in source]
    if "BYTECODE_VERSION: u16 = 1" not in source:
        failures.append("bytecode v1 version declaration changed")
    return failures


def compiler_code(source: str) -> str:
    # Keep feature names in cfg predicates. A comment or ordinary string
    # containing a route must not satisfy an owner check.
    return re.sub(
        r'//[^\n]*|/\*.*?\*/|(\bfeature\s*=\s*"[\w-]+")|"(?:\\.|[^"\\])*"',
        r" \1 ", source, flags=re.S,
    )


def validate_shared_owners(source: str, *owners: str) -> list[str]:
    """A source build must share one checker, regardless of packaging features."""
    code = compiler_code(source)
    failures: list[str] = []
    for owner in owners:
        body = function_body(code, owner)
        if code.count(owner) != 1 or body is None:
            failures.append(f"expected one shared implementation of {owner}")
            continue
        gate = r"#\s*\[\s*cfg(?:_attr)?\s*\([^\]]*\]\s*(?:#\s*\[[^\]]*\]\s*)*"
        if re.search(gate + r"(?:pub(?:\([^)]*\))?\s+)?" + re.escape(owner), code) or re.search(r"\bcfg(?:_attr|!)?\s*\(", body):
            failures.append(f"canonical compilation in {owner} must be independent of build features")
    return failures


def validate_source_routes(source: str, *owners: str) -> list[str]:
    failures = validate_shared_owners(source, *owners)
    code = compiler_code(source)
    for retired in (
        "compile_linked_resolved_roots",
        "compile_resolved_documents",
        "compile_document_with_input_defaults",
        "compile_interactive_document_with_planning_contract_schema_drafts",
        "compile_document_with_planning_contract_schema_drafts",
    ):
        if re.search(rf"\b{retired}\b", code):
            failures.append(f"runtime source compiler retains retired route {retired}")
    return failures


def validate_compiler_owners(
    source: str,
    requirements: dict[str, tuple[str, ...]],
    *,
    forbidden: tuple[str, ...] = (),
    single: tuple[str, ...] = (),
) -> list[str]:
    """Match ordered Rust calls within their owner, ignoring comments and strings."""
    code = compiler_code(source)
    failures: list[str] = []
    for owner, steps in requirements.items():
        body = function_body(code, owner)
        if body is None:
            failures.append(f"canonical compilation is missing {owner}")
            continue
        compact = re.sub(r",(?=[)\]}])", "", re.sub(r"\s+", "", body))
        start = 0
        for step in steps:
            position = compact.find(step, start)
            if position < 0:
                failures.append(f"canonical compilation in {owner} is missing or misorders {step}")
            else:
                start = position + len(step)
        for token in forbidden:
            if token in compact:
                failures.append(f"canonical compilation in {owner} bypasses admission with {token}")
        for token in single:
            if compact.count(token) > 1:
                failures.append(f"canonical compilation in {owner} repeats {token}")
    return failures


def validate_document_roots(frontend: str, lowering: str) -> list[str]:
    """All root documents enter the same checked graph with the host's inputs."""
    # Match each receiver independently of rustfmt's parameter wrapping.
    frontend = re.sub(r"pub fn compile\(\s*", "pub fn compile(", frontend)
    entries = {
        "pub fn compile_expression(": (
            "reject_recovered_syntax(expression)?", "document_lowering::compile_fragment(self,expression.syntax())",
        ),
        "pub fn compile_definition(": (
            "reject_recovered_syntax(definition)?", "document_lowering::compile_fragment(self,definition.syntax())",
        ),
        "pub fn compile_document(": ("self.compile(document)",),
        "pub fn compile(&self,": ("DocumentCompiler{frontend:self.clone()", ".compile(document)"),
        "pub fn with_catalog<": ("DocumentCompiler{frontend:self.clone(),catalog:Some(catalog)",),
        "pub fn interactive(": ("self.frontend.interactive_bindings=true",),
        "pub fn retain_at(": ("self.frontend.retained_result_boundary=Some(boundary)",),
        "pub fn inputs<": ("self.schemas.extend(", "schema.into()"),
        "pub fn reads(": ("self.reads=reads",),
        "pub fn writes(": ("self.writes=writes",),
        "pub fn bindings(": ("self.external=Some(external)", "self.published=Some(published)"),
        "pub fn modules(": ("self.modules=Some(modules)",),
    }
    # Check every compatibility signature, including the schema-body aliases.
    for mode in ("", "interactive_"):
        prefix = f"pub fn compile_{mode}document_with_"
        common = ("self.with_catalog(catalog)",) + ((".interactive()",) if mode else ())
        entries[prefix + "catalog("] = (*common, ".compile(document)")
        for schema in ("", "_schema_drafts"):
            base = (*common, ".inputs(input_schemas)")
            if not mode:
                entries[prefix + "catalog_and_input_schemas" + schema + "("] = (
                    *base, ".compile(document)",
                )
            entries[prefix + "catalog_and_resources" + schema + "("] = (
                *base, ".reads(resource_reads)", ".writes(resource_writes)", ".compile(document)",
            )
            entries[prefix + "planning_contract" + schema + "("] = (
                *base, ".writes(resource_writes)", ".bindings(external_definitions,published_bindings)",
                ".modules(resolved_source_modules)", ".compile(document)",
            )
            if mode:
                entries[prefix + "retained_result" + schema + "("] = (
                    *base, ".writes(resource_writes)", ".modules(resolved_source_modules)",
                    ".retain_at(boundary)", ".compile(document)",
                )
    entries["pub fn compile(self,"] = (
        "frontend.resolve_observation_origins(document,&inputs.reads)",
        "frontend.compile_document_projection(",
        "document,inputs.catalog,&inputs.schemas,inputs.external.unwrap_or(&empty),published,",
        "ProjectionResources::Resolved(&inputs.writes),inputs.modules,",
        "live.require_outputs(published,",
        "live.bind_resource_input(&name,request)",
    )
    projection = "pub fn compile_document_projection("
    failures = validate_shared_owners(frontend, *entries)
    failures.extend(validate_compiler_owners(
        frontend, entries,
        forbidden=("ProjectionResources::Runtime", "compile_collected_document(", ".or_else("),
        single=(".compile(", ".compile_document_projection(", "::compile_fragment("),
    ))
    roots = {
        projection: ("self.compile_selection(", "Selection::document(document)?",
                     "schemas,external,published,options,resources,value_modules,", "defaults.split(graph)"),
        "fn compile_selection(": (
            "self.collect_checked_module(", "self.check_projection_grants(&module,resources)?",
            "program.link(module)?", "self.emit_checked_graph(",
        ),
        "fn check_projection_grants(": ("module.requirements()", "grant==request"),
        "fn compile_ordered_documents(": (
            "module.ordered_root(", "Selection::document(&root.document)?",
            "local.collect_checked_module(", "local.check_projection_grants(",
            "ProjectionResources::Resolved(&root.resource_writes)", "program.link(module)?",
            "frontend.emit_checked_graph(",
        ),
        "fn compile_fragment(": (
            "RetainedRoot{source:source.clone(),owner:None}", "DocumentUnit::Statement(source.clone())",
            ".isolated(frontend)",
        ),
        "fn compile_named_scope(": ("collect_document_units(", ".isolated(frontend)"),
        "fn compile_mika_section(": ("compile_named_scope(", "collect_document_units(", ".isolated(frontend)"),
        "fn isolated(": ("reject_isolated_nominal_declarations(", "local.compile_selection("),
        "fn compile_schema_drafts(": ("self.input_schemas.extend(", "self.frontend.compile_selection(", "self.selection"),
        "fn prepare_mixed_document_with_catalog_and_resources(": (
            "CanonicalCoordinatorPlan{", "device.compile_selection(", "compute.require_outputs(",
            "defaults.split(compute)",
        ),
    }
    failures.extend(validate_shared_owners(lowering, *roots))
    failures.extend(validate_compiler_owners(
        lowering, roots,
        single=(".collect_checked_module(", ".emit_checked_graph(", ".compile_selection("),
    ))
    code = compiler_code(frontend + "\n" + lowering)
    for retired in ("compile_collected_document", "compile_document_units", "compile_document_with_options", "compile_document_with_capture_options",
                    "compile_document_resource_projection", "compile_document_with_planning_projection"):
        if re.search(rf"\b{retired}\b", code):
            failures.append(f"document compiler retains retired route {retired}")
    return failures


def validate_checked_statements(bindings: str, machines: str) -> list[str]:
    """Document and lexical stores must share the same checked receiver."""
    statements = {
        "fn statement(": ("graph.receive_statement(", "BindingSite::Document(initializer)"),
        "fn lexical_statement<": ("self.receive_statement(", "BindingSite::Local"),
        "fn receive_statement<": (
            "statement.checked.get()", "self.checked_value(module,expr,checked)", "Operand::binding(edge,checked)",
        ),
    }
    controls = {
        "fn checked_machine(": ("self.check_machine_context(", "self.emit_machine("),
        "fn machine_payload(": ("emit(self,pattern.syntax())?", "self.conform_schema_draft("),
        "fn lower_declared_fsm_match(": ("emit(builder,condition.syntax())",),
        "fn lower_synchronous_fsm_transitions(": ("emit(self,&item)?", "emit(self,&value)?"),
    }
    failures = validate_shared_owners(bindings, *statements)
    failures.extend(validate_compiler_owners(bindings, statements, single=(".receive_statement(",)))
    failures.extend(validate_shared_owners(machines, *controls))
    failures.extend(validate_compiler_owners(machines, controls))
    if re.search(r"\b(inline_document_fsm|lower_declared_fsm_value|expression_with_expected)\b",
                 compiler_code(machines + "\n" + bindings)):
        failures.append("retained state machine includes an unchecked source path")
    return failures


def validate_graph_emission(emitter: str, outputs: str) -> list[str]:
    """Retained roots verify their module and requested outputs before use."""
    owners = {
        "fn compile_resolved_sources(": ("RetainedRoot::document(", "self.emit_checked_graph("),
        "fn emit_checked_graph(": (
            "module.matches_source(", "module.follows(previous)", "!module.follows(None)",
            ".ordered_dependencies(",
            "program.verify_checked(", "inliner.emit_documents(",
        ),
    }
    failures = validate_shared_owners(emitter, *owners)
    failures.extend(validate_compiler_owners(
        emitter, owners, single=(".verify_checked(", ".emit_documents(", ".emit_checked_graph("),
    ))
    failures.extend(validate_compiler_owners(outputs, {
        "fn require_outputs(": ("fornameinpublished", "self.named_output(name).is_none()", "returnErr("),
    }))
    return failures


def validate_import_resolution(documents: str, execution: str) -> list[str]:
    """One retained graph precedes any lookup of provider representatives."""
    failures = validate_compiler_owners(documents, {
        "fn requires_source_linking(": (
            "forunitin&self.units[self.requested..]{"
            "ifcanonical_frontend(&unit.document).requires_source_linking(&unit.document.document())"
            ".map_err(|e|canonical_compilation_error(e.to_string()))?{returnOk(true);}}Ok(false)",
        ),
        "fn declared_imports(": (
            "for&idin&self.order{",
            "unit.imports.iter().enumerate()",
            "letowner=&self.units[*dep];",
            ".program_exports()",
            "Selection{occurrence,dependency:*dep,export:item.name}",
            "canonical_uri:owner.owner().canonical_uri.clone()",
            "plans.insert(id,DeclaredImports::select_exports(&unit.index.root,origins)?);",
        ),
        "fn select_exports(": (
            "canonical_import_values(index,&SourceScope::Program,&origins)",
            "Ok(Self{origins,selected})",
        ),
        "fn apply(": (
            "for(alias,key)inself.selected{",
            "exports.get(&key.dependency).and_then(|current|current.get(&key.export))",
            "values.insert(alias,value.clone());",
            "Ok(SnapshotImports{origins:self.origins,values})",
        ),
        "fn bind(": ("compilation.bind_import_environment(&self.origins,&self.values)",),
        "fn resolve_documents(": (
            "letmutcache=ImportCache::new();",
            "self.retain_compilation_source(uri,&units[ordinal].document,ordinal<requested);",
            "fordeclarationinunits[ordinal].index.root.program_imports()",
            "if!import_may_resolve_source_dependency(&declaration){continue;}",
            "ifunits[ordinal].source.is_none()&&import_requires_source_dependency(&declaration){returnErr(",
            "self.resolve_import(&declaration,uri.as_deref(),ieee,&mutcache)?",
            "lethash=canonical_document_dependency_hash(retained_root(&dep)?)?;",
            "ifhash!=canonical_document_dependency_hash(&units[id].document)?{returnErr(",
            "units.push(DocumentUnit::rooted(dep)?);",
            "context.source_dependencies.insert(units[id].uri()",
            ".to_owned(),hash);",
            "units[ordinal].imports.push((declaration,id));",
            "if!active.insert(id){returnErr(",
            "visit(*target,units,active,done,order)?;",
            "order.push(id);",
            "for&idin&order{",
            "self.canonical_graph_module_identity(",
            "Ok(ResolvedDocuments{units,requested,order})",
        ),
    }, forbidden=(".plan_read(", ".read(", "activate_external(", ".source_resolver.resolve("),
       single=(".resolve_import(", "ImportCache::new(", "canonical_import_values("))
    failures.extend(validate_source_routes(
        execution, "pub(super) fn check_source_modules(", "pub fn compile_linked_artifact(", "fn emit_linked(",
    ))
    failures.extend(validate_compiler_owners(execution, {
        "fn admitted_import(": (
            "matchcache.entry(request){",
            "Entry::Occupied(entry)=>entry.get().clone()",
            "Entry::Vacant(entry)=>{",
            "self.source_resolver.resolve(entry.key())?",
            "self.admit_resolved_source(source)",
            "doc.with_ieee_intermediates(ieee)",
            "entry.insert(source).clone()",
        ),
        "fn resolve_import(": (
            "letrequest=source_request_for_import(declaration,uri);",
            "self.admitted_import(request.clone(),ieee,cache)?",
            "ifresolved.is_none()",
            "self.admitted_import(SourceRequest::import(",
            ",uri),ieee,cache)?",
            "import_requires_source_dependency(declaration)",
            "RuntimeModuleDependencyMissingError",
        ),
        "fn preflight_ordered_dependencies(": (
            "for&idin&self.order{",
            "declared_root_values(&unit.document.document())",
            "for(declaration,target)in&unit.imports{",
            "selected.insert(local.clone(),(*target,name,value))",
            "(value||prior_value)&&(owner,key)!=(*target,name)",
            "returnErr(canonical_compilation_error(",
            "forexportin&exports[*target]{",
            "ifletSome(binding)=declaration.selected_binding(export){",
            "values.insert(binding);edges[id].insert(*target);",
            "exports[id]=unit.index.root.program_exports().into_iter()",
            ".filter(|name|values.contains(name))",
            "letmutlive:BTreeSet<_>=(0..self.requested).collect();",
            "for&idinself.order.iter().rev(){iflive.contains(&id){",
            "live.extend(edges[id].iter().copied());}else{",
            "self.units[id].require_declaration_dependency(&names[&id])?;",
        ),
        "fn require_declaration_dependency(": (
            "program_imports()",
            "SourceImportAlias::Context(_)",
            "root_scope_nodes()",
            "SyntaxKind::ActivationScope|SyntaxKind::ContextDeclaration",
        ),
        "fn nested_selector(": (
            "declaration.module.as_deref()?",
            "SourceImportKind::Single{name}=&declaration.kind",
            "declaration.item.is_some()&&root!=declaration.specifier",
            "then_some((declaration.specifier.as_str(),name.as_str()))",
        ),
        "fn require_named_export(": (
            "!published.contains(&selector)&&!kind.is_some_and(|k|published.contains(k))",
            "returnErr(canonical_compilation_error(",
            "Ok(selector)",
        ),
        "fn preflight_linked_imports(": (
            "Self::nested_selector(&declaration)",
            "Some((owner,leaf))=>(owner,Some(leaf))",
            "imports.get(name).and_then(|uri|exports.get(uri.as_str()))",
            "Self::require_named_export(name,item,published)?",
            "mech_engine::draft16::Module::check_selector_alias(&selector,&alias)",
        ),
        "fn checked_observation_schema(": (
            "self.checked_observation_value(planned,request)?",
            "letschema=canonical_planned_read_schema(value)?",
            "Ok(Some((request.context_name.clone(),schema)))",
        ),
        "fn check_source_modules(": (
            "forunitin&documents.units{",
            "for(declaration,target)in&unit.imports{",
            "letproducer=&documents.units[*target];",
            "producer.owner().canonical_uri",
            "producer.index.root.program_exports()",
            "targets.push((uri,BTreeMap::new()))",
            "letproducer=&documents.units[*target];",
            "leturi=producer.owner().canonical_uri.as_str();",
            "letname=ifletSome((owner,leaf))=Self::nested_selector(declaration)",
            "producer.index.root.program_exports()",
            "Self::require_named_export(owner,leaf,&published)?",
            "SourceImportAlias::Value(alias)",
            "selectors.push((uri.to_owned(),BTreeMap::from([(local,key)])));owner",
            "names.insert(*target,name.to_owned())",
            "selected.insert(name.to_owned(),uri.to_owned())",
            "crate::resolver::canonical_import_values(",
            "targets[slot].1.insert(local,key);",
            "files.push(targets);nested.push(selectors);",
            "for&idin&documents.order{",
            "self.materialize_inline_context_imports(&unit.index.root.program_imports(),&mutcompiler,None)?;",
            "ifmultiple||id>=documents.requested{",
            "self.preflight_linked_imports(",
            "ifmultiple{documents.preflight_ordered_dependencies(&names)?;}",
            "documents.units.iter().map(",
            "self.canonical_document_requests(",
            "collect::<MResult<Vec<_>>>()?;",
            "Ok(admitted)",
            "ifcompiler.has_imported_reads(){",
            "compiler.resolve_imported_read_paths(&admit()?[id]);",
            "letrequests=admit()?;",
            "self.checked_observation_schema(&requests[id],&mutcontext.checked_reads,provider,path)",
            "Some(Arc::clone(&self.function_catalog))",
            "roots.push((id,name,doc.document()))",
            "letbind=|(uri,bindings):",
            "interfaces.get(uri.as_str())",
            "FileImport{interface,bindings}",
            "letfiles=std::mem::take(&mutfiles[id]).into_iter().map(bind)",
            "letselectors=std::mem::take(&mutnested[id]).into_iter().map(bind)",
            "ifordered&&id<documents.requested{ModuleScope::Ordered(previous)}else{ModuleScope::Independent}",
            ".check_resolved_module_with_selectors(&doc.document(),name,LinkedModuleImports{imports:ModuleImports{named:&dependencies,files},nested:selectors},catalog,scope,&mutresolve)",
            "Interface::decode(&bytes)",
            "program.link(module)",
            "self.emit_linked(frontend,&roots,documents.requested,&program)",
        ),
    }, forbidden=(".plan_read(", ".read(", ".resolve_import(", ".resolve_documents("),
       single=(".source_resolver.resolve(", ".emit_linked(")))
    failures.extend(validate_compiler_owners(execution, {
        "fn compile_linked_artifact(": (
            "letview=self.view();",
            "letroot=roots.iter().find(|(id,..)|*id==0)",
            "letfrontend=view.frontend(root.2);",
            "for&(id,name,doc)inroots{",
            "enforce_source_byte_limit(view.max_source_bytes,u64::from(doc.source().byte_len().0))?;",
            "doc.index_with_diagnostics()?;",
            "ifview.ieee_for(doc)!=view.ieee_for(root.2){returnErr(",
            "retained.push((id,name,doc.document()));",
            "letgraph=view.emit_linked(&frontend,&retained,requested,program)?;",
            "view.validate_canonical_planning_step_limit(&graph)?;",
            "let(artifact,_)=view.finish_source_artifact(&graph,0,CanonicalGraphCompilation::new(None))?;",
            "Ok(ProgramArtifactCompilationProduct::from_artifact(artifact))",
        ),
        "fn emit_linked(": (
            "frontend.compile_resolved_sources(roots,requested,program,Arc::clone(&self.function_catalog),self.graph_options)",
            ".map_err(source_compilation_error)",
        ),
    }, forbidden=(".plan_read(", ".read(", ".resolve_import(", ".resolve_documents(",
                  ".source_resolver.", ".check_source_modules(", ".check_module", ".check_resolved_module",
                  "Module::compile", ".compile_source_artifact(", ".link("),
       single=(".compile_resolved_sources(", ".emit_linked(", ".finish_source_artifact(")))
    return failures


def validate_canonical_compilation_product(program: str, runtime_compiler: str) -> list[str]:
    """Follow the normal retained-source path to its exact immutable artifact."""
    failures: list[str] = []
    constructor = function_body(program, "pub fn from_canonical_artifact(")
    if constructor is None:
        failures.append("normal compiler path is missing the immutable canonical artifact product constructor")
    else:
        compact = re.sub(r"\s+", "", constructor)
        if "letbytecode=encode_program_artifact_bytecode_v1(&artifact)" not in compact:
            failures.append("canonical compilation product does not encode the exact supplied artifact")
        if "Ok(Self{artifact,bytecode," not in compact:
            failures.append("canonical compilation product does not retain the supplied artifact and its encoded bytes")

    # Collect grants for the whole closure before sampling any document.
    failures.extend(validate_compiler_owners(runtime_compiler, {
        "fn admit_document_inputs(": (
            "for(id,unit)ingraph.units.iter().enumerate(){",
            "self.materialize_inline_context_imports(&unit.index.root.program_imports(),&mutfrontend,None)?;",
            "ifgraph.units.len()==1&&!frontend.has_imported_reads(){",
            "self.canonical_document_requests(&mutfrontend,&unit.index.root,&doc.document())?",
            "result.insert(id,(frontend,requests));",
        ),
        "fn materialize_inline_context_imports(": (
            "self.host_interfaces.resolve_optional(&target)?",
            "self.module_manifests.context_export(module,item)?",
            "frontend.register_context_import(target,base_uri.clone(),operations.clone());",
        ),
        "fn canonical_document_requests(": (
            "self.materialize_inline_context_imports(&imports,frontend,Some(&mutcontexts))?;",
            "resolve_canonical_context_bindings(&contexts)?;",
            "frontend.context_requirements(document)",
            "context_operation(binding,&key.path,intent)?;",
            "frontend.resolve_imported_read_paths(&reads);",
        ),
    }, forbidden=(".plan(", ".plan_read(", ".read(", "activate_external(")))

    failures.extend(validate_source_routes(
        runtime_compiler, "fn compile_canonical_graph_document(", "fn compile_projection(",
    ))

    # The exact graph and planning session travel together through finalization.
    finish = "self.finish_source_artifact(&program,planned_reads,context)"
    graph = "let(program,planned_reads)=self.compile_canonical_graph_document("
    failures.extend(validate_compiler_owners(runtime_compiler, {
        "fn source_product(": (
            "ProgramCompilationProduct::from_canonical_artifact(artifact)"
            ".map(|product|product.with_source_dependencies(dependencies))",
        ),
        "pub(crate) fn compile_document(": (
            "Self::source_product(self.compile_document_parts(document,false)?)",
        ),
        "pub(crate) fn compile_interactive_document(": (
            "Self::source_product(self.compile_document_parts(document,true)?)",
        ),
        "pub(crate) fn compile_document_artifact(": (
            "self.compile_document_parts(document,false)"
            ".map(|(artifact,_)|ProgramArtifactCompilationProduct::from_artifact(artifact))",
        ),
        "pub(crate) fn compile_canonical_resolved_root(": (
            "Self::source_product(self.compile_canonical_resolved_root_artifact(resolved,interactive,options)?)",
        ),
        "fn compile_document_parts(": (
            "enforce_source_byte_limit(",
            "letmutcontext=CanonicalGraphCompilation::new(None);",
            graph + "vec![DocumentUnit::new(document,None)?],&mutcontext,CanonicalGraphPurpose::Artifact,interactive)?;",
            finish,
        ),
        "fn compile_canonical_resolved_root_artifact(": (
            "letresolved=self.admit_resolved_source(resolved)?;",
            "letmutcontext=CanonicalGraphCompilation::new(options);",
            graph + "vec![DocumentUnit::rooted(resolved)?],&mutcontext,CanonicalGraphPurpose::Artifact,interactive)?;",
            finish,
        ),
        "fn compile_canonical_roots_parts(": (
            "returnself.compile_canonical_resolved_root_artifact(root,false,Some(options));",
            "letmutcontext=CanonicalGraphCompilation::new(Some(options));",
            graph + "roots,&mutcontext,CanonicalGraphPurpose::Artifact,false)?;",
            finish,
        ),
        "fn compile_canonical_graph_document(": (
            "letgraph=self.resolve_documents(roots,context)?;",
            "ifinteractive{frontend=frontend.with_interactive_bindings();}",
            "ifinteractive&&letSome(boundary)=self.retained_result_boundary{"
            "frontend=frontend.with_retained_result_boundary(boundary);}",
            "letlinked=graph.requested>1||graph.requires_source_linking()?;"
            "letresult=iflinked{"
            "letordered=graph.requested>1||(!interactive&&first.source.is_some());"
            "(self.check_source_modules(&graph,&frontend,context,ordered)?,0)"
            "}else{letmutadmitted=self.admit_document_inputs(&graph,context,Some(frontend))?;"
            "letimports=self.snapshot_imports(&graph,context,&mutadmitted)?;"
            "let(frontend,requests)=admitted.remove(&0).expect();"
            "self.lower_document_bindings(first,frontend,requests,imports,context,purpose)?};",
            "self.validate_canonical_planning_step_limit(&result.0)?;",
            "ifmatches!(purpose,CanonicalGraphPurpose::RetainedPlan(_)){"
            "self.validate_canonical_planning_candidate(&result.0,result.1,&context.checked_reads)?;}",
            "Ok(result)",
        ),
        "fn plan_document_inputs(": (
            "self.canonical_document_requests(",
            "input.validate_finite()?;",
            "self.compile_projection(",
        ),
        "fn compile_projection(": (
            "letmutpending=matchprojection{DocumentProjection::Root{unit,..}ifunit.imports.is_empty()=>{Some(&unit.index.root)}",
            "letentry=matchprojection{DocumentProjection::Root{unit,..}=>Some(unit.entry_name()),_=>None};",
            "letwrites=matches!(projection,DocumentProjection::Inputs(_)).then_some(&requests.writes);",
            "ifentry.is_none()&&!requests.writes.is_empty(){letSome(writes)=writeselse{returnErr(",
            "if!requests.reads.is_empty(){letresolver=ResidentExternalContractResolver::new(self.resources);",
            "forrequestinwrites.values(){",
            "ExternalRequirementContractResolver::resolve_external_contract(&resolver,&requirement)?.is_none(){returnErr(",
            ".compile_document_projection(entry.unwrap_or(),&document.document(),Some(Arc::clone(&self.function_catalog)),"
            "&schemas,external,published,self.graph_options,"
            "matchentry{Some(_)=>mech_engine::ProjectionResources::Runtime,"
            "None=>mech_engine::ProjectionResources::Granted{reads:Some(&requests.reads),writes}},modules,",
            "ifletSome(index)=pending.take(){inferred=Some(self.canonical_document_requests("
            "&mutself.frontend(document),index,&document.document())?);}",
            "letreads=&inferred.as_ref().unwrap_or(requests).reads;",
            "self.checked_observation_schema(reads,planned,provider,path)",
            "ifentry.is_some(){returnOk((live,defaults,BTreeMap::new()));}",
            "DocumentProjection::Static(names)=>live.retain_static_outputs(names)",
            "forinputin&live.program().inputs{",
            "ifletSome(request)=requests.reads.get(&input.name){",
            "self.checked_observation_value(planned,request)?",
            ".rebind(input.schema,value.shape(),live.schemas())",
            "Ok((live,defaults,samples))",
        ),
        "fn lower_document_bindings(": (
            "for(name,value)in&imports.values{",
            "canonical_closed_input_schema(",
            "letmutmodules=imports.modules();",
            "DocumentProjection::Exports(&modules)",
            "self.compile_projection(document,&frontend,&requests,schemas,projection,samples)?;",
            "imports.bind(&compilation)",
            ".bind_input_constants(",
            "ifpurpose==CanonicalGraphPurpose::Dependency{",
            "self.validate_canonical_planning_candidate(&program,0,&context.checked_reads)?;",
            "bind_canonical_live_reads(program,requests.reads)",
        ),
        "fn snapshot_imports(": (
            "graph.declared_imports(",
            "for&idin&graph.order{",
            "selections.remove(&id).expect(",
            ".apply(&exports)?;",
            "self.lower_document_bindings(",
            "activate_external(",
        ),
        "fn validate_canonical_planning_candidate(": (
            "self.validate_canonical_planning_step_limit(program)?;",
            "self.preflight_canonical_artifact(&artifact,planned_read_prefix,checked_reads)",
        ),
        "fn validate_canonical_planning_step_limit(": (
            "ifprogram.program().nodes.len()>self.max_planning_steps{returnErr(",
        ),
        "fn finish_source_artifact(": (
            "letartifact=program.compile_artifact_with_external_contracts(&ResidentExternalContractResolver::new(self.resources))",
            "ifSelf::has_canonical_resource_write(program){"
            "self.preflight_canonical_artifact(&artifact,planned_reads,&context.checked_reads)?;}",
            "Ok((artifact,context.source_dependencies))",
        ),
    }, forbidden=(".resolve_import(", ".canonical_graph_imports(", ".collect_module_dependencies(",
                  ".compile_document_projection_with_grants(", "canonical_import_values(", ".bind_resolved_imports("),
       single=(".resolve_documents(", ".compile_canonical_graph_document(", ".finish_source_artifact(",
               ".check_source_modules(", ".compile_document_projection(")))
    return failures


def validate_ordinary_source_proof(source: str) -> list[str]:
    proof = function_body(
        source, "fn canonical_documents_emit_complete_equivalent_bytecode_artifacts()"
    )
    if proof is None:
        return ["ordinary-source artifact proof is missing its canonical document test"]
    failures: list[str] = []
    for required in (
        "include_str!",
        "scalar-alias.mec",
        "state-register.mec",
        "matrix-literal.mec",
        "comparison-output.mec",
        "integrity-constraint.mec",
        "compiled(source).compile_artifact()",
        "encode_program_artifact_bytecode_v1(&artifact)",
        "encode_program_artifact_bytecode_v1(&repeated)",
        "decode_program_artifact_bytecode_v1(&bytecode)",
        "encode_program_artifact_bytecode_v1(&decoded)",
        "assert_eq!(bytecode, reencoded)",
        "assert_eq!(artifact.revision(), repeated.revision())",
        "assert_eq!(artifact.revision(), decoded.revision())",
    ):
        if required not in proof:
            failures.append(f"ordinary-source artifact proof is missing {required}")
    compact = re.sub(r"\s+", "", proof)
    for field in (
        "requirements", "compute_regions", "source_nominal_declarations", "contracts", "inputs",
        "slots", "bindings", "outputs", "constraints", "nodes",
    ):
        assertion = f"assert_eq!(artifact.{field}(), decoded.{field}())"
        if re.sub(r"\s+", "", assertion) not in compact:
            failures.append(f"ordinary-source artifact proof is missing {assertion}")
    for required in (
        "assert_eq!(artifact.schemas().len(), decoded.schemas().len())",
        "for (left, right) in artifact.schemas().entries().zip(decoded.schemas().entries())",
        "assert_eq!(left.key(), right.key())",
        "assert_eq!(left.canonical_bytes(), right.canonical_bytes())",
        "assert_eq!(artifact.constants().len(), decoded.constants().len())",
        "for raw in 0..artifact.constants().len()",
        "artifact.constants().get(id).unwrap().canonical_snapshot_bytes(artifact.schemas()).unwrap()",
        "decoded.constants().get(id).unwrap().canonical_snapshot_bytes(decoded.schemas()).unwrap()",
        "assert_eq!(artifact_constant, decoded_constant)",
    ):
        if re.sub(r"\s+", "", required) not in compact:
            failures.append(f"ordinary-source artifact proof is missing {required}")
    if proof.count("compiled(source).compile_artifact()") < 2:
        failures.append("ordinary-source artifact proof must compile each fixture independently twice")
    if re.search(
        r"assert_eq!\(\s*bytecode,\s*mech_engine::encode_program_artifact_bytecode_v1"
        r"\(&repeated\)\.unwrap\(\)\s*\);",
        proof,
    ) is None:
        failures.append("ordinary-source artifact proof must compare independently compiled bytes")
    return failures


def run(root: Path = ROOT) -> list[str]:
    manifest = json.loads((root / MANIFEST.relative_to(ROOT)).read_text())
    failures: list[str] = []
    model = (root / "src/engine/src/artifact/model.rs").read_text()
    compiler = (root / "src/engine/src/artifact/compiler.rs").read_text()
    bytecode = (root / "src/engine/src/artifact/bytecode/mod.rs").read_text()
    sections = (root / "src/core/src/program/bytecode/section.rs").read_text()
    sections += (root / "src/core/src/program/bytecode/header.rs").read_text()
    test = (root / "src/engine/tests/program_artifact_contract.rs").read_text()
    program = (root / "src/engine/src/program/compiler_planning.rs").read_text()
    runtime_compiler = (root / "src/runtime/src/runtime/program/compiler.rs").read_text()
    encoding = (root / "src/engine/src/artifact/encoding.rs").read_text()
    snapshot_data = (root / "src/core/src/snapshot/data.rs").read_text()
    failures.extend(validate_model(model, manifest))
    failures.extend(validate_semantic_contracts(manifest, model, encoding))
    failures.extend(validate_source_compiler(compiler))
    failures.extend(validate_reified_kind_canonicality(snapshot_data))
    failures.extend(validate_bytecode_sections(sections, manifest["bytecode_sections"]))
    for required in (
        "encode_program_artifact_bytecode_v1",
        "decode_program_artifact_bytecode_v1",
        "decode_program_artifact_sections",
        "write_bytecode_with_artifact",
        "ProgramArtifactDraft",
    ):
        if required not in bytecode:
            failures.append(f"typed bytecode artifact path is missing {required}")
    for forbidden in ("LegacyValue", "LegacyCompiledGraph", "artifact_from_legacy_graph"):
        if forbidden in bytecode:
            failures.append(f"bytecode decoder retains forbidden compatibility token {forbidden}")
    failures.extend(validate_canonical_compilation_product(program, runtime_compiler))
    engine = root / "src/engine/src/source_semantics"
    failures.extend(validate_document_roots(
        (engine / "frontend.rs").read_text(),
        (engine / "document_lowering.rs").read_text(),
    ))
    failures.extend(validate_checked_statements(
        (engine / "emission/bindings.rs").read_text(),
        (engine / "document_fsms.rs").read_text(),
    ))
    failures.extend(validate_graph_emission(
        (engine / "emission/mod.rs").read_text(),
        (engine / "output_projection.rs").read_text(),
    ))
    failures.extend(validate_import_resolution(
        (root / "src/runtime/src/runtime/program/compiler_documents.rs").read_text(),
        (root / "src/runtime/src/runtime/program/compiler_execution.rs").read_text(),
    ))
    source_proof = (root / "src/engine/tests/canonical_document_state.rs").read_text()
    failures.extend(validate_ordinary_source_proof(source_proof))
    for required in (
        "IntegrityConstraintSchemaMismatch",
        "CompiledTypeBindingMismatch",
    ):
        if required not in test:
            failures.append(f"malformed artifact regression proof is missing {required}")
    if 'b"mech-program-v1\\0"' not in encoding:
        failures.append("ProgramRevision domain separator changed")
    return failures


def main() -> int:
    failures = run()
    if failures:
        for failure in failures:
            print(f"ProgramArtifact contract failure: {failure}", file=sys.stderr)
        return 1
    print("ProgramArtifact and bytecode-v1 boundary: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
