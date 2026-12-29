"""Compare both encodings of all 30 PolyBench Objects against PR #1001's base."""

from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from qualify_math_benchmarks import EXAMPLE, ROOT, checked, digest, load, save


ARCHIVE = Path("./scratch/polybench-inlined-placement/all-entry")
FIXTURES = ROOT / "source/hosts/gpu/tests/fixtures/polybench"
RESULTS = ROOT / "polybench-objects"


def compare(name):
    source = FIXTURES / f"{name}.mec"
    summary = {}
    for form in ("original", "decoded"):
        archived = ARCHIVE / name / form
        work = RESULTS / name / form
        work.mkdir(parents=True)
        command = "emit-compact-decoded" if form == "decoded" else "emit-compact"
        checked([EXAMPLE, source, archived / "inputs.json", "0", f"{command}=entry.o"],
                work, "emit")
        candidate = digest(work / "entry.o")
        baseline = digest(archived / "entry.o")
        if name == "doitgen":
            receipt = FIXTURES / "qualification/parity-confidence/doitgen-inline-result/results.json"
            baseline = load(receipt)["candidate_object_sha256"]
        assert load(work / "entry.metadata.json")["object_sha256"] == candidate
        summary[form] = {"base": baseline, "candidate": candidate, "identical": baseline == candidate}
    print(name, all(row["identical"] for row in summary.values()), flush=True)
    return name, summary


if __name__ == "__main__":
    names = sorted(path.name for path in ARCHIVE.iterdir() if path.is_dir())
    assert len(names) == 30
    with ThreadPoolExecutor(max_workers=2) as pool:
        results = dict(pool.map(compare, names))
    save(RESULTS / "results.json", results)
