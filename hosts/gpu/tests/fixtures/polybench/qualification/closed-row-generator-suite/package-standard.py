#!/usr/bin/env python3
"""Copy complete pinned prepared-entry qualifications and raw observations into a fresh directory."""
from pathlib import Path
import hashlib,json,shutil,subprocess,sys
D=Path(__file__).resolve().parent
O=D/"publication"
read=lambda p:json.loads(p.read_bytes())
def sha(path):
    with path.open("rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()
def copy(src,name):
    out=O/name
    out.parent.mkdir(parents=True,exist_ok=True)
    shutil.copy2(src,out)
O.mkdir(exist_ok=False)
for name in ("intent.json","binding.json","selection.json","freeze.json","frozen-sha256.txt","fresh-qualification.json","run-standard.py","verify-study.py","package-standard.py","record-build.py"):
    copy(D/name,name)
for stage,target in (("screen","screen"),("confirm","confirm"),("milestone","optimization"),("holdout","holdout")):
    for n in ("plan.json","result.json","observations.jsonl"):
        copy(D/stage/n,target+"/"+n)
    if stage!="holdout":copy(D/(stage+"-frozen.json"),target+"/frozen.json")
build=read(D/"freeze.json")["candidate_build_receipt"];assert sha(Path(build["path"]))==build["sha256"]
copy(Path(build["path"]),"build.json")
binding=read(D/"binding.json")
index={}
for category,records in (("binding",binding["evidence"]),("integration",read(D/"selection.json")["integration_evidence"])):
    for i,ref in enumerate(records):
        path=Path(ref["path"])
        assert sha(path)==ref["sha256"]
        if ref["sha256"] not in index:
            relative=f"evidence/{category}/{i:02}-{path.parent.name}-{path.name}"
            copy(path,relative)
            index[ref["sha256"]]=relative
(O/"evidence/index.json").write_text(json.dumps(index,sort_keys=True,indent=2)+"\n")
copy(D/"all-previous/qualification.json","qualification/A.json")
copy(D/"all-candidate/qualification.json","qualification/B.json")
runner=read(D/"intent.json")["runner"];assert sha(Path(runner["path"]))==runner["sha256"]
copy(Path(runner["path"]),"campaign.py")
repo=Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
for file in ("scripts/polybench_compact/worker.rs","scripts/prepare-polybench-c.py","scripts/qualify-polybench-compact-call.py"):
    copy(repo/file,"boundary/"+Path(file).name)
explanations = """# Closed row-wise generator updates

This comparison uses a freshly measured Gram–Schmidt compiler baseline and the compiler that admits closed contiguous row generators. All 30 programs agree across both compilers and source/decoded forms. Only Deriche changed in the optimization set. The decision and actor identities were frozen before holdout measurement.

The timing covers one call to `mech_compact_closed_v2` with bound inputs, output descriptors and a system heap already available. Allocation, output construction and calculation within the entry are charged. Input restoration, cache preparation, output validation and final cleanup fall outside this interval. Each C denominator runs its pinned MINI executable with argument `1`. The worker restores the already allocated arrays from snapshots and flushes the cache before starting the timer. It then times the upstream strict C kernel call and stops the timer before output inspection. Kernel-internal scratch is charged. Each C and Mech process warms its kernel before the measured call. The ordinary complete-call comparison for Deriche has a separate boundary.

| Scope | Previous Mech / C | New Mech / C | Speedup | 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
"""
for group,label in (("screen","Deriche, screen"),("confirm","Deriche, confirmation"),("optimization","Optimization 15"),("holdout","Holdout 15")):
    report=read(O/group/"result.json")["aggregate"]; lo,hi=((n-1)*100 for n in report["speedup_interval95"])
    explanations+=f"| {label} | {report['previous_ratio']:.3f}× | {report['new_ratio']:.3f}× | {report['speedup_percent']:+.2f}% | {lo:+.2f}% to {hi:+.2f}% |\n"
explanations+="\nThe suite aggregate is the equal-weight geometric mean of its 15 Mech/C ratios. Speedup is previous Mech time divided by new Mech time, minus one. Each program in each stage has 24 balanced triples, and the paired 95% interval resamples whole triples within balanced six-block epochs. Run `python3 verify-study.py` in this directory to check the qualifications, preholdout freeze, all raw observations and every reported estimate.\n"
explanations+="\n## Optimization set, ordered by candidate Mech/C\n\n| Program | Previous Mech / C | New Mech / C | Speedup |\n| --- | ---: | ---: | ---: |\n"
for n,v in sorted(read(O/"optimization/result.json")["programs"].items(),key=lambda x:-x[1]["new_ratio"]):
    explanations+=f"| {n} | {v['previous_ratio']:.3f}× | {v['new_ratio']:.3f}× | {v['speedup_percent']:+.2f}% |\n"
(O/"README.md").write_text(explanations)
subprocess.run([sys.executable,str(O/"verify-study.py")],check=True)
(O/"files.json").write_text(json.dumps({str(p.relative_to(O)):sha(p) for p in sorted(O.rglob("*")) if p.is_file()},indent=2,sort_keys=True)+"\n")
print(O)
