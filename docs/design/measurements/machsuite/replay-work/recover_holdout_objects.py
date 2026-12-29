"""Check the frozen stock holdout Objects after selecting the compiler."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from recover_compilers import BASELINE, CANDIDATE
from recover_workers import ROOT, TRIALS, digest, read, run, write


def verify(case, form, archived, driver, out):
    source = ROOT / "heldout-fixtures" / case
    work = out / case / form
    work.mkdir(parents=True)
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    run([driver, str(source / "main.mec"), str(source / "typed-inputs.json"),
         "0", f"{mode}=entry.o"], work, "emit")
    emitted = digest(work / "entry.o")
    assert emitted == read(work / "entry.metadata.json")["object_sha256"]
    print(case, form, "identical" if emitted == archived else "changed", flush=True)
    return f"{case}/{form}", dict(accepted_sha256=archived, candidate_sha256=emitted,
                                 identical=emitted == archived)


def verify_holdout(selected, out):
    selection = read(selected)
    measured = ROOT / "literal-tail-owned-matched/results.json"
    assert selection["optimization_result_sha256"] == digest(measured)
    assert selection["baseline"] == BASELINE and selection["candidate"] == CANDIDATE
    compiler = ROOT / "candidate-compiler"
    assert (compiler / "commit").read_text().strip() == CANDIDATE
    proof = read(TRIALS / "integer-window-local-pack-object-checks/results.json")
    assert proof["candidate"] == BASELINE
    tasks = []
    for key, record in proof["objects"].items():
        group, case, form = key.split("/")
        if group == "holdout":
            tasks.append((case, form, record["emitted"]))
    assert len(tasks) == 18
    out.mkdir()
    with ThreadPoolExecutor(max_workers=3) as pool:
        results = dict(pool.map(lambda task: verify(*task, str(compiler / "candidate-driver"), out), tasks))
    write(out / "results.json", dict(baseline=BASELINE, candidate=CANDIDATE, objects=results,
                                     selection_sha256=digest(selected)))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("selection", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    verify_holdout(args.selection, args.out)
