"""Repeat the exact successful native test list from the selected compiler."""
from pathlib import Path
import json
import re
import subprocess
import sys

stem, previous, *options = sys.argv[1:]
receipt = Path(stem + "-tests-build.jsonl")
artifacts = [json.loads(line) for line in receipt.read_text().splitlines()]
assert artifacts[-1] == {"reason": "build-finished", "success": True}
[exe] = [item["executable"] for item in artifacts
         if item.get("target", {}).get("name") == "mech_gpu" and item.get("executable")]
prior = Path(previous + "-tests.log").read_text()
names = re.findall(r"(?m)^test (\S+) \.\.\. ok$", prior)
assert names and len(names) == len(set(names))
assert any(name.endswith("::signed_scan_checks_both_extrema_and_the_scalar_tail") for name in names)
log = Path(stem + "-tests.log")
with log.open("x") as out:
    run = subprocess.run([exe, "--exact", *options, *names], stdout=out, stderr=subprocess.STDOUT)
if run.returncode:
    sys.exit(f"Native tests failed. See {log}")
summary = next(line for line in log.read_text().splitlines() if line.startswith("test result:"))
assert f"{len(names)} passed; 0 failed" in summary
print(summary)
