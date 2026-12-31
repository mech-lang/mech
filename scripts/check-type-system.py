#!/usr/bin/env python3
"""Check Type System v1 semantic authority."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import Pattern


sys.path.insert(0, str(Path(__file__).resolve().parent))
from rust_source import rust_code


ROOT = Path(__file__).resolve().parents[1]
TYPE_MODULES = (
    "src/core/src/type_system/mod.rs",
    "src/core/src/type_system/builtin.rs",
    "src/core/src/type_system/resolved.rs",
    "src/core/src/type_system/solver.rs",
    "src/core/src/type_system/conversion.rs",
    "src/core/src/type_system/scheme.rs",
    "src/core/src/type_system/diagnostic.rs",
)
REQUIRED = TYPE_MODULES + (
    "src/core/src/lib.rs",
    "src/core/src/kind_scheme.rs",
    "src/core/src/cell_binding.rs",
    "src/core/src/function/catalog.rs",
    "src/core/src/function/specialization.rs",
    "src/engine/src/draft16/eval.rs",
    "src/engine/src/draft16/aggregate.rs",
    "src/engine/src/draft16/catalog.rs",
    "src/engine/src/draft16/call.rs",
    "src/engine/src/source_semantics/emission/invocation.rs",
    "src/engine/src/source_semantics/emission/values.rs",
    "src/engine/src/source_semantics/frontend.rs",
    "src/engine/src/source_semantics/ordered_effects.rs",
    "src/engine/src/source_semantics/numeric_boundaries.rs",
    "src/engine/src/source_semantics/numeric_emission.rs",
    "src/engine/src/source_semantics/checked_numeric.rs",
    "src/engine/src/intrinsics/aggregate.rs",
    "src/engine/src/function/resolver.rs",
    "src/engine/src/intrinsics/kind_conversion.rs",
    "src/engine/src/resident/conversion.rs",
    "src/runtime/src/runtime/program/tests/mod.rs",
    "src/core/tests/type_system_builtin.rs",
    "src/core/tests/type_system_solver.rs",
    "src/core/tests/type_system_conversion.rs",
    "src/core/tests/type_system_catalog.rs",
    "src/stdlib/tests/type_system_source.rs",
)
BUILTINS = (
    ("U8", 0), ("U16", 1), ("U32", 2), ("U64", 3), ("U128", 4),
    ("I8", 5), ("I16", 6), ("I32", 7), ("I64", 8), ("I128", 9),
    ("F32", 10), ("F64", 11), ("C64", 12), ("R64", 13),
    ("String", 14), ("Bool", 15), ("C32", 16),
)
PREDICATES = (
    "Number", "Real", "Integer", "FloatingPoint", "Ordered",
    "Negatable", "RangeEndpoint", "Equatable", "Keyable",
)
STORAGE_FORBIDDEN = (
    "FunctionValueRepresentation", "FunctionRuntimeType",
    "FunctionMatrixRepresentation", "FunctionMatrixStoragePattern",
    "FunctionMatrixElement", "RuntimeFunctionSignature", "RuntimeFunctionEntry",
    "MechFunctionFactory", "ValueCell", "CanonicalCellId",
    "StorageCapabilityDescriptor", "same_storage",
)
WIRE_ROOTS = (
    "src/core/src/program/bytecode", "src/core/src/schema/encoding.rs",
    "src/core/src/operation_contract/encoding.rs", "src/bytecode",
    "src/engine/src/artifact", "src/abi",
)
TYPE_SYSTEM_WIRE_NAMES = (
    "ResolvedCall", "ConversionPlan", "ConversionStep", "TypeConstraintEnvironment",
    "KindPredicateEvidence", "BuiltinKindPredicate",
)

def _brace_end(code: str, opening: int) -> int | None:
    depth = 0
    for index in range(opening, len(code)):
        if code[index] == "{":
            depth += 1
        elif code[index] == "}":
            depth -= 1
            if depth == 0:
                return index
    return None


def extract_item_body(source: str, pattern: Pattern[str]) -> str | None:
    return _item_body_from_code(rust_code(source), pattern)


def _item_body_from_code(code: str, pattern: Pattern[str]) -> str | None:
    match = pattern.search(code)
    if match is None:
        return None
    opening = code.find("{", match.end())
    if opening < 0:
        return None
    end = _brace_end(code, opening)
    return None if end is None else code[opening + 1:end]


def extract_item_body_raw(source: str, pattern: Pattern[str]) -> str | None:
    """Extract an item with comments/literals preserved after structural matching."""
    code = rust_code(source)
    match = pattern.search(code)
    if match is None:
        return None
    opening = code.find("{", match.end())
    if opening < 0:
        return None
    end = _brace_end(code, opening)
    return None if end is None else source[opening + 1:end]


def strip_cfg_test_modules(source: str) -> str:
    code = rust_code(source)
    out = list(code)
    cursor = 0
    while True:
        start = code.find("#[", cursor)
        if start < 0:
            break
        close = code.find("]", start + 2)
        if close < 0:
            break
        attribute = code[start:close + 1]
        cursor = close + 1
        if not re.search(r"\bcfg\b", attribute) or not re.search(r"\btest\b", attribute):
            continue
        module = re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{", code[close + 1:])
        if module is None:
            continue
        opening = code.find("{", close + 1, close + 1 + module.end())
        end = _brace_end(code, opening)
        if end is None:
            break
        for index in range(start, end + 1):
            if out[index] not in "\r\n":
                out[index] = " "
        cursor = end + 1
    return "".join(out)


def _read(root: Path, relative: str, found: list[str]) -> str:
    path = root / relative
    if not path.is_file():
        found.append(f"required file is missing: {relative}")
        return ""
    return path.read_text(encoding="utf-8")


def _rust_files(root: Path, relative: str):
    path = root / relative
    if path.is_file() and path.suffix == ".rs":
        yield path
    elif path.is_dir():
        yield from path.rglob("*.rs")




def operator_failures(sources: dict[str, str]) -> list[str]:
    """Check the numeric and catalog branches from infix selection through emission."""
    files = {
        name: strip_cfg_test_modules(sources[f"src/engine/src/{directory}/{name}.rs"])
        for directory, modules in (
            ("draft16", ("eval", "aggregate", "catalog")),
            ("source_semantics", ("numeric_boundaries", "numeric_emission", "checked_numeric")),
            ("source_semantics/emission", ("values",)),
        )
        for name in modules
    }
    failures = []

    def route(module, function, *calls):
        body = _item_body_from_code(files[module], re.compile(rf"\bfn\s+{function}\b")) or ""
        for call in calls:
            if not re.search(rf"\b{re.escape(call)}\s*\(", body):
                failures.append(f"formula + lost semantic call {function} -> {call}")
        return body

    # Verify the symbolic visit, its occurrence record and the readers of
    # that record. Emission must never select another overload or plan.
    front = route("eval", "binary_step", "operand_pair", "check_binary")
    record = route("eval", "check_binary", "binary_with_plan", "get_or_init")
    decision = route("eval", "binary_with_plan", "CheckedOperation::resolve",
                     "CheckedOperation::arithmetic", "operator_call")
    catalog = route("aggregate", "operator_call", "CatalogBinding::operator", "select_call")
    select = route("catalog", "select_call", "declared_operation", "select_catalog_call")
    pair = route("values", "producer", "checked_call", "emit_numeric_pair")

    def compact(code):
        return re.sub(r"\s+", "", code)

    selected = compact(catalog)
    emitted = compact(pair)
    if ("Box::new(CheckedBinary{" not in compact(record)
            or "CheckedOperation::WholeEquality(operator,Box::new(call))" not in compact(decision)
            or "target:Dispatch::Catalog(selected)" not in selected
            or not 0 <= selected.find(".select_call(") < selected.find("Ok(CheckedCall{")
            or "letchecked=site.get()" not in emitted
            or "letoperation=checked.operation.as_ref()" not in emitted
            or "CheckedOperation::WholeEquality(op,call)=>self.checked_call(" not in emitted
            or ".emit_numeric_pair(operation,[a.edge,b.edge],syntax)" not in emitted
            or re.search(r"\b(?:select_call|resolve_maintained_call|select_catalog_call)\s*\(", pair)):
        failures.append("formula + lost checked operator selection before emission")
    route("numeric_boundaries", "emit_checked_operation", "emit_numeric_operation")
    route("numeric_boundaries", "emit_numeric_operation", "emit_with_schema_draft")

    dispatch = route("numeric_boundaries", "emit_numeric_pair", "numeric_arithmetic",
                     "numeric_comparison", "refine_numeric_result")
    comparison = route("numeric_emission", "numeric_comparison", "emit_resolved_comparison",
                       "verify_resolved_operator")
    comparison_emission = route("numeric_boundaries", "emit_resolved_comparison",
                                "verify_resolved_operator", "emit_with_schema_draft")
    if not re.search(r"\barithmetic\s*\(\s*Arithmetic\s*,\s*"
                     r"Number::resolve_binary_with_intermediates\s*\)"
                     r"\s*\{[^}]*\bAdd\s*=>", files["checked_numeric"]):
        failures.append("formula + does not select the core numeric planner")
    arithmetic = route("numeric_emission", "numeric_arithmetic", "emit_resolved_arithmetic",
                       "verify_resolved_operator", "numeric_result")
    emission = route("numeric_boundaries", "emit_resolved_arithmetic", "verify_resolved_operator",
                     "emit_numeric_operation")
    # The checked decision owns the plan. Neither routing nor emission
    # may re-plan the operands through a second call or a direct Number API.
    # A non-recording value evaluation can still evaluate a literal after
    # the selected operation has returned. Only exclude that exact fallback.
    chosen = _item_body_from_code(decision, re.compile(r"\bif\s+let\s+Some\(operator\)\s*=\s*operator\b")) or ""
    routing = "\n".join((front, record, decision, catalog, select, pair, dispatch,
                         arithmetic, emission, comparison, comparison_emission))
    routing = re.sub(r"return Ok\(Value::numeric\(a\.binary\(op, b, target\)\?\)\);", "", routing, count=1)
    if (len(re.findall(r"\bCheckedOperation::resolve\s*\(", routing)) != 1
            or "letplan=CheckedOperation::resolve(" not in compact(chosen)
            or "*cell=Some(plan);" not in compact(chosen)
            or not compact(chosen).endswith("returnOk(result);")
            or re.search(r"\bbinary\s*\(", chosen)
            or re.search(r"\b(?:binary|resolve_binary(?:_with_intermediates)?)\s*\(", routing)):
        failures.append("formula + must resolve numeric operands exactly once")
    route("numeric_boundaries", "verify_resolved_operator", "verify_checked_declaration")

    if re.search(r"\.\s*representation\b|\b(?:runtime_type|storage)\b", routing, re.I):
        failures.append("formula + inspects runtime representation or storage while routing")
    return failures


def emits_boolean_guard(match_lowering: str) -> bool:
    """Check the guard's schema and destination through the shared arm evaluator."""
    body = extract_item_body(
        match_lowering,
        re.compile(r"\blet\s+evaluate\s*=\s*\|[^|]*,\s*expr\s*:\s*&Expr\s*,\s*guard\s*:\s*bool\s*\|"),
    ) or ""
    flow = re.sub(r"\s+", "", body)
    # Guard evaluation precedes value or callback target selection. The
    # immutable pair must reach the emitter without shadowing either name.
    return (
        flow.startswith("letarm=&alternatives[index];let(result,destination)=ifguard{"
                        "(&Kind::Bool,Destination::Operand)}else{")
        and flow.endswith("frame.value(module,expr,result,destination)")
        and re.findall(r"\b(?:result|destination|expr)\b", body)
        == ["result", "destination", "expr", "result", "destination"]
    )


def failures(root: Path) -> list[str]:
    root = root.resolve()
    found: list[str] = []
    sources = {relative: _read(root, relative, found) for relative in REQUIRED}

    lib = rust_code(sources["src/core/src/lib.rs"])
    if not re.search(r"\bpub\s+mod\s+type_system\s*;", lib):
        found.append("type_system is not a public core module")
    if not re.search(r"\bpub\s+use\s+self::type_system::\*\s*;", lib):
        found.append("core does not publicly re-export type_system")
    if re.search(r"\bpub\s+mod\s+type_solver\b", lib):
        found.append("retired public type_solver module remains")

    module = rust_code(sources[TYPE_MODULES[0]])
    for name in ("builtin", "resolved", "solver", "conversion", "scheme", "diagnostic"):
        if not re.search(rf"\bpub\s+mod\s+{name}\s*;", module):
            found.append(f"type_system does not declare {name}")
        if not re.search(rf"\bpub\s+use\s+self::{name}::\*\s*;", module):
            found.append(f"type_system does not re-export {name}")

    target_pattern = re.compile(r"\b(?:Resident\w*|Gpu\w*|GPU\w*|NativeLayout\w*|Allocation\w*)\b")
    for path in _rust_files(root, "src/core/src/type_system"):
        relative = path.relative_to(root).as_posix()
        code = rust_code(path.read_text(encoding="utf-8"))
        for forbidden in STORAGE_FORBIDDEN:
            if re.search(rf"\b{forbidden}\b", code):
                found.append(f"{relative}: storage-bound type-system identifier {forbidden}")
        match = target_pattern.search(code)
        if match:
            found.append(f"{relative}: target-specific type-system identifier {match.group()}")

    builtin = sources["src/core/src/type_system/builtin.rs"]
    builtin_body = extract_item_body(builtin, re.compile(r"\benum\s+BuiltinScalarKind\b")) or ""
    for name, ordinal in BUILTINS:
        if not re.search(rf"\b{name}\s*=\s*{ordinal}(?!\d)\s*,?", builtin_body):
            found.append(f"BuiltinScalarKind lost fixed ordinal {name}={ordinal}")
    if len(re.findall(r"\b(?:U8|U16|U32|U64|U128|I8|I16|I32|I64|I128|F32|F64|C32|C64|R64|String|Bool)\s*=", builtin_body)) != len(BUILTINS):
        found.append("BuiltinScalarKind is not the complete scalar ordinal registry")
    predicate_body = extract_item_body(
        builtin, re.compile(r"\benum\s+BuiltinKindPredicate\b")
    ) or ""
    declared_predicates = tuple(
        re.findall(r"(?m)^\s*([A-Z][A-Za-z0-9_]*)\s*,", predicate_body)
    )
    if declared_predicates != PREDICATES:
        found.append(
            "BuiltinKindPredicate is not exactly the closed nine-predicate vocabulary"
        )
    for name in PREDICATES:
        if not re.search(rf"\b{name}\b", predicate_body):
            found.append(f"BuiltinKindPredicate is missing {name}")

    constraints = extract_item_body(
        sources["src/core/src/kind_scheme.rs"], re.compile(r"\benum\s+KindConstraint\b")
    ) or ""
    for variant in ("Satisfies", "Promotes", "DimensionCompatible"):
        if not re.search(rf"\b{variant}\b", constraints):
            found.append(f"KindConstraint is missing {variant}")
    for retired in ("Keyable", "TableJoin"):
        if re.search(rf"(?m)^\s*{retired}\s*(?:\(|\{{)", constraints):
            found.append(f"KindConstraint retains operation-specific {retired}")

    for relative, declaration in (
        ("src/core/src/type_system/builtin.rs", "BuiltinKindPredicateSet"),
        ("src/core/src/type_system/resolved.rs", "KindPredicateEvidence"),
    ):
        if re.search(
            rf"(?m)^\s*pub\s+(?:struct|enum)\s+{declaration}\b",
            sources[relative],
        ):
            found.append(f"predicate implementation detail {declaration} is public")
    if re.search(r"(?m)^\s*pub\s+fn\s+intrinsic_kind_satisfies_predicate\b", builtin):
        found.append("intrinsic predicate classifier is public")
    if re.search(
        r"(?m)^\s*pub\s+fn\s+predicates_for\b",
        sources["src/core/src/type_system/resolved.rs"],
    ):
        found.append("predicate evidence lookup is public")

    solver = rust_code(sources["src/core/src/type_system/solver.rs"])
    if re.search(r"\b(?:unify_rigid_dimensions|rigid_dimension_alias|rigid_aliases)\b", solver):
        found.append("solver retains a rigid-dimension alias path")
    evolution = extract_item_body(
        sources["src/core/src/type_system/solver.rs"], re.compile(r"\bfn\s+dimension_evolution\b")
    ) or ""
    for expression in ("Add", "Multiply", "Min", "Max"):
        if not re.search(rf"DimensionExpr\s*::\s*{expression}\b", evolution):
            found.append(f"compound dimension evolution omits {expression}")
    if not re.search(r"\.\s*max\s*\(", evolution):
        found.append("compound dimension evolution does not take the maximum child evolution")
    less_equal = extract_item_body(
        sources["src/core/src/type_system/solver.rs"], re.compile(r"\bfn\s+prove_less_equal\b")
    ) or ""
    greater_equal = extract_item_body(
        sources["src/core/src/type_system/solver.rs"], re.compile(r"\bfn\s+prove_greater_equal\b")
    ) or ""
    if not re.search(r"left\s*\.\s*1.*left_max\s*<=\s*right\s*\.\s*0", less_equal, re.DOTALL):
        found.append("dimension <= proof does not compare left maximum to right minimum")
    if not re.search(r"right\s*\.\s*1.*left\s*\.\s*0\s*>=\s*right_max", greater_equal, re.DOTALL):
        found.append("dimension >= proof does not compare actual minimum to lower maximum")

    scheme_source = sources["src/core/src/type_system/scheme.rs"]
    dynamic_product = extract_item_body(
        scheme_source, re.compile(r"\bfn\s+dynamic_matrix_product\b")
    ) or ""
    dynamic_product = re.sub(r"\s+", "", dynamic_product)
    for fragment in (
        "matrix(kind(0),dim(0),dim(1))",
        "matrix(kind(1),dim(2),dim(3))",
        "matrix(kind(2),dim(0),dim(3))",
        "DimensionCompatible(dim(1),dim(2))",
    ):
        if fragment not in dynamic_product:
            found.append(f"dynamic matrix product lost semantic closure: {fragment}")
    for function, fragments in (
        (
            "matrix_product",
            ("KindConstraint::Promotes",),
        ),
        (
            "dynamic_matrix_product",
            ("KindConstraint::Promotes",),
        ),
        (
            "matrix_dot",
            ("KindConstraint::Promotes",),
        ),
        (
            "dynamic_matrix_dot",
            (
                "DimensionCompatible(dim(0),dim(2))",
                "DimensionCompatible(dim(1),dim(3))",
            ),
        ),
        (
            "dynamic_matrix_solve",
            (
                "matrix(kind(0),dim(2),dim(3))",
                "DimensionCompatible(dim(0),dim(1))",
                "DimensionCompatible(dim(0),dim(2))",
            ),
        ),
    ):
        body = extract_item_body(scheme_source, re.compile(rf"\bfn\s+{function}\b")) or ""
        compact = re.sub(r"\s+", "", body)
        if function != "dynamic_matrix_solve" and compact.count(
            "BuiltinKindPredicate::Number"
        ) < 2:
            found.append(f"{function} does not constrain both elements to Number")
        for fragment in fragments:
            if fragment not in compact:
                found.append(f"{function} lost semantic closure: {fragment}")
    if "1..=32" in rust_code(scheme_source):
        found.append("variadic source schemes retain the retired 32-argument expansion")
    for operation, template in (
        ("matrix/horzcat", "HorizontalConcatenation"),
        ("matrix/vertcat", "VerticalConcatenation"),
        ("set/define", "SetDefinition"),
    ):
        if not re.search(
            rf'"{re.escape(operation)}"\s*=>\s*Some\s*\(\s*SourceSchemeTemplate::{template}',
            scheme_source,
        ):
            found.append(f"source arity template is missing {operation} -> {template}")
    source_templates = extract_item_body_raw(
        scheme_source, re.compile(r"\bfn\s+maintained_source_scheme_template\b")
    ) or ""
    for operation, mode in (
        ("table/join", "Inner"),
        ("table/left-outer-join", "LeftOuter"),
        ("table/right-outer-join", "RightOuter"),
        ("table/full-outer-join", "FullOuter"),
        ("table/left-semi-join", "LeftSemi"),
        ("table/left-anti-join", "LeftAnti"),
    ):
        if not re.search(
            rf'"{re.escape(operation)}"\s*=>\s*(?:\{{\s*)?Some\s*\(\s*'
            rf"SourceSchemeTemplate::TableJoin\s*\(\s*TableJoinMode::{mode}",
            source_templates,
        ):
            found.append(f"source table-join template is missing {operation} -> {mode}")
    instantiate_template = extract_item_body(
        scheme_source, re.compile(r"\bfn\s+instantiate_source_scheme_template\b")
    ) or ""
    if "BuiltinKindPredicate::Keyable" not in instantiate_template:
        found.append("set definition template does not enforce Keyable")
    if not re.search(
        r'"set/comprehension"\s*=>\s*set_comprehension_schemes\s*\(',
        scheme_source,
    ):
        found.append("set comprehension does not retain a distinct semantic scheme")

    conversion = rust_code(sources["src/core/src/type_system/conversion.rs"])
    for authority in ("plan_implicit_conversion", "plan_numeric_promotion", "plan_explicit_cast"):
        if not re.search(rf"\bpub\s+fn\s+{authority}\b", conversion):
            found.append(f"conversion authority {authority} is missing")
    permitted = extract_item_body(
        sources["src/core/src/type_system/conversion.rs"], re.compile(r"\bfn\s+permitted_conversion\b")
    ) or ""
    if "plan_implicit_conversion" not in permitted:
        found.append("permitted_conversion does not delegate to ConversionPlan authority")
    numeric_promotion = extract_item_body(
        sources["src/core/src/type_system/conversion.rs"],
        re.compile(r"\bfn\s+plan_numeric_promotion\b"),
    ) or ""
    if re.search(r"\bif\s+exact_type_equal\s*\(", numeric_promotion):
        found.append("numeric promotion admits arbitrary exact-equal kinds")
    conversion_execution = rust_code(sources["src/engine/src/intrinsics/kind_conversion.rs"])
    integer_target = extract_item_body(
        sources["src/core/src/type_system/conversion.rs"], re.compile(r"\bfn\s+integer_target\b")
    ) or ""
    if re.search(r"\bnumber_to_f64\b", integer_target):
        found.append("integer conversion funnels through f64")
    if "ConversionPlan" not in conversion_execution or "execute_conversion_plan" not in conversion_execution:
        found.append("production conversion execution does not consume ConversionPlan")
    resident_conversion = rust_code(sources["src/engine/src/resident/conversion.rs"])
    for marker in ("bind_kind_conversion", "plan_explicit_cast"):
        if marker not in resident_conversion:
            found.append(f"resident convert/kind execution is missing {marker}")
    if not re.search(r"execute_conversion_draft\s*\(\s*source\b", resident_conversion):
        found.append("resident convert/kind execution is missing the semantic conversion executor")

    frontend = sources["src/engine/src/source_semantics/frontend.rs"]
    found.extend(operator_failures(sources))

    specialization_messages = "\n".join(
        extract_item_body_raw(
            sources["src/core/src/function/specialization.rs"],
            re.compile(rf"\bimpl\s+MechErrorKind\s+for\s+{name}\b"),
        ) or ""
        for name in (
            "SpecializationRuntimeCatalogUnavailable",
            "SpecializationRuntimeFactoryUnavailable",
            "SpecializationRuntimeFactoryAmbiguous",
        )
    )
    if re.search(r"\b(?:representation|prefix|factory name|runtime factory)\b", specialization_messages, re.IGNORECASE):
        found.append("source-facing specialization diagnostics expose physical binding details")

    aggregate = sources["src/engine/src/intrinsics/aggregate.rs"]
    generator_descriptor = extract_item_body(
        aggregate, re.compile(r"\bstruct\s+ComprehensionGeneratorError\b"),
    ) or ""
    generator_error = extract_item_body(
        aggregate, re.compile(r"\bimpl\s+MechErrorKind\s+for\s+ComprehensionGeneratorError\b"),
    ) or ""
    expression_errors = rust_code(frontend + generator_descriptor + generator_error)
    if re.search(r"\b(?:FunctionValueRepresentation|FunctionRuntimeType|RuntimeFunctionSignature)\b", expression_errors):
        found.append("source-facing expression diagnostics expose physical binding types")
    if "semantic_name" not in generator_error:
        found.append("ComprehensionGeneratorError does not format a semantic type name")
    arms = extract_item_body_raw(
        sources["src/engine/src/draft16/call.rs"], re.compile(r"\bfn\s+match_arms\b"),
    ) or ""
    match_lowering = extract_item_body_raw(
        sources["src/engine/src/source_semantics/emission/invocation.rs"],
        re.compile(r"\bfn\s+match_result\b"),
    ) or ""
    guards = re.sub(r"\s+", "", rust_code(arms))
    lowered = re.sub(r"\s+", "", rust_code(match_lowering))
    if (
        not re.search(r"self\.expr\(guard,Some\(&Kind::Bool\),Destination::Operand\)(?:\.map_err\(.+?\))?\?;", guards)
        or "self.finish_receiver(guard,operand,Some(&Kind::Bool),Destination::Operand)" not in guards
        or '"source-semantics/non-boolean-operator-kind"' not in arms
        or not emits_boolean_guard(match_lowering)
    ):
        found.append("source match guard does not require the semantic Boolean schema")
    join = extract_item_body_raw(frontend, re.compile(r"\bfn\s+join_arm_result\b")) or ""
    selected = extract_item_body_raw(
        sources["src/engine/src/source_semantics/ordered_effects.rs"],
        re.compile(r"\bfn\s+guarded_case_values\b"),
    ) or ""
    checked = re.sub(r"\s+", "", rust_code(join))
    if (
        # Packed alternatives and the ordinary result each require their own checked join.
        "letselected=self.builder.guarded_case_values(inputs,patterns.into_iter().zip(alternatives.iter().map(|a|a.condition().is_some())),None," not in lowered
        or "self.builder.guarded_case_values(inputs,patterns.into_iter().zip(alternatives.iter().map(|arm|arm.condition().is_some())),declared.as_ref()," not in lowered
        or "self.join_arm_result(" not in rust_code(selected)
        or "letfinalize=|schema:&SchemaDraft|{schema.finalize_ref()" not in checked
        or "letcandidate=finalize(&schema)?;" not in checked
        or "*output=Some((schema,candidate))" not in checked
        or "if*identity==candidate||body.specialize_tail_recur_result(" not in checked
        or "selected_matrix_result::admits(expected,target)&&selected_matrix_result::admits(&schema,target)" not in checked
        or "self.reify_selected_result(&mutarm.body,selected,syntax)?" not in checked
        or "self.reify_selected_result(body,selected,syntax)?" not in checked
        or '"source-semantics/incompatible-match-result-kind"' not in join
    ):
        found.append("source match arms do not require one exact semantic result schema")

    catalog = sources["src/core/src/function/catalog.rs"]
    runtime_entry = extract_item_body(catalog, re.compile(r"\bstruct\s+RuntimeFunctionEntry\b")) or ""
    if re.search(r"\bKindScheme\b", runtime_entry):
        found.append("RuntimeFunctionEntry carries semantic KindScheme metadata")
    catalog_code = rust_code(catalog)
    named_signature = re.search(
        r"\bfn\s+insert_canonical_specializer\s*\([^)]*FunctionTypeDeclaration[^)]*\)",
        catalog_code,
        re.DOTALL,
    )
    insert_named = extract_item_body(catalog, re.compile(r"\bfn\s+insert_canonical_specializer\b")) or ""
    if named_signature is None or "SourceTypeAuthority::Schemes" not in insert_named:
        found.append("named source specializers do not require FunctionTypeDeclaration")
    insert_intrinsic = extract_item_body(catalog, re.compile(r"\bfn\s+insert_canonical_intrinsic_specializer\b")) or ""
    if "SourceTypeAuthority::SyntaxDirectedIntrinsic" not in insert_intrinsic:
        found.append("parser-only syntax-directed authority is not explicit")

    production: list[tuple[str, str]] = []
    for base in ("src", "machines"):
        for path in _rust_files(root, base):
            relative = path.relative_to(root).as_posix()
            if "tests" not in path.relative_to(root).parts:
                production.append((relative, strip_cfg_test_modules(path.read_text(encoding="utf-8"))))
    for relative, code in production:
        if re.search(r"\bscheme_from_signature\b", code):
            found.append(f"{relative}: runtime signature projection remains semantic authority")
        if re.search(r"\binfer_runtime_output_type\b", code):
            found.append(f"{relative}: runtime representation still infers semantic output")
    for relative in ("src/core/src/type_system/scheme.rs", "src/engine/src/efficacy/ekf/catalog.rs"):
        path = root / relative
        if path.is_file() and re.search(r"KindExpr\s*::\s*Wildcard", rust_code(path.read_text(encoding="utf-8"))):
            found.append(f"{relative}: named semantic declaration contains a wildcard")

    specialization = sources["src/core/src/function/specialization.rs"]
    for method in (
        "bind_runtime_factory", "bind_runtime_factory_derived_output",
        "bind_runtime_factory_existing_output",
    ):
        body = extract_item_body(specialization, re.compile(rf"\bfn\s+{method}\b"))
        if body is None:
            continue
        if not re.search(r"self\s*\.\s*resolved_output\s*\(", body):
            found.append(f"{method} can bind without an existing ResolvedCall output")
        allocation = body.find("default_for_representation")
        selection = body.find("candidates")
        if allocation >= 0 and (selection < 0 or allocation < selection):
            found.append(f"{method} uses output allocation as overload probing")

    resolver = extract_item_body(
        sources["src/engine/src/function/resolver.rs"], re.compile(r"\bfn\s+specialize_operation_named_with\b")
    ) or sources["src/engine/src/function/resolver.rs"]
    schemes = resolver.find("SourceTypeAuthority::Schemes")
    semantic = resolver.find("resolve_declared_call", schemes)
    physical = resolver.find("specialize_invocation", schemes)
    if semantic < 0 or physical < 0 or semantic > physical:
        found.append("source resolver does not resolve semantics before physical specialization")
    if "validate_resolved_output" not in resolver:
        found.append("source resolver does not close and validate physical output")

    wire_pattern = re.compile(r"\b(?:" + "|".join(TYPE_SYSTEM_WIRE_NAMES) + r")\b")
    for relative in WIRE_ROOTS:
        for path in _rust_files(root, relative):
            code = rust_code(path.read_text(encoding="utf-8"))
            match = wire_pattern.search(code)
            if match:
                found.append(f"{path.relative_to(root).as_posix()}: type-system metadata leaks into a preserved wire surface: {match.group()}")

    return found


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args()
    found = failures(args.root)
    if not found:
        print("type-system architecture contract passed")
        return 0
    print("type-system architecture contract failed:", file=sys.stderr)
    for failure in found:
        print(f"  {failure}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
