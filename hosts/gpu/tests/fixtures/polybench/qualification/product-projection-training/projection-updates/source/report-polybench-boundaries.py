#!/usr/bin/env python3
"""Print the complete-call and direct-kernel results of one frozen integration."""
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


def markdown(folder):
    plan = read(folder / "plan.json")
    plan_hash = digest(folder / "plan.json")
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
            stage = group + "-" + lane
            stat, programs = rows(folder/stage, plan["stages"][stage], plan_hash)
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
        stage = group + "-direct"
        _, programs = rows(folder/stage, plan["stages"][stage], plan_hash)
        for name in sorted(programs, key=lambda n:-programs[n]["new_ratio"]):
            yield "| " + " | ".join([name, *ratios(programs[name])]) + " |"


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("campaign", type=Path)
    print("\n".join(markdown(p.parse_args().campaign)))
