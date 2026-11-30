"""One preregistered component campaign; no production promotion decisions here."""
import hashlib
import itertools
import json
import math
from pathlib import Path
import random
import statistics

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
