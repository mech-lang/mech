"""Archive a measured indexed integer-window compiler trial."""
from pathlib import Path
from argparse import ArgumentParser
from report_matched_iteration import make_table, speedup, verified
from recover_workers import digest, read
import subprocess, sys, tarfile

cli = ArgumentParser()
cli.add_argument("stem")
cli.add_argument("--decision", required=True)
args = cli.parse_args()
s = args.stem
folder = Path(s+"-matched")
selection = Path(s+"-selection.json")
primary = verified(folder,selection) if selection.is_file() else read(folder/"results.json")
for name in ("verify","verify-placement"):
    subprocess.run([sys.executable,s+"-"+name+".py"],check=True)
assert "628 passed; 0 failed;" in Path(s+"-tests-summary.log").read_text()
backend_results=Path("indexed-window-coefficients-cranelift-selection.log").read_text()
assert "38 passed; 0 failed;" in backend_results
assert sum(read(Path(s+"-replay/results.json")).values())==1544
assert sum(row["checks"] for row in read(Path(s+"-direct/results.json")).values())==576
proof=read(Path(s+"-proof/attribution.json"))
diagnostics=read(Path(s+"-diagnostic-audit.json"))
assert set(proof)==set(diagnostics)
for row in proof.values():
    assert row["before"]["placements"]==row["after"]["placements"]
    assert len(row["before"]["placements"])==6

report=Path.cwd().parent/(s+("-timings.md" if selection.is_file() else "-trial.md"))
lines=[
    "# Indexed signed coefficients in integer windows",
    "",
    f"Compared {primary['baseline'][:10]} and {primary['candidate'][:10]} with strict Clang 23.1.4 C on Apple M3.",
    "",args.decision,"",
    "All 30 small, stock and large optimization cases match exact C outputs in original and decoded forms. "
    "All 628 focused compiler tests, 38 AArch64 tests, 576 independently checked signed-coefficient calls "
    "and 1,544 linked success and replay calls passed. Only the three Stencil 2D objects changed. "
    "Both boundaries have 48 matched blocks per case. The two fixed-address comparisons remain separate.",
    "",*make_table(primary),"",
    "## Reached numerical loops",
    "",
    "| Case | Output cells | Instructions | Vector loads | Coefficient registers | Stack operands |",
    "| --- | ---: | ---: | ---: | ---: | ---: |",
]
for case, row in proof.items():
    def delta(field):
        return f"{row['before'][field]} → {row['after'][field]}"
    def count(field):
        return f"{len(row['before'][field])} → {len(row['after'][field])}"
    lines.append(f"| {case} | {delta('output_cells')} | {delta('main_size')} | {delta('vector_loads')} "
                 f"| {count('coefficient_registers')} | {count('stack')} |")
lines += ["", "The numerical helper and program entry addresses match within each pair at each placement. "
          "The linked helper instruction words match the object.", "",
          "## Fixed-address speedup intervals", "",
          "| Case | Boundary | Primary | Offset 0x2e00 | Offset 0x2e80 |",
          "| --- | --- | ---: | ---: | ---: |"]

def interval(row):
    speed=row["speedup"]
    return speedup(speed["ratio"])+" ("+" to ".join(map(speedup,speed["ci95"]))+")"

for case,row in diagnostics.items():
    for lane, name in [("whole","Complete call"),("entry","Compiled entry")]:
        latest = [primary[lane]["cases"][case]] + [row[lane][off] for off in ("2e00","2e80")]
        lines.append("| "+" | ".join((case,name,*map(interval,latest)))+" |")

if selection.is_file():
    with report.open("a") as doc:
        doc.write("\n"+"\n".join(lines[lines.index("## Reached numerical loops"):])+"\n")
else:
    report.write_text("\n".join(lines)+"\n")
archive=report.with_name(s+("-evidence.tar.gz" if selection.is_file() else "-diagnostic.tar.gz"))
files={report.name:report}
for name in ("attribute_indexed_windows.py","archive_indexed_windows.py","time_indexed_windows.sh",
             "check_sparse_placement.py","time_recovered_matrix.py","recover_workers.py",
             "verify_paired_widened_window_stores.py","verify_indexed_window_coefficients.py",
             "stencil2d-lane-product-encodings.txt"):
    files[name]=Path(name)
if selection.is_file():
    intervals=report.with_name(s+"-intervals.md")
    files[intervals.name]=intervals
for file in Path.cwd().glob(s+"*"):
    if file.is_file() and file.suffix in (".log",".json",".jsonl",".py",".patch"):
        if not file.name.endswith("-archive.log"):
            files[file.name]=file
groups=("proof","compiler","matched","placement-stencil2d-small","placement-stencil2d-stock",
    "placement-stencil2d-large","replay","direct","qualified","holdout-qualified","holdout-matched")
for group in groups:
    top=Path.cwd()/(s+"-"+group)
    for file in top.rglob("*"):
        if not file.is_file() or "compact_runtime" in file.parts:
            continue
        if group in ("replay","direct","holdout-qualified") and file.name not in ("results.json","qualification.json"):
            continue
        if group=="qualified" and "/".join(file.relative_to(top).parts[:2]) not in proof and file.name!="qualification.json":
            continue
        if file.suffix in (".json",".jsonl",".asm",".o",".rs") or file.name=="commit":
            files[str(file.relative_to(Path.cwd()))]=file
if Path(s+"-profile-shares.json").is_file():
    for entry in ("compare_indexed_window_profiles.py","profile_current_stencil2d.py","stencil2d-small-complete-stages.py"):
        files[entry]=Path(entry)
    root=Path(s+"-window-profile")
    for file in root.rglob("*"):
        if file.is_file() and file.suffix in (".asm",".json",".samples",".txt"):
            files[str(file)]=file
    stage=Path(s+"-complete-stages")
    for name in ("plan.json","results.json","observations.jsonl"):
        files[str(stage/name)]=stage/name
with tarfile.open(archive,"w:gz",compresslevel=4) as bundle:
    for name,file in sorted(files.items()):
        bundle.add(file,arcname=name,recursive=False)
with tarfile.open(archive) as bundle:
    assert len(bundle.getmembers())==len(files)
    for member in bundle.getmembers():
        assert member.isfile() and bundle.extractfile(member).read()==files[member.name].read_bytes()
print(archive.name,len(files),"verified members",digest(archive),flush=True)
