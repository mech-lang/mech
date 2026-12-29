"""Reproduce broader runtime failures with both exact compiler revisions."""
from pathlib import Path
from subprocess import run
from recover_workers import digest, read, write
import json
import re

stem = "even-column-bands"
candidate = Path(stem + "-test-candidate", "mech-gpu-tests")
failures = read(candidate.with_name("failures.json"))
assert len(failures) == len(set(failures)) == 7
assert digest(candidate) == read(candidate.with_name("snapshot.json"))["binary_sha256"]
baseline_build = Path(stem + "-parent-tests-build.jsonl")
messages = [json.loads(line) for line in baseline_build.read_text().splitlines()]
assert messages[-1] == {"reason": "build-finished", "success": True}
[executable] = [item["executable"] for item in messages if item.get("executable") and item["profile"]["test"]]
executables = {"A": Path(executable), "B": candidate.resolve()}
parent, revision = (Path(name).read_text().strip() for name in (
    "outlined-column-products-compiler/commit", stem + "-compiler/commit"))
head = run(["git", "-C", "./mech", "rev-parse", "HEAD"],
           capture_output=True, check=True, text=True).stdout.strip()
assert head == parent
logs = {"A": Path(stem + "-parent-test-reproduction.log"), "B": Path(stem + "-candidate-test-reproduction.log")}
reports = {}
for role, binary in executables.items():
    completed = run([binary, "--test-threads=1", "--exact", *failures],
                    capture_output=True, text=True, timeout=200)
    logs[role].write_text(completed.stdout + completed.stderr)
    assert completed.returncode in (0, 101) and "running 7 tests" in completed.stdout
    statuses = {name: status for name, status in re.findall(
        r"^test (\S+) \.\.\. (ok|FAILED)$", completed.stdout, re.M)}
    assert set(statuses) == set(failures), statuses
    reports[role] = dict(commit=parent if role == "A" else revision, cases=statuses,
                         binary_sha256=digest(binary), log_sha256=digest(logs[role]))
    print(role, sum(status=="FAILED" for status in statuses.values()), "failures", flush=True)
original = Path("outlined-column-products-tests.log").read_text()
broad = Path(stem + "-tests.log").read_text()
passed = lambda log: set(re.findall(r"^test (\S+) \.\.\. ok$", log, re.M))
common = passed(original) & passed(broad)
assert len(common) == len(passed(original)) == 630
same_failures = [name for name in failures if all(row["cases"][name] == "FAILED" for row in reports.values())]
write(Path(stem + "-test-comparison.json"), dict(focused_passed=len(common), reproduced=same_failures, **reports))
