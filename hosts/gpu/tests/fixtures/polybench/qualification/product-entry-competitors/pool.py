"""Pool repeat-level matched ratios without comparing samples across different campaigns."""
from collections import defaultdict
from math import prod
from random import Random
from statistics import median

from study import LANES, ROOT, read, verify, write


def pooled(campaigns, key):
    return prod(row[key] for row in campaigns) ** (1 / len(campaigns))


def sample_medians(campaign, rng=None):
    if rng:
        campaign = [campaign[first + rng.randrange(6)] for first in range(0, 24, 6) for _ in range(6)]
    return {role: median(row[role] for row in campaign) for role in "ABC"}


def calculate(mode, lane, case, campaign_data):
    point = [sample_medians(data) for data in campaign_data]
    previous_ratio = pooled([{"ratio": row["A"] / row["C"]} for row in point], "ratio")
    new_ratio = pooled([{"ratio": row["B"] / row["C"]} for row in point], "ratio")
    rng = Random("packed-competing-kernels " + mode + " " + lane + " " + case)
    draws = []
    for _ in range(20000):
        values = [sample_medians(campaign, rng) for campaign in campaign_data]
        ratios = [{"ratio": row["A"] / row["B"]} for row in values]
        draws.append(100 * (pooled(ratios, "ratio") - 1))
    draws.sort()
    return {"previous_ratio": previous_ratio, "new_ratio": new_ratio,
            "speedup_percent": 100 * (previous_ratio / new_ratio - 1),
            "interval95_percent": [draws[499], draws[19499]]}


record = read(ROOT / "freeze.json")
report = {}
for mode, plan_ref in record["plans"].items():
    path = verify(plan_ref)
    plan = read(path)
    report[mode] = {}
    for lane in LANES:
        samples = defaultdict(list)
        receipts = []
        for label, stage in plan["stages"].items():
            if stage["lane"] != lane:
                continue
            ledgers = {name: [dict() for _ in stage["schedule"]] for name in stage["scope"]}
            observation_file = path.parent / label / "observations.jsonl"
            result = read(path.parent / label / "result.json")
            assert result["plan_sha256"] == plan_ref["sha256"]
            observations = {"path": str(observation_file), "sha256": result["observations_sha256"]}
            verify(observations)
            receipts.append(observations)
            import json

            for line in observation_file.read_text().splitlines():
                event = json.loads(line)
                name, role, block = (event[k] for k in ("case", "actor", "block"))
                assert event["binary_sha256"] == plan["actors"][lane][name][role]["sha256"]
                row = ledgers[name][block]
                assert role not in row
                row[role] = event["seconds"]
            for name, rows in ledgers.items():
                assert len(rows) == 24 and all(set(row) == set("ABC") for row in rows)
                samples[name].append(rows)
        summary = {case: calculate(mode, lane, case, data) for case, data in samples.items()}
        report[mode][lane] = {"cases": summary, "observations": receipts}
        for name, scores in summary.items():
            left, right = (scores[key] for key in ("previous_ratio", "new_ratio"))
            change = scores["speedup_percent"]
            lower, higher = scores["interval95_percent"]
            print(mode, lane, name, f"{left:.3f}× → {right:.3f}× {change:+.2f}% [{lower:+.2f}%, {higher:+.2f}%]",
                  flush=True)
write(ROOT / "results-pooled.json", report)
