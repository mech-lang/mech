"""Recover the frozen stock holdout's exact C and typed Mech workers."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import importlib.util
import json
import shutil
import tarfile

from recover_compilers import BASELINE, CANDIDATE
from recover_workers import CLANG, FROZEN, LANES, REPOSITORY, ROOT, digest, outputs, read, run, write

ARCHIVES = ROOT.parents[2]
HOLDOUT = ROOT / "literal-tail-owned-holdout"
FIXTURES = ROOT / "heldout-fixtures"
EARLY = {"bfs", "fft", "viterbi"}
RUNNER_PATH = "cases/fft-transpose/original"
SANITIZERS = ["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]


def extract(archive, destination, names, prefixes=()):
    with tarfile.open(archive) as bundle:
        members = [m for m in bundle if m.name in names or m.name.startswith(prefixes)]
        assert set(names) <= {m.name for m in members}
        bundle.extractall(destination, members=members, filter="data")


def original_inputs(where):
    extract(ROOT.parent / "private-word-evidence.tar.gz", where, [
        "holdout/measurement-holdout/plan.json", "holdout/qualification-holdout.json",
    ])
    plan = read(where / "holdout/measurement-holdout/plan.json")
    assert len(plan["actors"]) == 9 and plan["clang_flags"] == FROZEN["clang_flags"]
    catalog = read(where / "holdout/qualification-holdout.json")
    cases = {record["case"]: upstream for upstream, record in catalog.items()}
    assert set(cases) == set(plan["actors"])
    extract(ARCHIVES / "machsuite-evidence.tar.gz", where / "early",
            ["qualify_mech.py", *(f"cases/{case}/c_entry.c" for case in EARLY)],
            ("upstream/common/", *(f"upstream/{cases[case]}/" for case in EARLY)))
    extract(ARCHIVES / "remaining-12/evidence.tar.gz", where / "late",
            [f"cases/{case}/adapter.c" for case in cases if case not in EARLY],
            ("upstream/common/", *(f"upstream/{path}/" for case, path in cases.items() if case not in EARLY)))
    extract(ARCHIVES / "first-compatible/evidence.tar.gz", where / "early",
            [f"complete/C/{case}/whole.c" for case in EARLY])
    extract(ARCHIVES / "scalar-math/evidence.tar.gz", where,
            [f"{RUNNER_PATH}/{lane}{suffix}" for lane in LANES for suffix in (".rs", "-link.json")])
    return plan, catalog


def checked_c_output(stdout, fixture, count):
    values = [json.loads(line) for line in stdout.splitlines()]
    assert values == [{"elapsed_ns": 0, "values": fixture["expected"]}] * count


def build_c(case, upstream, archived, fixture, where):
    sources = where / ("early" if case in EARLY else "late")
    path = sources / "upstream" / upstream
    common = sources / "upstream/common"
    [kernel] = [p for p in path.glob("*.c") if p.name != "local_support.c"]
    command = [CLANG, *FROZEN["clang_flags"], "-I", str(path), "-I", str(common), str(kernel),
               str(path / "local_support.c"), str(common / "support.c")]
    arguments = [str(path / "input.data"), str(path / "check.data")]
    actor = {}
    for lane in LANES:
        prior = archived[lane]["C"]
        name = prior["binary"]
        folder = where / "workers" / case / "C" / name
        check_mode = "check-whole" if name == "c-worker" and lane == "whole" else "check"
        count = 1 if name == "c-entry" else 2
        if not folder.exists():
            folder.mkdir(parents=True)
            leaf = {"c-entry": "c_entry.c", "c-whole": "whole.c", "c-worker": "adapter.c"}[name]
            source = sources / (f"complete/C/{case}" if name == "c-whole" else f"cases/{case}") / leaf
            shutil.copyfile(source, folder / leaf)
            for binary, flags in [(name, []), ("c-audit", SANITIZERS)]:
                link = [*command, leaf, "-lm", *flags, "-o", binary]
                write(folder / (binary + "-command.json"), link)
                run(link, folder, binary + "-build")
        binary_sha = digest(folder / name)
        assert binary_sha == prior["binary_sha256"], (case, lane, binary_sha, prior["binary_sha256"])
        for binary in (name, "c-audit"):
            checked_c_output(run(["./" + binary, check_mode, *arguments], folder, binary + "-" + check_mode),
                             fixture, count)
        actor[lane] = dict(path=str(folder), binary=name, binary_sha256=binary_sha,
                           method=prior["method"], arguments=arguments, input_sha256=digest(Path(arguments[0])),
                           archive_byte_identical=True, sanitizers_passed=True)
    return actor


def build_mech(case, form, rev, fixture, previous, objects, where, packet_source):
    folder = where / "workers" / case / rev / form
    folder.mkdir(parents=True)
    source = FIXTURES / case
    check = objects[f"{case}/{form}"]
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    if rev == "accepted":
        driver = ROOT / "accepted-compiler/candidate-driver"
        run([str(driver), str(source / "main.mec"), str(source / "typed-inputs.json"),
             "0", f"{mode}=entry.o"], folder, "emit")
    else:
        for file in ("entry.o", "entry.metadata.json"):
            shutil.copyfile(HOLDOUT / case / form / file, folder / file)
    metadata = read(folder / "entry.metadata.json")
    assert digest(folder / "entry.o") == metadata["object_sha256"] == check[rev + "_sha256"]
    assert previous[form]["object_sha256"] == check["accepted_sha256"]
    return link_mech_object(folder, case, form, fixture, previous[form], metadata, where, packet_source)


def link_mech_object(folder, case, form, fixture, expected, metadata, templates, packet_source):
    (folder / "packets.rs").write_text(packet_source(fixture, metadata))
    shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime")
    qualified = {}
    for lane in LANES:
        shutil.copyfile(templates / RUNNER_PATH / (lane + ".rs"), folder / (lane + ".rs"))
        link = read(templates / RUNNER_PATH / (lane + "-link.json"))
        write(folder / (lane + "-link.json"), link)
        run(link, folder, lane + "-link")
        binary = f"mech-{lane}"
        words = outputs(run(["./" + binary, "check"], folder, lane + "-check").splitlines(), fixture)
        assert words == expected["qualified"][lane]["output_sha256"], (case, form, lane, words)
        qualified[lane] = dict(path=str(folder), binary=binary, output_sha256=words,
                               binary_sha256=digest(folder / binary))
    return dict(object_sha256=metadata["object_sha256"], qualified=qualified)


def qualify(where):
    selected = ROOT / "literal-tail-owned-selection.json"
    proof = read(HOLDOUT / "results.json")
    assert proof["selection_sha256"] == digest(selected)
    assert proof["baseline"] == BASELINE and proof["candidate"] == CANDIDATE
    plan, archived = original_inputs(where)
    tool = importlib.util.spec_from_file_location("frozen_packet_tool", where / "early/qualify_mech.py")
    module = importlib.util.module_from_spec(tool)
    tool.loader.exec_module(module)

    def qualify_one(upstream, data):
        case = data["case"]
        fixture = read(FIXTURES / case / "typed-fixture.json")
        c = build_c(case, upstream, plan["actors"][case], fixture, where)
        mech = {rev: {form: build_mech(case, form, rev, fixture, data["proof"], proof["objects"],
                                       where, module.packet_source)
                      for form in ("original", "decoded")}
                for rev in ("accepted", "candidate")}
        print(case, "C hashes and both Mech forms checked", flush=True)
        return case, {"C": c, **mech}

    with ThreadPoolExecutor(max_workers=3) as pool:
        checked = dict(pool.map(lambda item: qualify_one(*item), archived.items()))
    write(where / "qualification.json", dict(baseline=BASELINE, candidate=CANDIDATE,
                                             selection_sha256=digest(selected), cases=checked))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    qualify(args.out.resolve())
