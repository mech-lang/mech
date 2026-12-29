"""Archive a checked integer reduction experiment with its measured receipts."""
from argparse import ArgumentParser
from pathlib import Path
import subprocess
import sys
import tarfile

from recover_workers import digest, read
from report_matched_iteration import make_table, speedup, verified


cli=ArgumentParser()
cli.add_argument("stem")
cli.add_argument("parent")
cli.add_argument("--decision", required=True)
args=cli.parse_args()
s,p=args.stem,args.parent
picked=Path(s+"-selection.json")
primary_folder=Path(s+"-matched")
primary=verified(primary_folder,picked) if picked.is_file() else read(primary_folder/"results.json")
assert primary["plan_sha256"]==digest(primary_folder/"plan.json")
assert primary["observation_sha256"]==digest(primary_folder/"observations.jsonl")
subprocess.run([sys.executable,s+"-verify.py"],check=True)
subprocess.run([sys.executable,s+"-verify-placement.py"],check=True)
assert "628 passed; 0 failed;" in Path(s+"-tests-summary.log").read_text()
assert "1 passed; 0 failed;" in Path(s+"-split-test.log").read_text()
replays=read(Path(s+"-replay/results.json"))
assert len(replays)==12 and sum(replays.values())==1544
proof=read(Path(s+"-proof/attribution.json"))
align=read(Path(s+"-placement-audit.json"))
diag=read(Path(s+"-diagnostic-audit.json"))
assert set(proof)==set(align)==set(diag) and all(len(v)==6 for v in align.values())

report=Path.cwd().parent/(s+("-timings.md" if picked.is_file() else "-trial.md"))
lines=[
 "# Split checked integer window product sums", "",
 f"Compared {primary['baseline'][:10]} and {primary['candidate'][:10]} with strict Clang 23.1.4 C on Apple M3.",
 "", args.decision, "",
 "The optimization set has 30 cases with small, stock and large inputs. Each case and boundary has 48 balanced matched blocks. "
 "All 628 focused tests, the new split-product bound test, 1,544 exact linked recovery calls and 30 original and decoded results passed. "
 "The compiled native helpers and public entry symbols are at matched addresses in each compared pair.",
 "", *make_table(primary), "",
 "## Native instructions", "",
 "| Case | Previous → new instructions | Previous → new arithmetic chain | Vector loads | Stack operands |",
 "| --- | ---: | ---: | ---: | ---: |",
]
for key, pair in proof.items():
    old,new=[pair[name] for name in ("before", "after")]
    assert old['loads']==new['loads']==15 and old['stack']==new['stack']==0
    assert old['max_chain']==9 and new['max_chain']==6 and new['issued']==old['issued']+6
    lines.append(f"| {key} | {old['issued']} → {new['issued']} | {old['max_chain']} → {new['max_chain']} | {new['loads']} | {new['stack']} |")
lines += ["", "## Separate fixed-address diagnostics", "",
          "| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |",
          "| --- | --- | ---: | ---: | ---: |"]
def interval(row):
    est=row["speedup"]
    return speedup(est["ratio"])+" ("+" to ".join(map(speedup,est["ci95"]))+")"
for key, entry in diag.items():
    for lane,name in (("whole","Complete call"),("entry","Compiled entry")):
        vals=[primary[lane]["cases"][key]]+[entry[lane][off] for off in ("2e00","2e80")]
        lines.append("| "+" | ".join((key,name,*map(interval,vals)))+" |")
if not picked.is_file():
    report.write_text("\n".join(lines)+"\n")
else:
    with report.open("a") as doc:
        doc.write("\n"+"\n".join(lines[lines.index("## Native instructions"):])+"\n")
archive=report.with_name(s+("-evidence.tar.gz" if picked.is_file() else "-diagnostic.tar.gz"))
files={report.name:report}
for name in (
    "archive_split_window_product_sums.py","attribute_split_window_product_sums.py","verify_window_store_placements.py", "probe_changed_window_objects.py", "test_split_window_product_sums.py",
    "verify_paired_widened_window_stores.py","verify_widening_replay.py","time_recovered_matrix.py",
    "report_matched_iteration.py","report_intervals.py","check_sparse_placement.py","recover_workers.py",
):
    files[name]=Path(name)
for f in Path.cwd().glob(s+"*"):
    if f.is_file() and f.suffix in (".log",".json",".jsonl",".py",".patch") and not f.name.endswith("-archive.log"):
        files[f.name]=f
for f in Path.cwd().glob(s+"-*"):
    if f.is_dir() and f.name.startswith(tuple(s+"-"+n for n in ("compiler","proof","matched","replay","placement","qualified","holdout"))):
        for src in f.rglob("*"):
            if not src.is_file() or "compact_runtime" in src.parts:
                continue
            if f.name==s+"-qualified":
                source=src.relative_to(f)
                if len(source.parts)>=2 and "/".join(source.parts[:2]) not in proof:
                    continue
            if f.name==s+"-holdout-qualified" and src.name!="qualification.json":
                continue
            if src.name=="commit" or src.suffix in (".json",".jsonl",".asm",".rs",".stdout",".o"):
                files[str(src.relative_to(Path.cwd()))]=src
if picked.is_file():
    intervals=report.with_name(s+"-intervals.md")
    files[intervals.name]=intervals
with tarfile.open(archive,"w:gz",compresslevel=4) as bundle:
    for name,file in sorted(files.items()):
        bundle.add(file,arcname=name,recursive=False)
with tarfile.open(archive) as bundle:
    assert len(bundle.getmembers())==len(files)
    for member in bundle.getmembers():
        assert member.isfile() and bundle.extractfile(member).read()==files[member.name].read_bytes()
print(archive.name,len(files),"verified members",digest(archive))
