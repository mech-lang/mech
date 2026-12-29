"""Verify and archive the two measured integer-packing revisions."""
import json
import math
from pathlib import Path
from shutil import copyfile
import sys
import tarfile

from publish_private_word import digest, read

ROOT = Path(__file__).resolve().parent
BASE = "integer-window-final-all"
PACKED = "integer-window-pack"
LOCAL = "integer-window-local-pack"
CHANGES = {
    f"{name}/{size}"
    for name in ("stencil2d", "stencil3d")
    for size in ("small", "stock", "large")
}
LANES = ("whole", "entry")


def check_measurement(stem):
    measured = ROOT / (stem + "-matched")
    path = measured / "results.json"
    data = read(path)
    assert data["plan_sha256"] == digest(measured / "plan.json")
    assert data["observation_sha256"] == digest(measured / "observations.jsonl")
    assert read(measured / "plan.json")["blocks"] == 48
    assert all(len(data[lane]["cases"]) == 30 for lane in LANES)
    return path, data


def compare_objects():
    results = []
    for file in sorted((ROOT / (LOCAL + "-all")).glob("*/*/qualification.json")):
        name = file.parent.relative_to(ROOT / (LOCAL + "-all")).as_posix()
        small = name.endswith("/small")
        baseline = read(ROOT / BASE / name / file.name)
        heap = read(ROOT / (PACKED + "-all") / name / file.name)
        final = read(file)
        for form in ("original", "decoded"):
            a = baseline[form]
            b = heap[form]
            c = final[form]
            assert (a["object_sha256"] != c["object_sha256"]) == (name in CHANGES)
            assert (b["object_sha256"] != c["object_sha256"]) == (name in CHANGES and small)
            storage = {}
            for lane in LANES:
                x, y, z = [q["qualified"][lane] for q in (a, b, c)]
                assert x["output_sha256"] == y["output_sha256"] == z["output_sha256"]
                if name in CHANGES:
                    assert z["storage"]["requests"] == (1 if small else 2)
                storage[lane] = [q["storage"] for q in (x, y, z)]
            results.append(dict(case=name, form=form, old=a["object_sha256"],
                                heap=b["object_sha256"], new=c["object_sha256"],
                                storage=storage))
    assert len(results) == 60
    return results


def geomean(results, name):
    return math.exp(sum(math.log(case[name]["ratio"]) for case in results.values()) / len(results))


def training(stem):
    path, data = check_measurement(stem)
    print(data["baseline"], data["candidate"], flush=True)
    rows = {}
    for lane in LANES:
        cases = data[lane]["cases"]
        means = {key:geomean(cases, key) for key in ("baseline", "candidate", "speedup")}
        parity = sum(x["candidate"]["ci95"][1] < 1 for x in cases.values())
        changed = {case:cases[case] for case in sorted(CHANGES)}
        rows[lane] = dict(means=means, parity=parity, changed=changed)
    print(json.dumps(rows, indent=2))
    return path, data


def select(reason):
    path, data = check_measurement(LOCAL)
    assert len(read(ROOT / (LOCAL + "-replay-small") / "results.json")) == 4
    assert len(read(ROOT / (LOCAL + "-workspace") / "results.json")) == 2
    assert len(read(ROOT / (PACKED + "-denial") / "results.json")) == 4
    assert "108 passed; 0 failed" in (ROOT / (LOCAL + "-tests") / "compact.log").read_text()
    assert "182 passed; 0 failed" in (ROOT / (LOCAL + "-tests") / "cfg.log").read_text()
    frozen = dict(
        baseline=data["baseline"], candidate=data["candidate"],
        optimization_result_sha256=digest(path), affected=sorted(CHANGES),
        object_hash_checks=compare_objects(),
        frozen_before_holdout=True, reason=reason,
    )
    with (ROOT / (LOCAL + "-selection.json")).open("x") as file:
        file.write(json.dumps(frozen, indent=2) + "\n")


def archive(output, selected):
    paths = []
    for stem in (PACKED, LOCAL):
        path, data = check_measurement(stem)
        copyfile(path, output / (stem + "-matched.json"))
        paths.extend(path.with_name(leaf) for leaf in ("plan.json", "results.json", "observations.jsonl"))
        paths.extend((ROOT / (stem + "-all")).glob("*/*/qualification.json"))
        paths.extend(ROOT / stem / leaf for leaf in ("build-command.json", "driver-link.json"))
    paths.extend(ROOT / leaf for leaf in (
        LOCAL + "-all/results.json", LOCAL + "-replay-small/results.json",
        LOCAL + "-workspace/results.json", LOCAL + "-tests/compact.log", LOCAL + "-tests/cfg.log",
        PACKED + "-replay/results.json", PACKED + "-denial/results.json",
        "verify_integer_local_pack_replay.py", "verify_dense_word_workspace.py",
        "verify_integer_pack_denial.py", "verify_post_selection.py", "time_sizes.py",
        "publish_integer_local_pack.py",
    ))
    paths.extend((ROOT / "packed-listings").glob("*/*/*.asm"))
    if selected:
        selection = ROOT / (LOCAL + "-selection.json")
        check = ROOT / (LOCAL + "-object-checks") / "results.json"
        assert read(selection)["candidate"] == read(check)["candidate"] == data["candidate"]
        paths.extend((selection, check))
        copyfile(check, output / (LOCAL + "-object-checks.json"))
    with tarfile.open(output / (LOCAL + "-evidence.tar.gz"), "w:gz") as bundle:
        for path in paths:
            bundle.add(path, arcname=path.relative_to(ROOT))


if __name__ == "__main__":
    command, argument, *options = sys.argv[1:]
    if command == "training":
        training(argument)
    elif command == "select":
        select(argument)
    elif command == "archive":
        archive(Path(argument), selected="selected" in options)
    else:
        raise ValueError(command)
