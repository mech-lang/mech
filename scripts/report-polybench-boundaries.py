#!/usr/bin/env python3
"""Report measured Mech/C ratios and parity wins for one frozen integration."""
import argparse
from collections import defaultdict
import hashlib
import json
import math
from pathlib import Path
from statistics import geometric_mean, median


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path):
    return json.loads(path.read_text())


def ratios(record):
    if record is None:
        return ["—", "—", "—"]
    return [f"{record['previous_ratio']:.3f}×", f"{record['new_ratio']:.3f}×",
            f"{record['speedup_percent']:+.2f}%"]


def rows(folder, stage, plan_hash):
    stats = read(folder / "result.json")
    names = stage["scope"]
    population = stage["population"]
    if (stats["plan_sha256"] != plan_hash or stats["coverage"] != len(names)
            or stats["population"] != len(population) or stats["observations"] != 72 * len(names)):
        raise ValueError(f"{folder}: incomplete stage or different plan")
    complete = len(names) == len(population)
    if ("aggregate" in stats) != complete:
        raise ValueError(f"{folder}: invalid partition aggregate coverage")
    if not names:
        return stats, {}
    raw = folder / "observations.jsonl"
    if digest(raw) != stats["observations_sha256"]:
        raise ValueError(f"{folder}: observations changed")
    samples = {n: defaultdict(dict) for n in names}
    for line in raw.read_text().splitlines():
        item = json.loads(line)
        blocks = samples[item["case"]][item["actor"]]
        if item["block"] in blocks:
            raise ValueError("duplicate observation")
        blocks[item["block"]] = item["seconds"]
    programs = {}
    for name, arm in samples.items():
        if set(arm) != set("ABC") or any(set(values) != set(range(24)) for values in arm.values()):
            raise ValueError(f"{name}: unbalanced observations")
        a, b, c = (median(arm[key].values()) for key in "ABC")
        programs[name] = dict(previous_ratio=a/c, new_ratio=b/c, speedup_percent=100*(a/b-1))
    if complete:
        for key in ("previous_ratio", "new_ratio"):
            observed = geometric_mean(row[key] for row in programs.values())
            if not math.isclose(observed, stats["aggregate"][key], rel_tol=1e-12):
                raise ValueError(f"{folder}: aggregate mismatch")
    return stats, programs


def parity_table(individual):
    yield "## Programs faster than C"
    yield ""
    yield ("The headline count uses complete end-to-end calls. At each boundary a win "
           "means the unrounded median Mech/C ratio is strictly below 1.0. Each "
           "program counts once. The previous compiler was timed in this same run.")
    yield ""
    yield "| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |"
    yield "|---|---|---:|---:|---|"
    for lane, label in (("whole", "Complete call"), ("entry", "Compiled entry")):
        for group, lanes in individual.items():
            scores = lanes[lane]
            previous = sum(r["previous_ratio"] < 1.0 for r in scores.values())
            current = sorted(((r["new_ratio"], n) for n, r in scores.items() if r["new_ratio"] < 1.0), reverse=True)
            names = ", ".join(f"{n} ({ratio:.3f}×)" if f"{ratio:.3f}" != "1.000" else f"{n} (<1.000×)"
                              for ratio, n in current) or "None"
            yield f"| {label} | {group.capitalize()} | {previous}/{len(scores)} | {len(current)}/{len(scores)} | {names} |"


def markdown(folder):
    plan = read(folder / "plan.json")
    plan_hash = digest(folder / "plan.json")
    holdout, holdout_hash = plan, plan_hash
    if "holdout-whole" not in plan["stages"]:
        holdout = read(folder / "freeze.json")
        holdout_hash = digest(folder / "freeze.json")
        if holdout["parent_plan"]["sha256"] != plan_hash:
            raise ValueError("Holdout freeze belongs to a different optimization plan")

    def measured(group, lane):
        stage = group + "-" + lane
        owner, fingerprint = (holdout, holdout_hash) if group == "holdout" else (plan, plan_hash)
        definition = owner["stages"][stage]
        if lane != "direct" and set(definition["scope"]) != set(definition["population"]):
            raise ValueError(f"{stage} has incomplete primary coverage")
        return rows(folder / stage, definition, fingerprint)

    yield "# Complete-call and compiled-entry timings"
    yield ""
    yield f"Compiler commit `{plan['commit']}`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary."
    yield ""
    yield "| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |"
    yield "|---|---|---:|---:|---:|---:|---:|"
    individual = {}
    for group in ("optimization", "holdout"):
        individual[group] = {}
        for lane, label in (("whole", "Complete call"), ("entry", "Compiled entry")):
            stat, programs = measured(group, lane)
            individual[group][lane] = programs
            agg = stat.get("aggregate")
            interval = "—"
            if agg:
                low, high = agg["speedup_interval95"]
                interval = f"{100*(low-1):+.2f}% to {100*(high-1):+.2f}%"
            yield "| " + " | ".join([group.capitalize(), label, f"{stat['coverage']}/{stat['population']}",
                                     *ratios(agg), interval]) + " |"
    yield ""
    yield "Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators."
    yield ""
    yield from parity_table(individual)
    for group, lanes in individual.items():
        yield ""
        yield "## " + group.capitalize()
        yield ""
        yield "| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |"
        yield "|---|---:|---:|---:|---:|---:|---:|"
        for name in sorted(lanes["whole"], key=lambda n:-lanes["whole"][n]["new_ratio"]):
            yield "| " + " | ".join([name, *ratios(lanes["whole"][name]), *ratios(lanes["entry"][name])]) + " |"
    yield ""
    yield plan["boundaries"]["whole"]
    yield ""
    yield plan["boundaries"]["entry"]
    yield ""
    yield "## Direct-output measurements"
    yield ""
    yield plan["boundaries"]["direct"]
    yield ""
    yield "| Program | Previous Mech/C | Current Mech/C | Speedup |"
    yield "|---|---:|---:|---:|"
    for group in ("optimization", "holdout"):
        _, programs = measured(group, "direct")
        for name in sorted(programs, key=lambda n:-programs[n]["new_ratio"]):
            yield "| " + " | ".join([name, *ratios(programs[name])]) + " |"


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("campaign", type=Path)
    print("\n".join(markdown(p.parse_args().campaign)))
