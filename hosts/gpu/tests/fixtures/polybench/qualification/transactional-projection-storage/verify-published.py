#!/usr/bin/env python3
"""Verify the receipts and reconstruct the four estimates using only this publication."""
import hashlib,json,runpy,shutil,tarfile,tempfile
from pathlib import Path
def sha(path):
    with path.open("rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()
d=Path(__file__).resolve().parent
manifest=json.loads((d/"files.json").read_text())
assert all(sha(d/p)==h for p,h in manifest.items())
assert set(manifest)=={str(p.relative_to(d)) for p in d.rglob("*") if p.is_file() and p.name!="files.json"}
recorded=json.loads((d/"summary.json").read_text())
stage=runpy.run_path(str(d/"verify-and-package.py"))["verify_stage"]
with tempfile.TemporaryDirectory() as tmp:
    t=Path(tmp)
    stage.__globals__["HERE"]=t
    for phase in ("screen","confirm"):
        whole=t/("whole-"+phase); whole.mkdir()
        src=d/"whole"/phase
        for n in ("result.json","plan.json","observations.jsonl","evidence.tar.gz"): (whole/n).symlink_to(src/n)
        with tarfile.open(src/"evidence.tar.gz") as ar:
            for member in ar:
                p=Path(member.name)
                if p.parent==Path("timing") and p.suffix in (".stdout",".stderr"):
                    assert member.isfile()
                    with (whole/p.name).open("xb") as dst: shutil.copyfileobj(ar.extractfile(member),dst)
        p=d/"prepared"/phase
        (t/"prepared").mkdir(exist_ok=True)
        (t/"prepared"/phase).symlink_to(p)
        (t/("prepared-"+phase+"-frozen.json")).symlink_to(p/"frozen.json")
        for lane in ("whole","prepared"): assert stage(lane,phase)==recorded["timings"][lane][phase]
print("Verified file manifest, 288 scheduled observations, process outputs where retained, and all four reconstructed estimates.")
