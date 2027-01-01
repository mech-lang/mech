"""Preserve both matched comparisons and phase transcripts using pinned protocol sources."""
from pathlib import Path
import shutil
import tarfile

from study import LANES, ROOT, SCRATCH, read, sha, write


def copy(source, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, dest)
    assert sha(source) == sha(dest)


def stages():
    for mode in ("ordinary", "same-layout"):
        plan = read(ROOT / mode / "plan.json")
        for label in plan["stages"]:
            yield ROOT / mode / label


def archive(output):
    output.mkdir(parents=True)
    main = ("verified-actors.json", "freeze.json", "phase-plan.json", "results-pooled.json",
            "study.py", "phases.py", "pool.py", "archive_evidence.py", "verify_archive.py")
    for name in main:
        copy(ROOT / name, output / name)
    for mode in ("ordinary", "same-layout"):
        copy(ROOT / mode / "plan.json", output / mode / "plan.json")
    for receipt in sorted((ROOT / "seats").rglob("placement.json")):
        copy(receipt, output / receipt.relative_to(ROOT))
    for folder in [*stages(), *(ROOT / "phases" / case / lane for case in ("2mm", "3mm") for lane in LANES)]:
        for name in ("observations.jsonl", "result.json"):
            source = folder / name
            copy(source, output / source.relative_to(ROOT))
        rows = sorted([*folder.glob("*.stdout"), *folder.glob("*.stderr")])
        save = output / folder.relative_to(ROOT) / "processes.tar.xz"
        with tarfile.open(save, "w:xz", preset=2) as stream:
            for row in rows:
                stream.add(row, arcname=row.name, recursive=False)
        with tarfile.open(save, "r:xz") as stream:
            assert stream.getnames() == [p.name for p in rows]
    sources = read(ROOT / "verified-actors.json")["sources"]
    protocol = {}
    for name in ("statistics", "runner", "cases", "validation"):
        ref = sources[name]
        source = Path(ref["path"])
        if name == "validation":
            source = SCRATCH / "projection-reused-normalization-column/full/arm/host/scripts/qualify-polybench-compact-call.py"
        assert sha(source) == ref["sha256"], name
        dest = output / "protocol" / source.name
        copy(source, dest)
        protocol[name] = str(dest.relative_to(output))
    write(output / "protocol.json", protocol)


if __name__ == "__main__":
    archive(ROOT / "publication/product-entry-competitors")
