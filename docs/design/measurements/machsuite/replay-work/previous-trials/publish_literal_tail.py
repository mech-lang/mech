"""Freeze and reproduce the literal-tail measurement from its raw observations."""
from pathlib import Path
import json
import math
from shutil import copyfile
import sys
import tarfile

from publish_private_word import digest, read

ROOT = Path(__file__).resolve().parent
BASE = "integer-window-local-pack-all"
STEM = "literal-tail-safe"
LANES = ("whole", "entry")


def evidence():
    measured = ROOT / (STEM + "-matched")
    results = read(measured / "results.json")
    assert results["plan_sha256"] == digest(measured / "plan.json")
    assert results["observation_sha256"] == digest(measured / "observations.jsonl")
    assert read(measured / "plan.json")["blocks"] == 48
    return measured, results


def objects():
    qualified = ROOT / (STEM + "-all")
    changed = []
    rows = []
    for path in sorted(qualified.glob("*/*/qualification.json")):
        name = path.parent.relative_to(qualified).as_posix()
        base = read(ROOT / BASE / name / "qualification.json")
        new = read(path)
        for form in ("original", "decoded"):
            original, candidate = base[form], new[form]
            same = original["object_sha256"] == candidate["object_sha256"]
            for lane in LANES:
                left, right = [result["qualified"][lane] for result in (original, candidate)]
                assert left["output_sha256"] == right["output_sha256"]
            rows.append(dict(case=name, form=form, same=same, old=original["object_sha256"],
                             new=candidate["object_sha256"]))
            if not same and form == "original":
                changed.append(name)
    assert len(rows) == 60
    return changed, rows


def summary():
    _, result = evidence()
    changed, _ = objects()
    output = {"affected": changed, "baseline": result["baseline"], "candidate": result["candidate"]}
    for lane in LANES:
        cases = result[lane]["cases"]
        assert len(cases) == 30
        geomeans = {}
        for key in ("baseline", "candidate", "speedup"):
            geomeans[key] = math.exp(sum(math.log(r[key]["ratio"]) for r in cases.values()) / len(cases))
        output[lane] = dict(geomeans=geomeans,
                            parity=sum(x["candidate"]["ci95"][1] < 1 for x in cases.values()),
                            changed={case: cases[case] for case in changed})
    return output


def freeze(reason):
    where, result = evidence()
    affected, object_checks = objects()
    replay = read(ROOT / (STEM + "-replay") / "results.json")
    assert len(replay) == 6 and all(len(rows) == 72 for rows in replay.values())
    assert "108 passed; 0 failed" in (ROOT / (STEM + "-tests") / "compact.log").read_text()
    assert "183 passed; 0 failed" in (ROOT / (STEM + "-tests") / "cfg.log").read_text()
    data = dict(baseline=result["baseline"], candidate=result["candidate"], affected=affected,
                optimization_result_sha256=digest(where / "results.json"),
                object_hash_checks=object_checks, frozen_before_holdout=True, reason=reason)
    with (ROOT / (STEM + "-selection.json")).open("x") as out:
        out.write(json.dumps(data, indent=2) + "\n")


def archive(destination, selected):
    where, result = evidence()
    qualification = ROOT / (STEM + "-all")
    copyfile(where / "results.json", destination / (STEM + "-matched.json"))
    files = [where / p for p in ("plan.json", "results.json", "observations.jsonl")]
    files.extend(qualification.glob("*/*/qualification.json"))
    files.extend(ROOT / p for p in (
        "publish_literal_tail.py", "verify_literal_tail.py", "time_sizes.py",
        "explain_radix_dispatch.py", "radix-current-profile/results.json",
        "radix-current-route/after-cleanup.clif", "radix-current-route/entry.asm",
        "literal-tail-merge-diagnostic/traced.stdout", "literal-tail-merge-diagnostic/validated.stdout",
        STEM + "-all/results.json", STEM + "-replay/results.json",
        STEM + "-tests/compact.log", STEM + "-tests/cfg.log",
        STEM + "/build-command.json", STEM + "/driver-link.json",
    ))
    files.extend(sorted((ROOT / (STEM + "-route")).glob("*.asm")))
    files.extend(sorted((ROOT / (STEM + "-profile")).glob("results.json")))
    if selected:
        selection = ROOT / (STEM + "-selection.json")
        verification = ROOT / (STEM + "-object-checks") / "results.json"
        assert read(selection)["candidate"] == read(verification)["candidate"] == result["candidate"]
        copyfile(verification, destination / (STEM + "-object-checks.json"))
        files.extend((selection, verification))
        holdout = ROOT / STEM / "holdout"
        files.extend(holdout.glob("qualification-holdout.json"))
        files.extend((holdout / "measurement-holdout").glob("*"))
    with tarfile.open(destination / (STEM + "-evidence.tar.gz"), "w:gz") as bundle:
        for path in files:
            if path.is_file():
                bundle.add(path, arcname=path.relative_to(ROOT))


if __name__ == "__main__":
    command, *args = sys.argv[1:]
    if command == "summary":
        print(json.dumps(summary(), indent=2))
    elif command == "freeze":
        freeze(args[0])
    elif command == "archive":
        archive(Path(args[0]), "selected" in args)
    else:
        raise ValueError(command)
