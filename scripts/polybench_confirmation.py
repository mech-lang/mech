"""Prospective fixed-budget matched controls; contains no benchmark execution."""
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
    count = protocol["samples_per_actor_case"]
    uncertainty = protocol["uncertainty"]
    if (len(names) != 15 or len(set(names)) != 15 or set(runs) != set(names)
            or count != 5 or uncertainty["method"] != METHOD):
        raise ValueError("matched confirmation requires the fixed fifteen cases and five blocks")
    groups = []
    case_speedups = {}
    for case_index, name in enumerate(names):
        observations = runs[name]["observations"]
        expected_order = [(mode, pair, actor)
                          for mode in ("kernel", "fresh")
                          for pair in range(count)
                          for actor in actor_order(
                              ["mech", "c", "reference"]
                              + (["incumbent"] if mode == "kernel" else []),
                              pair, case_index)]
        actual_order = [(row["mode"], row["pair"], row["actor"]) for row in observations]
        if actual_order != expected_order:
            raise ValueError(f"incomplete or reordered confirmation blocks: {name}")
        if not all(isinstance(row["seconds"], (int, float))
                   and math.isfinite(row["seconds"]) and row["seconds"] > 0
                   for row in observations):
            raise ValueError(f"invalid confirmation observation: {name}")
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
    return {"schema": "mech.polybench.matched-confirmation.v1", "partition": "optimization",
            "count": len(names), "samples_per_actor_case": count,
            "optimization_observations": sum(len(runs[name]["observations"]) for name in names),
            "geomean_incumbent_over_candidate_kernel": observed,
            "case_speedups": case_speedups, "interval": interval,
            "classification": classification(interval), "uncertainty": dict(uncertainty),
            "holdout_used": False}


def require_supported_confirmation(result, accepted_index, accepted_candidate, protocol):
    if result is None:
        raise ValueError("future promotion requires contemporaneous formal confirmation")
    incumbent = result["incumbent"]
    if (incumbent["history_index"] != accepted_index
            or any(incumbent[key] != accepted_candidate[key]
                   for key in ("label", "compiler_fingerprint", "driver_sha256"))):
        raise ValueError("confirmation did not use the current accepted executable")
    if (result["partition"] != "optimization" or result["count"] != 15
            or result["samples_per_actor_case"] != 5
            or result["optimization_observations"] != 525
            or result["uncertainty"] != protocol["uncertainty"]
            or result["holdout_used"] is not False):
        raise ValueError("confirmation differs from the predeclared fixed campaign")
    point = result["geomean_incumbent_over_candidate_kernel"]
    if not isinstance(point, (int, float)) or not math.isfinite(point) or point <= 0:
        raise ValueError("invalid contemporaneous effect")
    outcome = classification(result["interval"])
    if outcome != result["classification"]:
        raise ValueError("research classification differs from its interval")
    if ((outcome == "supported_improvement" and point <= 1)
            or (outcome == "supported_regression" and point >= 1)):
        raise ValueError("matched point estimate contradicts the supported direction")
    return outcome == "supported_improvement"
