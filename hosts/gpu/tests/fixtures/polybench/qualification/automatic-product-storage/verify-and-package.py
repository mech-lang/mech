#!/usr/bin/env python3
"""Verify and package the two automatic-storage changed paths; this script never scores."""
import argparse
import collections
import gzip
import hashlib
import importlib.util
import itertools
import json
import math
from pathlib import Path
import random
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile

CASES=("3mm","doitgen")
FORMS=("original","decoded")
ARMS=("previous","candidate")
STAGES=("screen","confirm")

def check(ok, reason):
    if not ok: raise ValueError(reason)

def sha(f):
    with f.open("rb") as s: return hashlib.file_digest(s,"sha256").hexdigest()

def h(data): return hashlib.sha256(data).hexdigest()
def read(f): return json.loads(f.read_text())
def write(f,data):
    f.parent.mkdir(parents=True,exist_ok=True)
    with f.open("x") as stream: stream.write(json.dumps(data,indent=2,allow_nan=False)+"\n")
def cp(f,d):
    d.parent.mkdir(parents=True,exist_ok=True)
    check(not d.exists(),str(d))
    shutil.copyfile(f,d)
    check(sha(f)==sha(d),f"copy {f}")
def module(f):
    sp=importlib.util.spec_from_file_location(f.stem.replace("-","_"),f)
    mod=importlib.util.module_from_spec(sp); sp.loader.exec_module(mod); return mod
def checkfile(f,expected):
    check(f.is_file() and sha(f)==expected,f"fingerprint mismatch {f}")
def tree(root):
    return [(f.relative_to(root).as_posix(),f) for f in sorted(root.rglob("*")) if f.is_file() and "__pycache__" not in f.parts]

def bundle(dest, members):
    """Preserve the input directory layout; repeated identical files use internal tar hardlinks."""
    dest.parent.mkdir(parents=True,exist_ok=True)
    seen, names = {}, set()
    with tarfile.open(dest,"x:gz",compresslevel=4) as t:
        for name,f in sorted(members):
            check(name not in names and not Path(name).is_absolute() and ".." not in Path(name).parts,name)
            names.add(name)
            digest=sha(f)
            key=(digest,stat.S_IMODE(f.stat().st_mode))
            info=tarfile.TarInfo(name); info.mode=key[1]
            if key in seen:
                info.type=tarfile.LNKTYPE; info.linkname=seen[key];t.addfile(info)
            else:
                seen[key]=name;info.size=f.stat().st_size
                with f.open("rb") as s:t.addfile(info,s)
    return {"path":dest.name,"files":len(names),"distinct_payloads":len(seen),"sha256":sha(dest),"bytes":dest.stat().st_size}

def main(args, out):
    repo,g=args.repo,args.scratch
    controls=g/"automatic-call-control"; q=g/"automatic-qualification"; a=g/"automatic-matrix-storage"
    study=g/"b-stream-timing"; prepared=study/"study-automatic"
    fixture=repo/"hosts/gpu/tests/fixtures/polybench"
    cases={r["name"]:r for r in read(fixture/"cases.json")["cases"]}
    split=read(fixture/"optimization-protocol.json")
    check(len(cases)==30 and set(split["optimization"])|set(split["holdout"])==set(cases),"split")
    harness=repo/"scripts/benchmark-polybench-automatic-storage.py"
    primary=module(harness)
    valid=module(repo/"scripts/qualify-polybench-compact-call.py").validation
    summary={"schema":"mech.polybench.automatic-storage-evidence.v1",
             "scope":"two predeclared changed optimization objects, complete 30-program correctness",
             "performance_selection":"optimization only","holdout_timing_observations":0,
             "primary":{},"all_30":{},"linked_work":{},"disassembly":{},"focused":{}}
    cp(q/"intent.json",out/"intent.json")
    cp(q/"execute.py",out/"campaign-driver.py")
    cp(harness,out/"scripts"/harness.name)
    cp(repo/"scripts/prepare-polybench-complete-control.py",out/"scripts/prepare-polybench-complete-control.py")
    cp(repo/"scripts/prepare-polybench-c.py",out/"scripts/prepare-polybench-c.py")
    cp(repo/"scripts/qualify-polybench-compact-call.py",out/"scripts/qualify-polybench-compact-call.py")
    cp(repo/"scripts/qualify-polybench-automatic-storage.py",out/"scripts/qualify-polybench-automatic-storage.py")
    for f in ("automatic.rs","worker.rs","3mm-complete.c","doitgen-complete.c","complete-control.h"):
        cp(repo/"scripts/polybench_compact"/f,out/"scripts/polybench_compact"/f)
    cp(Path(__file__).resolve(),out/"verify-and-package.py")
    intent=read(q/"intent.json")
    check(intent["expected_changed_optimization"]==list(CASES),"prospective scope")
    ids={}
    all_results={}
    for case in CASES:
        prior=q/(case+"-previous");candidate=q/(case+"-candidate")
        control=controls/("scored-"+case)
        pargs=argparse.Namespace(previous=prior,candidate=candidate,control=control,strict_kernel=g/"rebuilt-c"/case,repo=repo,case=case)
        workers,fingerprints,wanted,values,_=primary.setup(pargs)
        c=read(control/"qualification.json")
        target=out/case/"strict-c"
        cp(control/"qualification.json",target/"qualification.json")
        bundle(target/"dossier.tar.gz",tree(control)+[("raw-c/pinned-binary",g/"rebuilt-c"/case)])
        for arm,folder in zip(ARMS,[prior,candidate]):
            receipt=read(folder/"qualification.json")
            check(ids.setdefault(arm,receipt["compiler_sha256"])==receipt["compiler_sha256"],"inconsistent compiler")
            cp(folder/"qualification.json",out/case/"qualification"/(arm+".json"))
            bundle(out/case/"qualification"/(arm+".tar.gz"),tree(folder))
            for form in FORMS:
                f=receipt["forms"][form]
                checkfile(folder/form/"entry.metadata.json",f["metadata_sha256"])
                obj=folder/form/"entry.o"
                dumps=subprocess.check_output(["xcrun","llvm-objdump","--disassemble","--reloc",str(obj)])
                check(b"mech_compact_closed_v2" in dumps,"missing disassembled standard entry")
                if arm=="candidate": check(b"mech_compact_f64_into_v1" in dumps,"missing disassembled direct entry")
                dst=out/"machine-code"/case/(arm+"-"+form+".asm.gz");dst.parent.mkdir(parents=True,exist_ok=True)
                dst.write_bytes(gzip.compress(dumps,compresslevel=8,mtime=0))
                summary["disassembly"]["/".join((case,arm,form))]={"object_sha256":sha(obj),"assembly_sha256":h(dumps),"file":dst.relative_to(out).as_posix()}
        for lane,phase in itertools.product(("whole","kernel"),STAGES):
            roles,seed,schedule=primary.order(case,lane,phase)
            root=q/("-".join((case,lane,phase))); dest=out/case/lane/phase
            plan=read(root/"plan.json"); r=read(root/"result.json")
            check(plan["hashes"]==fingerprints and plan["schedule"]==schedule and plan["seed"]==seed
                and plan["actors"]=={role:workers[role] for role in roles},f"binding {case}/{lane}/{phase}")
            check(r["complete"] and all(plan[k]==r[k]==v for k,v in (("case",case),("phase",phase),("lane",lane)))
                and r["holdout_observations"]==plan["holdout_observations"]==0,"wrong lane or phase")
            for f,k in (("plan.json","plan_sha256"),("observations.jsonl","observations_sha256")): checkfile(root/f,r[k])
            arch=root/r["evidence"]["path"];checkfile(arch,r["evidence"]["sha256"])
            records=[json.loads(line) for line in (root/"observations.jsonl").read_text().splitlines()]
            check(len(records)==24*len(roles) and r["counts"]=={role:24 for role in roles},"observation count")
            samples={role:[] for role in roles}
            with tarfile.open(arch) as tar:
                for file in ("plan.json","observations.jsonl"):
                    check(sha(root/file)==h(tar.extractfile("timing/"+file).read()),file)
                for idx,row in enumerate(records):
                    block,pos=divmod(idx,len(roles));role=schedule[block][pos]
                    check((block,pos,role)==(row["block"],row["position"],row["actor"]),"observation order")
                    prefix=f"timing/{block:02}-{pos}-{role}"
                    for kind in ("stdout","stderr"):
                        data=tar.extractfile(prefix+"."+kind).read()
                        check(h(data)==row[kind+"_sha256"],prefix)
                        if kind=="stdout":stdout=data.decode()
                    if role=="pinned-c":
                        raw=json.loads(stdout.splitlines()[-1]);seconds,=raw["samples_seconds"]
                        check(len(raw["values"])==len(values) and all(math.isfinite(v) and math.isclose(v,w,rel_tol=1e-10,abs_tol=1e-9) for v,w in zip(raw["values"],values)),"archived pinned C output")
                    else:
                        calls=valid(stdout,len(values),True);seconds=calls["actual"]["seconds"]
                        check(all(record[k]==wanted[role][k] for record in calls.values() for k in primary.KEYS),prefix)
                    check(seconds==row["seconds"] and math.isfinite(seconds) and seconds>0,"archived sample")
                    samples[role].append(seconds)
            computed=primary.summarize(samples,roles,seed)
            check(all(r[k]==v for k,v in computed.items()),"independent bootstrap from raw "+case+lane+phase)
            for f in ("plan.json","observations.jsonl","result.json",arch.name):cp(root/f,dest/f)
            summary["primary"]["/".join((case,lane,phase))]=computed
    for arm,dirname,workdir in zip(ARMS,("pre-automatic-qualified","automatic-qualified"),("base-linked-work","linked-work")):
        folder=study/dirname;r=read(folder/"qualification.json")
        check(ids[arm]==r["compiler_sha256"] and set(r["cases"])==set(cases),"all-30 compiler/set")
        evidence_dir=out/"all-30"/arm
        cp(folder/"qualification.json",evidence_dir/"qualification.json")
        for case, record in r["cases"].items():
            count=len(cases[case]["expected"]); check(set(record)==set(FORMS),"source forms "+case)
            for form,f in record.items():
                src=folder/case/form
                checkfile(fixture/(case+".mec"),f["source_sha256"])
                for name,key in (("entry.o","object_sha256"),("worker","worker_sha256"),("entry.metadata.json","metadata_sha256"),("call.stdout","stdout_sha256")):checkfile(src/name,f[key])
                calls=valid((src/"call.stdout").read_text(),count,False)
                check(calls==f["calls"] and calls["actual"]["status"]==0,"all-30 qualifier "+case)
                key=case
                check(all_results.setdefault(key,calls["actual"]["liveout_sha256"])==calls["actual"]["liveout_sha256"],"cross-arm/form "+case)
        summary["all_30"][arm]=bundle(evidence_dir/"evidence.tar.gz",tree(folder)+[("sources/"+case+".mec",fixture/(case+".mec")) for case in cases])
        linked=a/workdir;diagnostic=read(linked/"report.json");check(diagnostic["compiler_sha256"]==ids[arm] and diagnostic["timing_observations"]==0,"linked work compiler")
        for case in CASES:
            for key,record in diagnostic["cases"][case].items():
                checkfile(linked/case/key/"entry.o",record["object_sha256"]);checkfile(linked/case/key/"worker",record["worker_sha256"])
                check(record["output_cells"]==len(cases[case]["expected"]),"linked work cardinality")
            for form in FORMS:
                rows=[diagnostic["cases"][case][form+"-"+mode] for mode in ("work","score")]
                check(rows[0]["liveouts_sha256"]==rows[1]["liveouts_sha256"],"instrumented outputs")
        cp(linked/"report.json",out/"linked-work"/(arm+".json"))
        summary["linked_work"][arm]=bundle(out/"linked-work"/(arm+".tar.gz"),tree(linked))
    cp(a/"machine-proof.json",out/"machine-code/static-work.json")
    for filename in ("build.log","focused-build.jsonl","focused-build.log","focused-tests.log","runtime-check.log"):
        if filename == "focused-tests.log":
            (out/"focused"/(filename+".gz")).write_bytes(gzip.compress((a/filename).read_bytes(),mtime=0))
        else:
            cp(a/filename,out/"focused"/filename)
    log=(a/"focused-tests.log").read_text()
    counts=list(map(int,re.findall(r"test result: ok\. (\d+) passed; 0 failed",log)))
    check(counts and "FAILED" not in log and "Finished" in (a/"runtime-check.log").read_text(),"focused validation")
    summary["focused"]["test_groups_passed"]=counts
    for arm,name in zip(ARMS,("b1","candidate")):
        witness=a/"witness"/name
        r=read(witness/"evidence.json")
        check(r["driver"]==ids[arm] and r["timing_observations"]==0 and set(r["compiled_views"])=={"chain","fanout","parallel"},"witness")
        for graph,f in r["compiled_views"].items():
            for form,data in f["forms"].items():
                checkfile(witness/graph/form/"entry.o",data["object_sha256"])
                checkfile(witness/graph/form/"worker",data["worker_sha256"])
        cp(witness/"evidence.json",out/"witness"/(arm+".json"))
        summary["focused"][arm+"_witness"]=bundle(out/"witness"/(arm+".tar.gz"),tree(witness)+[(n,a/"witness"/n) for n in ("check.py","host.rs")])
    secondary=module(study/"campaign.py"); sec=out/"prepared-system"
    binding=read(prepared/"binding.json")
    check(set(binding["changed"])==set(CASES),"secondary changed object scope")
    for arm,role in zip(ARMS,("A","B")):check(binding["arms"][role]["compiler"]["sha256"]==ids[arm],"secondary actor binding")
    for n in ("intent.json","binding.json"):cp(prepared/n,sec/n)
    cp(study/"campaign.py",sec/"campaign.py")
    summary["prepared_system"]={}
    for phase in STAGES:
        stage=prepared/phase;result=read(stage/"result.json");plan=read(stage/"plan.json")
        checkfile(stage/"plan.json",result["plan"]["sha256"]);checkfile(stage/"observations.jsonl",result["raw"]["sha256"])
        check(set(plan["scope"])==set(CASES) and result["observations"]==24*len(CASES)*3,"secondary count")
        rows=[json.loads(row) for row in (stage/"observations.jsonl").read_text().splitlines()]
        samples={case:{role:[None]*24 for role in secondary.ROLES} for case in CASES}
        for row in rows:
            values=samples[row["case"]][row["actor"]];index=row["block"]
            check(values[index] is None and row["order"][row["position"]]==row["actor"],"duplicate or misplaced secondary sample")
            values[index]=row["seconds"]
        stats=secondary.estimate(samples,plan["scope"],random.Random(plan["seed"]+1),False)
        check(all(result[k]==v for k,v in stats.items()),"secondary estimate")
        for n in ("plan.json","observations.jsonl","result.json"):cp(stage/n,sec/phase/n)
        summary["prepared_system"][phase]=stats
    summary["compiler_sha256"]=ids
    summary["commit_when_packaged"]=subprocess.check_output(["git","rev-parse","HEAD"],cwd=repo,text=True).strip()
    write(out/"summary.json",summary)
    inventory={name:{"sha256":sha(f),"bytes":f.stat().st_size} for name,f in tree(out)}
    write(out/"files.json",inventory)
    print("verified",len(inventory),"files",sum(i["bytes"] for i in inventory.values()),"bytes",flush=True)

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    for key in ("scratch","repo","out"):parser.add_argument("--"+key,type=lambda x:Path(x).resolve(),required=True)
    opts=parser.parse_args();check(not opts.out.exists(),"output already exists")
    with tempfile.TemporaryDirectory(prefix=".automatic-evidence-",dir=opts.out.parent) as stage:
        root=Path(stage)/"package";root.mkdir();main(opts,root);root.rename(opts.out)
