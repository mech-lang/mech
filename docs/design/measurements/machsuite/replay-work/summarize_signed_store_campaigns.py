"""Compare both signed-store campaigns using all their matched small-case samples."""
import json
from pathlib import Path
from random import Random
from statistics import median

from audit_shared_right_lane_products import observations
from recover_workers import digest, read, write
from time_recovered_matrix import geomean

CASE = "stencil2d/small"
STEMS = ("interleaved-widened-stores", "cache-widened-stores")
LANES = ("whole", "entry")


def inputs(stem, lane):
    main = Path(stem + "-matched")
    plan = read(main / "plan.json")
    result = read(main / "results.json")
    assert result["observation_sha256"] == digest(main / "observations.jsonl")
    yield "primary", plan["actors"][lane][CASE], observations(main, plan)[lane, CASE]

    fixed = Path(stem + "-placement-stencil2d-small")
    fixed_plan = read(fixed / "plan.json")
    fixed_result = read(fixed / "results.json")
    assert fixed_result["observations_sha256"] == digest(fixed / "observations.jsonl")
    fixed_rows = observations(fixed, fixed_plan, placement=True)
    for pad in (0x2e00, 0x2e80):
        label = f"{pad:x}"
        yield label, fixed_plan["actors"][lane + "/" + label], fixed_rows[lane,pad]

    aligned = Path(stem + "-aligned-arithmetic")
    aligned_result = read(aligned / "results.json")
    plan_path = aligned / "plan.json"
    assert aligned_result["plan_sha256"] == digest(plan_path)
    raw = aligned / "observations.jsonl"
    assert aligned_result["observation_sha256"] == digest(raw)
    aligned_rows = [json.loads(line) for line in raw.read_text().splitlines()]
    relevant = [row for row in aligned_rows if (row["lane"], row["case"]) == (lane, CASE)]
    assert [row["block"] for row in relevant] == list(range(48))
    yield "aligned", read(plan_path)["actors"][lane + "/" + CASE], [row["time_ns"] for row in relevant]


def identities(actors):
    facts = []
    for role in "ABC":
        actor = actors[role]
        assert digest(Path(actor["path"], actor["binary"])) == actor["binary_sha256"]
        facts.append(actor["binary_sha256"])
    return facts


def estimate(series):
    rng = Random(70_257)
    data = [([row["A"] for row in stage], [row["B"] for row in stage]) for stage in series]
    assert all(len(a) == len(b) == 48 for a,b in data)
    point = geomean(median(a)/median(b) for a,b in data)
    outcomes = []
    for _ in range(10_000):
        ratios = []
        for a,b in data:
            draw = rng.choices(range(48), k=48)
            ratios.append(median(a[i] for i in draw)/median(b[i] for i in draw))
        outcomes.append(geomean(ratios))
    outcomes.sort()
    return dict(ratio=point, ci95=[outcomes[250],outcomes[9749]], triplets=len(data)*48)


def run():
    results = {}
    for lane in LANES:
        roles = [{name:(identities(actors),series) for name,actors,series in inputs(stem,lane)}
                 for stem in STEMS]
        matches = {label: roles[0][label][0] == roles[1][label][0] for label in roles[0]}
        groups = {
            "matched_entry_placements": [series for row in roles for label, (_, series) in row.items()
                                         if label != "aligned"],
            "including_hot_loop_alignment": [series for row in roles for _, series in row.values()],
        }
        results[lane] = {key: estimate(rows) for key,rows in groups.items()}
        results[lane]["identical_executables"] = matches
        print(lane, results[lane], flush=True)
    write(Path("cache-widened-stores-proof/small-cross-campaign.json"), results)


if __name__ == "__main__":
    run()
