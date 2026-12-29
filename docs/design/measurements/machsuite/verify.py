"""Check the frozen measurement streams and their source references."""

import argparse
import gzip
import hashlib
import json
from pathlib import Path
import subprocess


ROOT = Path(__file__).resolve().parent


def read(path):
    return json.loads((ROOT / path).read_bytes())


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check_run(run, commits):
    name = run["run"]
    path = Path("measurements") / name
    result = read(path / "results.json")
    digest = hashlib.sha256()
    count = 0
    with gzip.open(ROOT / path / "observations.jsonl.gz", "rb") as observations:
        for line in observations:
            digest.update(line)
            count += 1
    keys = ("observation_sha256", "observations_sha256", "observations_sha")
    recorded = next((result[key] for key in keys if key in result), None)
    require(digest.hexdigest() == run["sha256"] == recorded, f"Checksum mismatch in {name}")
    require(count == run["records"], f"Observation count mismatch in {name}")
    if name.endswith("-matched"):
        for role in ("baseline", "candidate"):
            require(run[role] == result[role] and run[role] in commits, f"Unknown {role} in {name}")
    return count


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--history", action="store_true", help="Check reachability in a full Git checkout")
    args = parser.parse_args()

    compilers = read("compilers.json")
    commits = {row["commit"] for row in compilers}
    require(len(compilers) == len(commits) == 262, "Compiler index changed")
    for row in compilers:
        path = Path("replay-work") / (row["trial"] + "-compiler")
        require((ROOT / path / "commit").read_text().strip() == row["commit"], str(path))
        if "driver_sha256" in row:
            provenance = read(path / "provenance.json")
            require(provenance["driver_sha256"] == row["driver_sha256"], str(path))
            require(provenance["commit"] == row["commit"], str(path))
    if args.history:
        history = subprocess.check_output(["git", "rev-list", "HEAD"], cwd=ROOT, text=True)
        missing = commits.difference(history.splitlines())
        require(not missing, f"Missing compiler history {sorted(missing)}")

    programs = ROOT / "programs"
    cases = sorted((programs / "cases").glob("*/*/main.mec"))
    holdouts = sorted((programs / "heldout-fixtures").glob("*/main.mec"))
    require(len(cases) == 30 and len(holdouts) == 9, "Fixture counts changed")
    for program in cases + holdouts:
        require(program.stat().st_size > 0, str(program))
        for item in ("typed-fixture.json", "typed-inputs.json"):
            read(program.with_name(item))

    runs = read("runs.json")
    names = {row["run"] for row in runs}
    require(len(runs) == len(names) == 882, "Run index changed")
    require(names == {p.name for p in (ROOT / "measurements").iterdir() if p.is_dir()}, "Run directories changed")
    require(sum(name.endswith("-matched") for name in names) == 362, "Matched run count changed")
    observations = sum(check_run(row, commits) for row in runs)
    require(observations == 891264, "Total observation count changed")
    print(f"Verified {len(runs)} runs, {observations:,} observations, 39 programs and {len(commits)} revisions.")


if __name__ == "__main__":
    main()
