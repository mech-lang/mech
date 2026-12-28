#!/usr/bin/env python3
"""Report per-case parity margins for a frozen all-program comparison."""

import argparse
from collections import defaultdict
from hashlib import sha256
from io import BytesIO
import json
import math
from pathlib import Path
from random import Random
from statistics import geometric_mean, median
import tarfile


DRAWS = 10_000
BLOCKS = 24
EPOCH = 6


def read_sweeps(read, sweep_refs):
    samples = defaultdict(lambda: defaultdict(list))
    actors = None
    coverage = None
    for sweep, expected_hash in sweep_refs:
        raw_plan = read(f"{sweep}/plan.json")
        plan_hash = sha256(raw_plan).hexdigest()
        if expected_hash is not None and plan_hash != expected_hash:
            raise ValueError(f"Changed timing plan in {sweep}")
        plan = json.loads(raw_plan)
        if actors is None:
            actors = plan["actors"]
            coverage = {key: set(stage["scope"]) for key, stage in plan["stages"].items()}
        if (plan["actors"] != actors
            or {key: set(stage["scope"]) for key, stage in plan["stages"].items()} != coverage):
            raise ValueError("Measured workers or scope changed between sweeps")
        for boundary, stage in plan["stages"].items():
            scope = set(stage["scope"])
            if len(scope) != 30 or scope != set(stage["population"]):
                raise ValueError("Parity requires measurements for all 30 programs")
            lane = f"{sweep}/{boundary}"
            receipt = json.loads(read(f"{lane}/result.json"))
            raw = read(f"{lane}/observations.jsonl")
            if (receipt["plan_sha256"] != plan_hash
                or receipt["observations_sha256"] != sha256(raw).hexdigest()
                or receipt["observations"] != 3 * BLOCKS * len(scope)):
                raise ValueError(f"Incomplete or changed observations in {lane}")
            matched = {name: {role: [] for role in "ABC"} for name in scope}
            schedule = (
                (row["block"], name, role) for row in stage["schedule"]
                for name in row["cases"] for role in row["order"]
            )
            for line, expected in zip(raw.splitlines(), schedule, strict=True):
                row = json.loads(line)
                block, name, role = expected
                seconds = row["seconds"]
                if ((row["block"], row["case"], row["actor"]) != expected
                    or row["binary_sha256"] != actors[boundary][name][role]["sha256"]
                    or not math.isfinite(seconds) or seconds <= 0):
                    raise ValueError(f"Invalid timing for {name}, block {block}, arm {role}")
                matched[name][role].append(seconds)
            for name, by_role in matched.items():
                if any(len(times) != BLOCKS for times in by_role.values()):
                    raise ValueError(f"Incomplete matched blocks for {name}")
                samples[boundary][name].append(tuple(by_role[role] for role in "ABC"))
    return samples


def read_campaign(folder):
    campaign = json.loads((folder / "campaign.json").read_bytes())
    if campaign["blocks_per_sweep"] != BLOCKS or len(campaign["sweeps"]) < 2:
        raise ValueError("Expected multiple sweeps of 24 matched blocks")
    sweeps = [
        (f"sweep-{number:02}", ref["sha256"])
        for number, ref in enumerate(campaign["sweeps"], 1)
    ]
    return read_sweeps(lambda name: (folder / name).read_bytes(), sweeps)


def read_archive(folder, study):
    files = json.loads((folder / "files.json").read_bytes())
    archive_name = "timing-receipts.tar.gz"
    manifest_name = "experiments.json"
    payloads = [(folder / name).read_bytes() for name in (archive_name, manifest_name)]
    for name, payload in zip((archive_name, manifest_name), payloads):
        if sha256(payload).hexdigest() != files[name]:
            raise ValueError(f"Digest mismatch for {name}")
    archived, raw_manifest = payloads
    count = json.loads(raw_manifest)["studies"][study]["sweeps"]
    if count < 2:
        raise ValueError("Expected multiple sweeps")
    sweeps = [(f"{study}/sweep-{number:02}", None) for number in range(1, count + 1)]
    with tarfile.open(fileobj=BytesIO(archived)) as bundle:
        return read_sweeps(lambda name: bundle.extractfile(name).read(), sweeps)


def resamples(sweeps):
    rng = Random(78_124_731)
    for _ in range(DRAWS):
        draw = []
        for _ in range(sweeps):
            sweep = rng.randrange(sweeps)
            counts = [0] * BLOCKS
            for start in range(0, BLOCKS, EPOCH):
                for _ in range(EPOCH):
                    counts[start + rng.randrange(EPOCH)] += 1
            draw.append((sweep, counts))
        yield draw


def weighted_median(ordered, counts):
    seen = 0
    first = None
    for value, index in ordered:
        next_seen = seen + counts[index]
        if seen < BLOCKS // 2 <= next_seen:
            first = value
        if next_seen > BLOCKS // 2:
            return (first + value) / 2
        seen = next_seen
    raise ValueError("Incomplete bootstrap sample")


def percentile_interval(draws):
    ordered = sorted(draws)
    return [ordered[250], ordered[9749]]


def summarize(sweeps, draws):
    measured = [tuple(map(median, arms)) for arms in sweeps]
    ranked = [
        [sorted(zip(times, range(BLOCKS))) for times in arms]
        for arms in sweeps
    ]
    samples = ([], [], [])
    for draw in draws:
        prior_log = 0.0
        current_log = 0.0
        for sweep, counts in draw:
            a, b, c = (weighted_median(arm, counts) for arm in ranked[sweep])
            prior_log += math.log(a / c)
            current_log += math.log(b / c)
        values = (prior_log, current_log, prior_log - current_log)
        for distribution, value in zip(samples, values):
            distribution.append(math.exp(value / len(draw)))
    return {
        "previous": geometric_mean(a / c for a, _, c in measured),
        "current": geometric_mean(b / c for _, b, c in measured),
        "speedup": geometric_mean(a / b for a, b, _ in measured),
        **{
            key + "_interval": percentile_interval(distribution)
            for key, distribution in zip(("previous", "current", "speedup"), samples)
        },
    }


def report(samples):
    result = {}
    for boundary, cases in samples.items():
        has_sweeps = {len(sweeps) for sweeps in cases.values()}
        if len(has_sweeps) != 1 or len(cases) != 30:
            raise ValueError(f"Expected a common set of sweeps for each case at {boundary}")
        draw_plan = list(resamples(has_sweeps.pop()))
        benchmarks = {name: summarize(sweeps, draw_plan) for name, sweeps in cases.items()}
        result[boundary] = {
            "confirmed_below_c": sum(row["current_interval"][1] < 1 for row in benchmarks.values()),
            "previous_geomean": geometric_mean(row["previous"] for row in benchmarks.values()),
            "current_geomean": geometric_mean(row["current"] for row in benchmarks.values()),
            "benchmarks": benchmarks,
        }
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("campaign", type=Path)
    parser.add_argument("--study", help="Study name in a published timing archive")
    args = parser.parse_args()
    samples = read_archive(args.campaign, args.study) if args.study else read_campaign(args.campaign)
    print(json.dumps(report(samples), indent=2, allow_nan=False))
