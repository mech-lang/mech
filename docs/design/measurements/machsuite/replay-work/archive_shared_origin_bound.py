"""Archive the scalar comparison experiment with its measured receipts."""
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
direct=read(Path(s+"-memo-direct/results.json"))
assert len(direct)==2 and sum(d['after']['cases'] for d in direct.values())==64
different=read(Path(s+"-mixed-lengths/results.json"))
assert len(different)==2 and sum(d["after"]["cases"] for d in different.values())==96
replays=read(Path(s+"-replay/results.json"))
assert len(replays)==6 and sum(replays.values())==222
proof=read(Path(s+"-proof/results.json"))
diag=read(Path(s+"-diagnostic-audit.json"))
assert set(proof)==set(diag)
for case,row in proof.items():
    for lane,info in row['before']['linked'].items():
        assert info['entry']==row['after']['linked'][lane]['entry']
    assert len(row['before']['linked'])==len(row['after']['linked'])==6

report=Path.cwd().parent/(s+("-timings.md" if picked.is_file() else "-trial.md"))
lines=[
 "# Shared fixed bounds for paired ordered folds", "",
 f"Compared {primary['baseline'][:10]} and {primary['candidate'][:10]} with strict Clang 23.1.4 C on Apple M3.",
 "", args.decision, "",
 "The optimization set has 30 cases with small, stock and large inputs. Each case and boundary has 48 balanced matched blocks. "
 "All 628 focused tests, 64 direct cache checks, 96 distinct-capacity checks, 222 linked replay checks and 30 original and decoded results passed. "
 "Public entry addresses match within each pair. The two alternative offsets provide separate diagnostics. The reached loop words match the compiler objects.",
 "", *make_table(primary), "",
 "## Native instructions", "",
 "| Case | Fixed checks | Reached admission instructions | Admission stack loads | Bytes per two interactions |",
 "| --- | ---: | ---: | ---: | ---: |",
]
for key, pair in proof.items():
    old,new=pair['before'],pair['after']
    assert old['neighbor_bytes']==new['neighbor_bytes']==24
    assert old['size']==new['size']==34
    def delta(field):
        return f"{old[field]} → {new[field]}"
    lines.append(f"| {key} | {delta('fixed_checks')} | {delta('admission_instructions')} | {delta('admission_stack_loads')} | {new['neighbor_bytes']} |")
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
    "archive_shared_origin_bound.py", "attribute_shared_origin_bound.py",
    "verify_paired_origin_memo.py", "verify_shared_origin_bound.py", "probe_changed_window_objects.py",
    "subdomain-neighbor-spans-recovery.py", "time_recovered_matrix.py",
    "report_matched_iteration.py","report_intervals.py","check_sparse_placement.py","recover_workers.py",
):
    files[name]=Path(name)
for f in Path.cwd().glob(s+"*"):
    if f.is_file() and f.suffix in (".log",".json",".jsonl",".py",".patch") and not f.name.endswith("-archive.log"):
        files[f.name]=f
folders = ("compiler","proof","matched","replay","qualified","memo-direct","mixed-lengths",
           "placement-small","placement-stock","placement-large",
           "holdout-qualified","holdout-matched")
for name in folders:
    f = Path.cwd()/(s+"-"+name)
    if f.is_dir():
        for src in f.rglob("*"):
            if not src.is_file() or "compact_runtime" in src.parts:
                continue
            if f.name==s+"-qualified":
                source=src.relative_to(f)
                if len(source.parts)>=2 and "/".join(source.parts[:2]) not in proof:
                    continue
            if f.name==s+"-holdout-qualified" and src.name!="qualification.json":
                continue
            if (f.name.endswith(("memo-direct","mixed-lengths","replay")) and src.name=="results.json") or (not f.name.endswith(("memo-direct","mixed-lengths","replay")) and (src.name=="commit" or src.suffix in (".json",".jsonl",".asm",".rs",".stdout",".o"))):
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
