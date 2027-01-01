"""Verify the PolyBench replay from its published Objects and observations."""
from collections import defaultdict
from pathlib import Path
from statistics import geometric_mean, median
import gzip
import hashlib
import json
import math
import random
import tarfile

HERE = Path(__file__).resolve().parent


def read(name):
    return json.loads((HERE / name).read_bytes())


def verify_objects(plan):
    expected = set(plan["metadata"]) | set(plan["objects"])
    with tarfile.open(HERE / "objects.tar.gz", "r|gz") as archive:
        for entry in archive:
            assert entry.isfile() and entry.name in expected
            assert hashlib.sha256(archive.extractfile(entry).read()).hexdigest() == entry.name
            expected.remove(entry.name)
    assert not expected


def verify_observations(plan, result):
    seen = defaultdict(list)
    per_block = defaultdict(list)
    generator = random.Random(plan["seed"])
    names = sorted(plan["c"])
    assert len(names) == 30
    with gzip.open(HERE / "observations.jsonl.gz", "rt") as stream:
        for block in range(plan["blocks"]):
            for name in generator.sample(names, len(names)):
                population = plan["by_case"][name]
                sequence = ["C", *generator.sample(population, len(population)), "C"]
                values = []
                for actor in sequence:
                    i, benchmark, identity, binary_hash, value, output_hash = json.loads(next(stream))
                    assert (i, benchmark, identity) == (block, name, actor)
                    expected = plan["c"][name] if identity == "C" else plan["objects"][identity]["binary"]
                    assert binary_hash == expected and len(output_hash) == 64
                    assert math.isfinite(value) and value > 0
                    values.append(value)
                    seen[name, identity].append(value)
                control = math.sqrt(values[0] * values[-1])
                for identity, value in zip(sequence[1:-1], values[1:-1], strict=True):
                    per_block[identity].append(value / control)
        assert not stream.read(1)
    for obj, reference in result["objects"].items():
        name = plan["objects"][obj]["name"]
        expected = seen[name, obj]
        control = seen[name, "C"]
        assert reference["samples"] == len(expected) == plan["blocks"]
        assert len(control) == plan["blocks"] * 2
        assert reference["median_over_c"] == median(expected) / median(control)
        assert reference["median_block_ratio"] == median(per_block[obj])


def verify_checkpoints(plan, result):
    initial = set(result["original_optimization"])
    names = set(plan["c"])
    assert len(initial) == len(names - initial) == 15
    for checkpoint in result["versions"]:
        values = {name: result["objects"][obj]["median_over_c"]
                  for name, obj in checkpoint["objects"].items()}
        assert values == checkpoint["ratios"] and values.keys() == names
        optimization = names - initial if checkpoint["reversed_sets"] else initial
        groups = {"optimization": optimization, "holdout": names - optimization, "all": names}
        for group, subset in groups.items():
            assert math.isclose(checkpoint["geomean"][group],
                                geometric_mean(values[name] for name in sorted(subset)),
                                rel_tol=1e-12)
            assert checkpoint["wins"][group] == sum(values[n] < 1 for n in subset)


def main():
    checksums = read("files.json")
    for filename, expected in checksums.items():
        with (HERE / filename).open("rb") as file:
            assert hashlib.file_digest(file, "sha256").hexdigest() == expected, filename
    plan, result = read("plan.json"), read("results.json")
    assert plan["original_plan_sha256"] == result["replay_plan_sha256"]
    assert checksums["observations.jsonl.gz"] == result["observations_sha256"]
    assert len(result["objects"]) == result["measured_objects"] == len(plan["objects"])
    assert plan["latest_same_binary_count"] == 30
    assert not read("baseline-coverage.json")["both_forms_emitted"]
    verify_objects(plan)
    verify_observations(plan, result)
    verify_checkpoints(plan, result)
    print(f"Verified {len(result['versions'])} checkpoints and {len(plan['objects'])} distinct Objects.")


if __name__ == "__main__":
    main()
