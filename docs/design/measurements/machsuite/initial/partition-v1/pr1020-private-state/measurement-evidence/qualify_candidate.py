from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil
import sys

ROOT = Path(__file__).resolve().parent
BASE = Path("./scratch/partition") / "cases"
EVIDENCE = Path("./frozen-results") / "partition-v1"
sys.path.insert(0, "./scratch/libm")
import qualify_math_benchmarks as harness

manifest = json.loads((EVIDENCE / "partition.json").read_bytes())
baseline = json.loads((EVIDENCE / "qualification.json").read_bytes())
harness.EXAMPLE = ROOT / "candidate-driver"

def check(name):
    case = manifest["cases"][name]
    source = BASE / case["runner_case"]
    dest = ROOT / "qualified" / case["runner_case"]
    dest.mkdir(parents=True, exist_ok=True)
    for filename, digest in case["fixture_file_sha256"].items():
        assert harness.digest(source / filename) == digest
        shutil.copy2(source / filename, dest)
    fixture = json.loads((dest / "typed-fixture.json").read_bytes())
    proof = harness.validate_compact(name, dest, fixture, {"fixture": "Pinned strict C reference"})
    for form in ("original", "decoded"):
        expected = baseline["cases"][name][form]
        previous = json.loads((source / "qualification.json").read_bytes())[form]
        assert previous["object_sha256"] == expected["object_sha256"]
        for lane in ("entry", "whole"):
            assert proof[form]["qualified"][lane]["output_sha256"] == previous["qualified"][lane]["output_sha256"]
    before = json.loads((source / "original/entry.metadata.json").read_bytes())
    after = json.loads((dest / "original/entry.metadata.json").read_bytes())
    counters = dict(
        object_identical=proof["original"]["object_sha256"] == baseline["cases"][name]["original"]["object_sha256"],
        code_bytes=[before["code_bytes"], after["code_bytes"]],
        stack_bytes=[before["stack_bytes"], after["stack_bytes"]],
        storage=[json.loads((source / "qualification.json").read_bytes())["original"]["qualified"]["entry"]["storage"],
                proof["original"]["qualified"]["entry"]["storage"]],
    )
    print(name, counters, flush=True)
    return name, {"case": case["runner_case"], "proof": proof, "diagnostics": counters}

if __name__ == "__main__":
    part = sys.argv[1]
    names = manifest["partitions"][part]
    with ThreadPoolExecutor(max_workers=3) as pool:
        results = dict(pool.map(check, names))
    (ROOT / ("qualification-" + part + ".json")).write_text(json.dumps(results, indent=2) + "\n")
