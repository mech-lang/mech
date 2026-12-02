"""Matched component campaigns, with the original typed-F64 analysis preserved."""
import hashlib
import itertools
import json
import math
from pathlib import Path
import random
import re
import statistics
import struct

CAMPAIGN_ID = "r158-typed-f64-residence-component-v1"
ACTORS = ("A", "B", "C")
PAIRS = (("A", "B"), ("B", "C"), ("A", "C"))


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def schedule(cases):
    """Every case gets all six permutations in each of three fixed epochs."""
    if len(cases) != 15 or len(set(cases)) != 15:
        raise ValueError("the campaign requires the fixed fifteen optimization cases")
    orders = list(itertools.permutations(ACTORS))
    rows = []
    for epoch in range(3):
        for block in range(6):
            start = (epoch * 6 + block) % len(cases)
            for case in cases[start:] + cases[:start]:
                case_index = cases.index(case)
                order = orders[(block + case_index + epoch) % 6]
                for actor in order:
                    rows.append({"sequence": len(rows), "case": case,
                                 "epoch": epoch, "block": block, "actor": actor})
    return rows


def geomean(values):
    values = list(values)
    if not values or any(not math.isfinite(x) or x <= 0 for x in values):
        raise ValueError("geometric means require finite positive observations")
    return math.exp(statistics.mean(math.log(x) for x in values))


def percentile(values, p):
    ordered = sorted(values)
    position = (len(ordered) - 1) * p
    lo, hi = math.floor(position), math.ceil(position)
    return ordered[lo] + (ordered[hi] - ordered[lo]) * (position - lo)


def samples(plan, observations):
    cases = plan["cases"]
    expected = schedule(cases)
    if plan["campaign_id"] != CAMPAIGN_ID or plan["schedule"] != expected:
        raise ValueError("unrecognized component campaign or changed schedule")
    if len(observations) != 810:
        raise ValueError("component campaign must contain exactly 810 observations")
    affected, unaffected = plan["domain"]["affected"], plan["domain"]["unaffected"]
    if (not affected or len(set(affected + unaffected)) != 15
            or set(affected) & set(unaffected) or set(affected + unaffected) != set(cases)):
        raise ValueError("affected domain must be frozen and partition optimization15")
    result = {case: {actor: [] for actor in ACTORS} for case in cases}
    for scheduled, row in zip(expected, observations):
        if any(row.get(key) != value for key, value in scheduled.items()):
            raise ValueError("missing, duplicate or reordered observation")
        value = row.get("seconds")
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value) or value <= 0:
            raise ValueError("nonpositive or nonfinite component observation")
        result[row["case"]][row["actor"]].append(value)
    if any(len(values) != 18 for actors in result.values() for values in actors.values()):
        raise ValueError("each actor and case requires eighteen observations")
    return result


def analyze(plan, observations):
    data = samples(plan, observations)
    settings = plan["uncertainty"]
    if (settings["method"] != "paired-block-percentile-bootstrap-of-geomean-of-median-ratios"
            or settings["confidence"] != 0.95 or settings["replicates"] <= 0):
        raise ValueError("unsupported paired-block statistic")
    groups = {"D": plan["domain"]["affected"], "N": plan["domain"]["unaffected"], "all15": plan["cases"]}
    groups = {key: value for key, value in groups.items() if value}
    medians = {case: {actor: statistics.median(values) for actor, values in actors.items()}
               for case, actors in data.items()}
    def scores(current):
        return {(group, left + "/" + right): geomean(current[case][left] / current[case][right] for case in cases)
                for group, cases in groups.items() for left, right in PAIRS}
    point = scores(medians)
    draws = {key: [] for key in point}
    rng = random.Random(settings["seed"])
    for _ in range(settings["replicates"]):
        # One common draw across cases, preserving each complete A/B/C triple.
        indices = [epoch * 6 + rng.randrange(6) for epoch in range(3) for _ in range(6)]
        current = {case: {actor: statistics.median(values[index] for index in indices)
                          for actor, values in actors.items()} for case, actors in data.items()}
        for key, value in scores(current).items():
            draws[key].append(value)
    results = {group: {pair: {"ratio": point[group, pair],
                             "interval95": [percentile(draws[group, pair], 0.025),
                                            percentile(draws[group, pair], 0.975)]}
                       for pair in ("A/B", "B/C", "A/C")} for group in groups}
    lower, upper = results["D"]["B/C"]["interval95"]
    classification = ("supported_component_improvement" if lower > 1 else
                      "supported_component_regression" if upper < 1 else "inconclusive")
    retained = classification == "supported_component_improvement"
    selected = retained and results["all15"]["A/C"]["ratio"] > 1
    return {"schema": "mech.polybench.component-statistics.v1", "campaign_id": CAMPAIGN_ID,
            "performance_observations": 810, "holdout_observations": 0,
            "uncertainty": settings, "groups": results,
            "individual": {case: {"median_seconds": actors,
                                   "ratios": {left + "/" + right: actors[left] / actors[right] for left, right in PAIRS}}
                           for case, actors in medians.items()},
            "classification": classification, "component_retained": retained,
            "selected_for_formal": selected,
            "integration": ("selected_for_independent_confirmation" if selected else
                            "retained_integration_blocked" if retained else "unpromoted"),
            "production_promoted": False}


def verify_selection(receipt_path, compiler_fingerprint, driver_sha256, incumbent_sha256, fixture):
    """Recompute the single-use component receipt at a production formal freeze."""
    path = Path(receipt_path)
    receipt = json.loads(path.read_text())
    if (receipt.get("schema") != "mech.polybench.component-selection.v1"
            or receipt.get("campaign_id") != CAMPAIGN_ID
            or receipt.get("selected_for_formal") is not True
            or receipt.get("compiler_fingerprint") != compiler_fingerprint
            or receipt.get("driver_sha256") != driver_sha256):
        raise ValueError("component receipt does not select this exact compiler")
    pinned = receipt["pinned_files"]
    for row in pinned.values():
        if digest(row["path"]) != row["sha256"]:
            raise ValueError("component evidence changed: " + row["path"])
    plan = json.loads(Path(pinned["plan"]["path"]).read_text())
    campaign = json.loads(Path(pinned["campaign"]["path"]).read_text())
    qualification = json.loads(Path(pinned["qualification"]["path"]).read_text())
    policy = json.loads(Path(fixture, "component-retention-policy-v1.json").read_text())
    if plan["uncertainty"] != policy["uncertainty"]:
        raise ValueError("component uncertainty differs from adopted policy")
    required = ["passed", "source_unchanged", "baseline_native_parity", "affected_domain_certified",
                "default_explicit_typed_equivalence", "full_recurrence_physical_gate", "maintained_qualification_passed"]
    if any(qualification.get(key) is not True for key in required):
        raise ValueError("component qualification is incomplete")
    for key, current in (("statistics", Path(__file__)),
                         ("component_policy", Path(fixture, "component-retention-policy-v1.json")),
                         ("target_policy", Path(fixture, "optimization-target-policy-v10.json"))):
        if pinned[key]["sha256"] != digest(current):
            raise ValueError("component campaign used different analysis/policy")
    if (plan["actors"]["B"]["setting"] != "0" or plan["actors"]["C"]["setting"] is not None
            or plan["compiler_fingerprint"] != compiler_fingerprint
            or plan["domain"] != qualification["domain"]):
        raise ValueError("component modes or affected domain changed")
    if (plan["actors"]["A"]["driver_sha256"] != incumbent_sha256
            or plan["actors"]["B"]["driver_sha256"] != driver_sha256
            or plan["actors"]["C"]["driver_sha256"] != driver_sha256
            or qualification.get("passed") is not True
            or qualification["compiler_fingerprint"] != compiler_fingerprint
            or qualification["driver_sha256"] != driver_sha256
            or not campaign.get("complete")):
        raise ValueError("component host identities or qualification do not match")
    # Audit actual retained process output; do not trust a reported statistic alone.
    cases = {case["name"]: case for case in json.loads(Path(fixture, "cases.json").read_text())["cases"]}
    optimization = json.loads(Path(fixture, "optimization-protocol.json").read_text())["optimization"]
    if plan["cases"] != optimization:
        raise ValueError("component cases differ from optimization15")
    for row in campaign["observations"]:
        if digest(row["stdout_path"]) != row["stdout_sha256"] or digest(row["stderr_path"]) != row["stderr_sha256"]:
            raise ValueError("component raw process output changed")
        raw = json.loads(Path(row["stdout_path"]).read_text().strip().splitlines()[-1])
        expected = cases[row["case"]]["expected"]
        if (row["exit_code"] != 0 or raw.get("status") != "ok"
                or raw["samples_seconds"] != [row["seconds"]]
                or raw["report"] != row["execution_report"]
                or row["execution_report"] != qualification["execution_reports"][row["case"]]
                or len(raw["values"]) != len(expected)
                or any(not math.isfinite(x) or not math.isclose(x, y, rel_tol=1e-10, abs_tol=1e-9)
                       for x, y in zip(raw["values"], expected))):
            raise ValueError("component output/report validation failed")
    result = analyze(plan, campaign["observations"])
    if result != receipt["statistics"] or not result["selected_for_formal"]:
        raise ValueError("component retention/integration statistic does not select formal")
    history = json.loads(Path(fixture, "performance-history.json").read_text())
    if any(entry["candidate"].get("component_selection", {}).get("campaign_id") == CAMPAIGN_ID
           for entry in history["entries"]):
        raise ValueError("component campaign already supplied a formal confirmation")
    return {"campaign_id": CAMPAIGN_ID,
            "qualified_source_evidence": {key: qualification[key] for key in (
                "source_base_commit", "source_patch_repository_path", "source_patch_sha256", "source_manifest")
                if key in qualification},
            "receipt_sha256": digest(path),
            "receipt_path": str(path.resolve()), "statistics": result,
            "statistics_module_sha256": digest(__file__),
            "component_policy_sha256": digest(Path(fixture, "component-retention-policy-v1.json")),
            "target_policy_sha256": digest(Path(fixture, "optimization-target-policy-v10.json"))}


PLAN_V2 = "mech.polybench.component-campaign-plan.v2"
QUALIFICATION_V2 = "mech.polybench.component-qualification.v2"
CAMPAIGN_V2 = "mech.polybench.component-campaign.v2"
RESULT_V2 = "mech.polybench.component-result.v2"
POLICY_V2 = "component-retention-policy-v2.json"
TARGET_V2 = "optimization-target-policy-v11.json"
EPOCHS_V2 = 4
BLOCKS_PER_EPOCH = 6


def read(path):
    return json.loads(Path(path).read_text())


def valid_id(value):
    return isinstance(value, str) and re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", value)


def valid_hash(value):
    return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value)


def v2_schedule(cases, roles):
    """Balance actor order within each case and rotate cases across blocks."""
    orders = list(itertools.permutations(roles))
    rows = []
    for epoch in range(EPOCHS_V2):
        for block in range(BLOCKS_PER_EPOCH):
            start = (epoch * BLOCKS_PER_EPOCH + block) % len(cases)
            for offset in range(len(cases)):
                index = (start + offset) % len(cases)
                for actor in orders[(block + index + epoch) % len(orders)]:
                    rows.append({"sequence": len(rows), "case": cases[index],
                                 "epoch": epoch, "block": block, "actor": actor})
    return rows


def plan_cases(plan, optimization):
    domain = plan["domain"]
    affected, controls = domain["affected"], domain["controls"]
    if (not isinstance(affected, list) or not affected or len(set(affected)) != len(affected)
            or not isinstance(controls, dict) or set(affected) & controls.keys()
            or not set(affected + list(controls)) <= set(optimization)
            or not all(isinstance(why, str) and why.strip() for why in controls.values())):
        raise ValueError("component case scope must be a source-derived subset of optimization15")
    if plan["stage"] == "integration":
        return optimization
    return [case for case in optimization if case in affected or case in controls]


def qualification_fields(qualification):
    keys = ("campaign_id", "component_id", "stage", "foundation", "domain", "implementations",
            "mechanism", "shared_runtime", "selector", "actors", "local_results")
    if (qualification["schema"] != QUALIFICATION_V2
            or any(qualification.get(key) is not True for key in (
                "passed", "source_unchanged", "exact_semantics_and_resources", "mechanism_observed"))
            or not isinstance(qualification.get("evidence"), dict) or not qualification["evidence"]):
        raise ValueError("component qualification or its evidence is incomplete")
    return {key: qualification[key] for key in keys}


def validate_v2_plan(plan, optimization, policy):
    if (plan["schema"] != PLAN_V2 or not valid_id(plan["campaign_id"])
            or plan["campaign_id"] == CAMPAIGN_ID or not valid_id(plan["component_id"])
            or plan["stage"] not in ("local", "integration")):
        raise ValueError("invalid component manifest identity or stage")
    if (policy["schema"] != "mech.polybench.component-retention-policy.v2"
            or policy["epochs"] != EPOCHS_V2 or policy["blocks_per_epoch"] != BLOCKS_PER_EPOCH
            or plan["uncertainty"] != policy["uncertainty"]):
        raise ValueError("component manifest differs from the adopted sampling policy")
    local = plan["stage"] == "local"
    roles = ACTORS if local else ("A", "C")
    if set(plan["actors"]) != set(roles):
        raise ValueError("incorrect component actor roles")
    actors = plan["actors"]
    for role, actor in actors.items():
        if (not valid_hash(actor["driver_sha256"]) or not valid_hash(actor["compiler_fingerprint"])
                or not re.fullmatch(r"[0-9a-f]{40,64}", actor["source_commit"])
                or not actor["driver"] or not isinstance(actor["runtime_libraries"], dict)
                or (role == "A" and actor["setting"] is not None)):
            raise ValueError("incomplete component actor identity")
    selector = plan["selector"]
    if local:
        b, c = actors["B"], actors["C"]
        identity_fields = ("driver", "driver_sha256", "compiler_fingerprint",
                           "source_commit", "runtime_libraries", "external_runtime_files")
        if (selector["stage"] not in ("compile", "runtime")
                or not re.fullmatch(r"MECH_[A-Z0-9_]+", selector["variable"])
                or b["setting"] == c["setting"]
                or not all(value is None or isinstance(value, str) for value in (b["setting"], c["setting"]))
                or any(b.get(key) != c.get(key) for key in identity_fields)
                or plan["local_results"]):
            raise ValueError("local modes must share one exact compiler and differ only by the frozen selector")
    elif selector is not None or actors["C"]["setting"] is not None or not plan["local_results"]:
        raise ValueError("integration requires the ordinary assembled driver and retained local results")
    description = [plan["mechanism"], *plan["shared_runtime"],
                   *(plan["domain"][key] for key in ("source_proof", "types", "geometry", "effects")),
                   *(plan["implementations"][key] for key in ("disabled", "enabled"))]
    if not all(isinstance(value, str) and value.strip() for value in description):
        raise ValueError("component source proof and implementation choices must be explicit")
    cases = plan_cases(plan, optimization)
    expected = v2_schedule(cases, roles)
    if (plan["cases"] != cases or plan["schedule"] != expected
            or plan["observation_counts"] != {"optimization": len(expected), "holdout": 0}):
        raise ValueError("component schedule or counts differ from the frozen scope")
    for case in cases:
        evidence = plan["case_evidence"][case]
        if set(evidence) != set(roles) or any(
                not valid_hash(row["values_sha256"]) or not row["report"]
                for row in evidence.values()):
            raise ValueError("missing qualified output or accounting for component case")
    if set(plan["case_evidence"]) != set(cases):
        raise ValueError("qualification coverage differs from the frozen case scope")


def v2_samples(plan, observations):
    roles = ACTORS if plan["stage"] == "local" else ("A", "C")
    expected = v2_schedule(plan["cases"], roles)
    if plan["schedule"] != expected or len(observations) != len(expected):
        raise ValueError("incomplete or changed component schedule")
    data = {case: {actor: [] for actor in roles} for case in plan["cases"]}
    for cell, row in zip(expected, observations):
        if any(row.get(key) != value for key, value in cell.items()):
            raise ValueError("missing, duplicate or reordered component observation")
        value = row.get("seconds")
        if type(value) not in (float, int) or not math.isfinite(value) or value <= 0:
            raise ValueError("nonpositive or nonfinite component observation")
        data[row["case"]][row["actor"]].append(value)
    return data


def effect_class(info):
    lower, upper = info["interval95"]
    return "supported_improvement" if lower > 1 else "supported_regression" if upper < 1 else "inconclusive"


def analyze_v2(plan, observations):
    data = v2_samples(plan, observations)
    settings = plan["uncertainty"]
    local = plan["stage"] == "local"
    pairs = PAIRS if local else (("A", "C"),)
    case_groups = {("case", name): [name] for name in plan["cases"]}
    group_cases = {"affected": plan["domain"]["affected"], "controls": list(plan["domain"]["controls"])}
    if local:
        group_cases["measured_cases"] = plan["cases"]
    else:
        group_cases["all15"] = plan["cases"]
    case_groups.update({("group", key): value for key, value in group_cases.items() if value})
    medians = {case: {role: statistics.median(values) for role, values in roles.items()}
               for case, roles in data.items()}

    def scores(current):
        ratios = {(name, left, right): current[name][left] / current[name][right]
                  for name in data for left, right in pairs}
        return {(scope, key, left + "/" + right): geomean(ratios[name, left, right] for name in cases)
                for (scope, key), cases in case_groups.items() for left, right in pairs}

    point = scores(medians)
    draws = {key: [] for key in point}
    rng = random.Random(settings["seed"])
    for _ in range(settings["replicates"]):
        # Preserve the actor pairing, the fixed case weights and the epoch budget.
        indices = [epoch * BLOCKS_PER_EPOCH + rng.randrange(BLOCKS_PER_EPOCH)
                   for epoch in range(EPOCHS_V2) for _ in range(BLOCKS_PER_EPOCH)]
        current = {case: {actor: statistics.median(values[index] for index in indices)
                          for actor, values in roles.items()} for case, roles in data.items()}
        for key, value in scores(current).items():
            draws[key].append(value)
    effects = {}
    for (scope, key, pair), ratio in point.items():
        samples = draws[scope, key, pair]
        info = {"ratio": ratio, "interval95": [percentile(samples, 0.025), percentile(samples, 0.975)]}
        effects.setdefault(scope, {}).setdefault(key, {})[pair] = {
            **info, "classification": effect_class(info)}
    group = effects["group"]
    if local:
        benefit = group["affected"]["B/C"]["classification"]
        host_loss = any(row["A/B"]["classification"] == "supported_regression"
                        for row in list(group.values()) + list(effects["case"].values()))
        net_loss = group["affected"]["A/C"]["classification"] == "supported_regression"
        status = ("integration_limited" if benefit == "supported_improvement" and (host_loss or net_loss)
                  else "rework_before_integration" if benefit == "supported_regression"
                  else "awaiting_integrated_screen")
        disposition = {"supported_improvement": "retain_supported_component",
                       "supported_regression": "rework_component",
                       "inconclusive": "retain_qualified_timing_unresolved"}[benefit]
        selected = False
    else:
        benefit = None
        selected = group["all15"]["A/C"]["classification"] == "supported_improvement"
        status = ("selected_for_independent_confirmation" if selected else
                  group["all15"]["A/C"]["classification"])
        disposition = "advance_assembly" if selected else "retain_components_review_assembly"
    return {"schema": "mech.polybench.component-statistics.v2", "campaign_id": plan["campaign_id"],
            "component_id": plan["component_id"], "stage": plan["stage"],
            "performance_observations": len(observations), "holdout_observations": 0,
            "uncertainty": settings, "groups": group,
            "individual": {name: {"median_seconds": medians[name], "effects": paired}
                           for name, paired in effects["case"].items()},
            "qualification": "passed", "local_timing": benefit, "integration": status,
            "disposition": disposition, "selected_for_formal": selected, "production_promoted": False}


def values_hash(values):
    return hashlib.sha256(struct.pack(f">{len(values)}d", *values)).hexdigest()


def audit_v2_row(plan, row, raw, expected):
    """Validate process output as well as timing and each actor's qualified counter report."""
    case, role = row["case"], row["actor"]
    actor = plan["actors"][role]
    qualified = plan["case_evidence"][case][role]
    values = raw["values"]
    if (row["exit_code"] != 0 or raw.get("status") != "ok"
            or row["driver_sha256"] != actor["driver_sha256"] or row["setting"] != actor["setting"]
            or raw["samples_seconds"] != [row["seconds"]] or raw["report"] != row["execution_report"]
            or raw["report"] != qualified["report"]
            or len(values) != len(expected) or any(
                type(x) not in (float, int) or not math.isfinite(x)
                or not math.isclose(x, y, rel_tol=1e-10, abs_tol=1e-9)
                for x, y in zip(values, expected))
            or values_hash(values) != qualified["values_sha256"]):
        raise ValueError("component output, actor identity or source accounting differs from qualification")
