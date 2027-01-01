"""Prospective fixed-budget matched controls; contains no benchmark execution."""
import hashlib
import json
import math
import random
import statistics


METHOD = "paired-block-percentile-bootstrap-of-geomean-of-median-ratios"


def actor_order(actors, block, case_index=0):
    if len(actors) == 4:
        # Williams design: each actor occupies every position and each ordered
        # neighbour pair occurs once in the first four blocks.
        return [actors[(index + block + case_index) % 4] for index in (0, 1, 3, 2)]
    order = actors if block % 2 == 0 else actors[::-1]
    if len(actors) == 3:
        offset = block % 3
        order = order[offset:] + order[:offset]
    return list(order)


def classification(interval):
    lower, upper = interval
    if not (math.isfinite(lower) and math.isfinite(upper) and 0 < lower <= upper):
        raise ValueError("invalid matched-effect interval")
    return ("supported_improvement" if lower > 1 else
            "supported_regression" if upper < 1 else "inconclusive")


def quantile(sorted_values, probability):
    coordinate = (len(sorted_values) - 1) * probability
    index = int(coordinate)
    fraction = coordinate - index
    return (sorted_values[index] * (1 - fraction)
            + sorted_values[min(index + 1, len(sorted_values) - 1)] * fraction)


def analyze(names, runs, protocol):
    """Bootstrap paired blocks within fixed cases; never resample case weights."""
    prospective = is_v2(protocol)
    count = decision_blocks(protocol)
    uncertainty = protocol["uncertainty"]
    if (len(names) != 15 or len(set(names)) != 15 or set(runs) != set(names)
            or (not prospective and count != 5) or uncertainty["method"] != METHOD):
        raise ValueError("matched confirmation requires the fixed fifteen cases and the adopted blocks")
    groups = []
    case_speedups = {}
    for case_index, name in enumerate(names):
        observations = runs[name]["observations"]
        if prospective:
            expected_order = case_schedule("optimization", case_index, protocol)
        else:
            expected_order = [(mode, pair, actor)
                              for mode in ("kernel", "fresh")
                              for pair in range(count)
                              for actor in actor_order(
                                  ["mech", "c", "reference"]
                                  + (["incumbent"] if mode == "kernel" else []),
                                  pair, case_index)]
        check_observations(name, observations, expected_order)
        samples = {actor: [row["seconds"] for row in observations
                           if row["mode"] == "kernel" and row["actor"] == actor]
                   for actor in ("incumbent", "mech")}
        group = list(zip(samples["incumbent"], samples["mech"]))
        groups.append(group)
        case_speedups[name] = (statistics.median(samples["incumbent"])
                              / statistics.median(samples["mech"]))
    observed = math.exp(statistics.mean(math.log(x) for x in case_speedups.values()))
    rng = random.Random(uncertainty["seed"])
    resampled = []
    for _ in range(uncertainty["replicates"]):
        logs = []
        for group in groups:
            blocks = [group[rng.randrange(count)] for _ in range(count)]
            logs.append(math.log(statistics.median(x[0] for x in blocks)
                                 / statistics.median(x[1] for x in blocks)))
        resampled.append(math.exp(statistics.mean(logs)))
    resampled.sort()
    tail = (1 - uncertainty["confidence"]) / 2
    interval = [quantile(resampled, tail), quantile(resampled, 1 - tail)]
    result = {"schema": "mech.polybench.matched-confirmation.v1", "partition": "optimization",
              "count": len(names), "samples_per_actor_case": count,
              "optimization_observations": sum(len(runs[name]["observations"]) for name in names),
              "geomean_incumbent_over_candidate_kernel": observed,
              "case_speedups": case_speedups, "interval": interval,
              "classification": classification(interval), "uncertainty": dict(uncertainty),
              "holdout_used": False}
    if prospective:
        del result["samples_per_actor_case"]
        counts = protocol["observations"]["optimization"]
        if result["optimization_observations"] != counts["total"] or len(names) * count * 2 != counts["decision"]:
            raise ValueError("confirmation observations differ from the protocol counts")
        result.update(schema=CONFIRMATION_V2, decision_blocks_per_case=count,
                      reporting_blocks_per_case=protocol["reporting_blocks_per_case"],
                      decision_observations=counts["decision"], reporting_observations=counts["reporting"])
    return result


def require_supported_confirmation(result, accepted_index, accepted_candidate, protocol):
    if result is None:
        raise ValueError("future promotion requires contemporaneous formal confirmation")
    incumbent = result["incumbent"]
    if (incumbent["history_index"] != accepted_index
            or any(incumbent[key] != accepted_candidate[key]
                   for key in ("label", "compiler_fingerprint", "driver_sha256"))):
        raise ValueError("confirmation did not use the current accepted executable")
    if is_v2(protocol):
        counts = protocol["observations"]["optimization"]
        expected = {"schema": CONFIRMATION_V2, "decision_blocks_per_case": decision_blocks(protocol),
                    "reporting_blocks_per_case": protocol["reporting_blocks_per_case"],
                    "decision_observations": counts["decision"], "reporting_observations": counts["reporting"],
                    "optimization_observations": counts["total"]}
    else:
        expected = {"samples_per_actor_case": 5, "optimization_observations": 525}
    if (result["partition"] != "optimization" or result["count"] != 15
            or any(result.get(key) != value for key, value in expected.items())
            or result["uncertainty"] != protocol["uncertainty"]
            or result["holdout_used"] is not False):
        raise ValueError("confirmation differs from the predeclared fixed campaign")
    point = result["geomean_incumbent_over_candidate_kernel"]
    if not isinstance(point, (int, float)) or not math.isfinite(point) or point <= 0:
        raise ValueError("invalid contemporaneous effect")
    outcome = classification(result["interval"])
    if outcome != result["classification"]:
        raise ValueError("research classification differs from its interval")
    return outcome == "supported_improvement"


PROTOCOL_V2 = "mech.polybench.confirmation-protocol.v2"
CONFIRMATION_V2 = "mech.polybench.matched-confirmation.v2"
KERNEL_REPORT_ACTORS = ["mech", "c", "reference", "incumbent"]
FRESH_REPORT_ACTORS = ["mech", "c", "reference"]
DECISION_ACTORS = ("mech", "incumbent")


def is_v2(protocol):
    return protocol.get("schema") == PROTOCOL_V2


def decision_blocks(protocol):
    return protocol["decision_blocks_per_case"] if is_v2(protocol) else protocol["samples_per_actor_case"]


def case_schedule(partition, case_index, protocol):
    """Return the exact (mode, block, actor) order for a prospective case."""
    reporting = protocol["reporting_blocks_per_case"]
    if partition == "holdout":
        return [(mode, block, actor)
                for mode, actors in (("kernel", KERNEL_REPORT_ACTORS), ("fresh", FRESH_REPORT_ACTORS))
                for block in range(reporting) for actor in actor_order(actors, block, case_index)]
    if partition != "optimization":
        raise ValueError("unknown confirmation partition")
    blocks = decision_blocks(protocol)
    slots = protocol["optimization_reporting_slots"]
    if (blocks <= reporting or blocks % 2 or len(slots) != reporting or sorted(set(slots)) != slots
            or not all(0 <= slot < blocks for slot in slots)):
        raise ValueError("invalid decision budget or reporting slots")
    with_reports = {slot: actor_order(KERNEL_REPORT_ACTORS, i, case_index)
                    for i, slot in enumerate(slots)}
    mech_first = sum(row.index("mech") < row.index("incumbent") for row in with_reports.values())
    remaining = blocks - reporting
    extra_mech = blocks // 2 - mech_first
    if extra_mech not in (remaining // 2, (remaining + 1) // 2):
        raise ValueError("reporting blocks prevent balanced decision ordering")
    pair = list(DECISION_ACTORS) if extra_mech * 2 >= remaining else list(reversed(DECISION_ACTORS))
    schedule = []
    for slot in range(blocks):
        actors = with_reports.get(slot, pair)
        schedule.extend(("kernel", slot, actor) for actor in actors)
        if slot in with_reports:
            report = slots.index(slot)
            schedule.extend(("fresh", report, actor)
                            for actor in actor_order(FRESH_REPORT_ACTORS, report, case_index))
        else:
            pair = pair[::-1]
    return schedule


def frozen_schedule(split, protocol):
    schedule = {part: {name: case_schedule(part, i, protocol) for i, name in enumerate(split[part])}
                for part in ("optimization", "holdout")}
    counts = {}
    for part, cases in schedule.items():
        if len(cases) != len(split[part]) or len(cases) != 15:
            raise ValueError("prospective confirmation requires both fixed 15-case partitions")
        observations = sum(map(len, cases.values()))
        decision = (sum(mode == "kernel" and actor in DECISION_ACTORS
                        for cells in cases.values() for mode, _, actor in cells)
                    if part == "optimization" else 0)
        counts[part] = {"decision": decision, "reporting": observations - decision, "total": observations}
    counts["total"] = {key: sum(group[key] for group in counts.values())
                       for key in ("decision", "reporting", "total")}
    if counts != protocol["observations"]:
        raise ValueError("confirmation schedule differs from its adopted observation counts")
    schedule_sha = hashlib.sha256(json.dumps(schedule, separators=(",", ":")).encode()).hexdigest()
    return {"confirmation_schedule_sha256": schedule_sha, "confirmation_observations": counts}


def check_observations(name, observations, expected):
    actual = [(row["mode"], row["pair"], row["actor"]) for row in observations]
    if actual != expected:
        raise ValueError(f"incomplete or reordered confirmation blocks: {name}")
    if any(type(row["seconds"]) not in (int, float) or not math.isfinite(row["seconds"])
           or row["seconds"] <= 0 for row in observations):
        raise ValueError(f"invalid confirmation observation: {name}")
