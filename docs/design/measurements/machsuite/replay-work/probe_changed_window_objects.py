"""Compare original compiled objects before linking timed workers."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import sys

from recover_workers import FROZEN, ROOT, digest, read, run, write

trial, parent = sys.argv[1:3]
driver = ROOT / (trial + "-compiler") / "candidate-driver"
before = ROOT / (parent + "-qualified")
out = ROOT / (trial + "-probe-objects")
cases = tuple(FROZEN["fixtures"])
assert len(cases) == 30


def probe(case):
    source = ROOT / "cases" / case
    folder = out / case
    folder.mkdir(parents=True)
    compiled = run([driver, source / "main.mec", source / "typed-inputs.json", "0",
                    "emit-compact=entry.o"], folder, "compile")
    assert json.loads(compiled)["status"] == "ok", (case, compiled)
    baseline = read(before / case / "original" / "entry.metadata.json")
    result = read(folder / "entry.metadata.json")
    sha = digest(folder / "entry.o")
    assert sha == result["object_sha256"]
    changed = sha != baseline["object_sha256"]
    if changed:
        print(case, baseline["code_bytes"], result["code_bytes"], baseline["stack_bytes"],
              result["stack_bytes"], flush=True)
    return case, dict(sha256=sha, changed=changed)


with ThreadPoolExecutor(max_workers=3) as pool:
    write(out / "results.json", dict(pool.map(probe, cases)))
