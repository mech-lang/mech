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
import struct
import subprocess
import tarfile
import tempfile

CASES=("gemm",)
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

def overview(summary):
    rows=["# Fused matrix-product epilogue",
          "",
          "The compiler computes a sole-use ordered F64 matrix product and its source pointwise epilogue in a single output traversal. The unchanged GEMM program was the only optimization-set program with changed Objects in either form. The ordinary host and runtime sources, current-input packet, Rust flags and cache preparation matched between compiler arms.",
          "",
          "| Stage | Previous complete / C | New complete / C | Speedup | Direct kernel / pinned C |",
          "| --- | ---: | ---: | ---: | ---: |"]
    for stage in STAGES:
        whole=summary["primary"]["gemm/whole/"+stage]
        kernel=summary["primary"]["gemm/kernel/"+stage]
        rows.append(f"| {stage} | {whole['previous_ratio']:.3f}× | {whole['new_ratio']:.3f}× | {whole['speedup_percent']:+.2f}% | {kernel['new_ratio']:.3f}× |")
    complete=summary["primary"]["gemm/whole/confirm"]
    rows += ["",
        f"The confirmation classified the complete-call comparison as {complete['assessment']}. Its 95% interval for speedup is {complete['speedup_percent_interval95'][0]:+.2f}% to {complete['speedup_percent_interval95'][1]:+.2f}%.",
        "",
        "Complete Mech calls include binding the ordinary packet, preparing the result packet and storage context, allocating temporaries and outputs, computation, and reclaiming owned storage. The timer pauses between computation and reclamation to validate the visible result. Published C reuses its input/output C matrix and needs no scratch allocation. The harness restores that matrix before matched cache preparation. Its complete interval covers the published kernel.",
        "",
        "The direct Mech kernel receives the input packet and caller-visible output storage. It checks current geometry on every invocation. Pinned strict C starts with its published buffers prepared. The previous source is the reviewed automatic-product compiler, which has no direct symbol for this GEMM graph.",
        "",
        "Each screen and confirmation consists of 24 observations per actor in four six-block epochs. Directories contain stage plans, ordered measurements, bootstrap intervals and archives with the timed workers, Objects, C controls and raw stdout. The separate prepared-system comparison times the ordinary entry with its host context ready.",
        "",
        "Matched source-work counters in both forms show 2,000 to 500 materialized cells, four to one payload requests, 16,000 to 4,000 cumulative bytes and 12,000 to 4,000 peak bytes. The fused path writes all 500 visible cells at the final source operation. All 30 unchanged programs passed untimed output validation in original and decoded forms on both compilers.",
        "",
        f"The measured candidate is pinned to source commit `{summary['build_source_commit']}`. The driver hashes are `{summary['compiler_sha256']['previous']}` and `{summary['compiler_sha256']['candidate']}`. The exact build and host-source identities are recorded in build-receipt.json and host-identity.json."]
    return "\n".join(rows)+"\n"

def main(args, out):
    repo,g=args.repo,args.scratch
    a=g/"automatic-matrix-storage"; controls=a/"gemm-control"; ep=g/"automatic-product-epilogues"; q=ep/"measurement/uniform"
    study=g/"b-stream-timing"; prepared=study/"study-product-epilogue"
    fixture=repo/"hosts/gpu/tests/fixtures/polybench"
    cases={r["name"]:r for r in read(fixture/"cases.json")["cases"]}
    split=read(fixture/"optimization-protocol.json")
    check(len(cases)==30 and set(split["optimization"])|set(split["holdout"])==set(cases),"split")
    harness=repo/"scripts/benchmark-polybench-automatic-storage.py"
    primary=module(harness)
    valid=module(repo/"scripts/qualify-polybench-compact-call.py").validation
    summary={"schema":"mech.polybench.fused-product-epilogue-evidence.v1",
             "scope":"one predeclared changed optimization object, complete 30-program correctness",
             "performance_selection":"optimization only","holdout_timing_observations":0,
             "primary":{},"all_30":{},"linked_work":{},"disassembly":{},"focused":{}}
    cp(q/"intent.json",out/"intent.json")
    for name in ("qualify-and-plan.py", "score.py", "verify-host.py", "host-identity.json", "build-receipt.json", "intent.json"):
        if name != "intent.json":cp(q/name, out/name)
    build=read(q/"build-receipt.json")
    for path,digest in build["source_hashes"].items():
        source=subprocess.check_output(["git","show",build["source_commit"]+":"+path],cwd=repo)
        check(h(source)==digest,"reviewed compiler source "+path)
    static_work={"scope":"Static arm64 instructions decoded within each exact native symbol. Dynamic invocation work is reported separately.","symbols":{}}
    cp(harness,out/"scripts"/harness.name)
    cp(repo/"scripts/prepare-polybench-complete-control.py",out/"scripts/prepare-polybench-complete-control.py")
    cp(repo/"scripts/prepare-polybench-c.py",out/"scripts/prepare-polybench-c.py")
    cp(repo/"scripts/qualify-polybench-compact-call.py",out/"scripts/qualify-polybench-compact-call.py")
    cp(repo/"scripts/qualify-polybench-automatic-storage.py",out/"scripts/qualify-polybench-automatic-storage.py")
    for f in ("automatic.rs","worker.rs","gemm-complete.c","complete-control.h"):
        cp(repo/"scripts/polybench_compact"/f,out/"scripts/polybench_compact"/f)
    cp(Path(__file__).resolve(),out/"verify-and-package.py")
    intent=read(q/"intent.json")
    check(intent["expected_changed_optimization"]==list(CASES),"prospective scope")
    ids={}
    all_results={}
    for case in CASES:
        prior=q/(case+"-previous");candidate=q/(case+"-candidate")
        control=controls/"qualified"
        pargs=argparse.Namespace(previous=prior,candidate=candidate,control=control,strict_kernel=g/"rebuilt-c"/case,repo=repo,case=case)
        c=read(control/"qualification.json")
        target=out/case/"strict-c"
        cp(control/"qualification.json",target/"qualification.json")
        bundle(target/"dossier.tar.gz",tree(control)+[("raw-c/pinned-binary",g/"rebuilt-c"/case)])
        audit=read(controls/"assembly-audit.json")
        for name,binary,key in (("pinned",g/"rebuilt-c"/case,"pinned_kernel"),("complete",control/"strict-complete","new_control_kernel")):
            assembly=subprocess.check_output(["xcrun","llvm-objdump","-d",str(binary)])
            symbol=assembly.decode().split("<_kernel_gemm>:",1)[1].split("\n\n",1)[0]
            instructions=re.findall(r"(?m)^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s+(\S+)",symbol)
            code=b"".join(struct.pack("<I",int(word,16)) for word,_ in instructions)
            seen={"sha256":h(code),"bytes":len(code),"call_instructions":sum(op in ("bl","blr") for _,op in instructions)}
            check(seen==audit[key],"C kernel disassembly "+name)
            (target/(name+"-disassembly.asm.gz")).write_bytes(gzip.compress(assembly,mtime=0))
        check(audit["pinned_kernel"]==audit["new_control_kernel"] and audit["kernel_bytes_identical"],"identical published kernel")
        cp(controls/"assembly-audit.json",target/"assembly-audit.json")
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
                if arm=="candidate":
                    text=dumps.decode()
                    metadata=read(folder/form/"entry.metadata.json")["automatic_matrix_storage"]
                    rows=static_work["symbols"][case+"/"+form]={}
                    for label in ("arithmetic","ordinary_entry","direct_entry","dynamic_fallback"):
                        symbol=metadata[label]
                        m=re.search(r"(?m)^([a-f0-9]+) <_"+re.escape(symbol["symbol"])+r">:$",text)
                        check(m is not None,"missing numeric symbol "+symbol["symbol"])
                        start=int(m[1],16)
                        ins=[]
                        for i in re.finditer(r"(?m)^\s*([a-f0-9]+):\s+([a-f0-9]{8})[ \t]+(\w+)[ \t]*([^\n]*)",text):
                            pc=int(i[1],16)
                            if start<=pc<start+symbol["code_bytes"]: ins.append((pc,i[3],i[4].strip()))
                        check([item[0] for item in ins]==list(range(start,start+symbol["code_bytes"],4)),"symbol slots "+label)
                        rows[label]={**symbol,"static_instruction_slots":len(ins),
                                     "static_call_sites":[{"pc":pc,"opcode":op,"operand":arg} for pc,op,arg in ins if op in ("bl","blr")]}
                    check(not rows["arithmetic"]["static_call_sites"],"heap or runtime call in arithmetic body")
                summary["disassembly"]["/".join((case,arm,form))]={"object_sha256":sha(obj),"assembly_sha256":h(dumps),"file":dst.relative_to(out).as_posix()}
        for lane,phase in itertools.product(("whole","kernel"),STAGES):
            pargs.lane=lane
            workers,fingerprints,wanted,values,_=primary.setup(pargs)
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
                bound=[("previous/original/score",prior/"original/score"),
                       ("candidate/original/score",candidate/"original/score"),
                       ("c-kernel/pinned-"+case,g/"rebuilt-c"/case),
                       ("c-control/strict-complete",control/"strict-complete"),
                       ("scripts/"+harness.name,harness)]
                if lane=="kernel": bound.append(("candidate/original/score-raw",candidate/"original/score-raw"))
                for label,actor in zip(ARMS,(prior,candidate)):
                    bound.extend((label+"/"+form+"/entry.o",actor/form/"entry.o") for form in FORMS)
                for name,actual in bound:check(h(tar.extractfile(name).read())==sha(actual),"archived actor "+name)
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
    for arm,linked in zip(ARMS,(q/"work-previous",q/"work-candidate")):
        folder=q/("all-"+arm);r=read(folder/"qualification.json")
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
        diagnostic=read(linked/"report.json");check(diagnostic["compiler_sha256"]==ids[arm] and diagnostic["timing_observations"]==0,"linked work compiler")
        for case in CASES:
            for key,record in diagnostic["cases"][case].items():
                checkfile(linked/case/key/"entry.o",record["object_sha256"]);checkfile(linked/case/key/"worker",record["worker_sha256"])
                check(record["output_cells"]==len(cases[case]["expected"]),"linked work cardinality")
            for form in FORMS:
                rows=[diagnostic["cases"][case][form+"-"+mode] for mode in ("work","score")]
                check(rows[0]["liveouts_sha256"]==rows[1]["liveouts_sha256"],"instrumented outputs")
        cp(linked/"report.json",out/"linked-work"/(arm+".json"))
        summary["linked_work"][arm]=bundle(out/"linked-work"/(arm+".tar.gz"),tree(linked))
    write(out/"machine-code/static-work.json",static_work)
    check(build["compiler_sha256"]==ids["candidate"],"reviewed driver build")
    for name in ("build.log","focused-tests.log","shared-product-tests.log","workspace-runtime-tests.log","runtime-feature.log"):
        if name in ("shared-product-tests.log","focused-tests.log","workspace-runtime-tests.log"):
            (out/"focused"/(name+".gz")).write_bytes(gzip.compress((ep/name).read_bytes(),mtime=0))
        else:
            cp(ep/name,out/"focused"/name)
    check("2 passed; 0 failed" in (ep/"focused-tests.log").read_text(),"focused compiler probes")
    check("66 passed; 0 failed" in (ep/"shared-product-tests.log").read_text() and "Finished" in (ep/"runtime-feature.log").read_text(),"shared emitter and runtime feature validation")
    check("3 passed; 0 failed" in (ep/"workspace-runtime-tests.log").read_text(),"workspace test gate")
    edge=ep/"abi-review"
    abi=read(edge/"linked-evidence.json")
    check(abi["compiler"]==ids["candidate"],"ABI worker compiler")
    checkfile(edge/"boundary.mec",abi["source"])
    checkfile(edge/"edge-cases.rs",abi["assertions"])
    members=[(name,edge/name) for name in ("linked-evidence.json","linked.py","boundary.mec","inputs.json","edge-cases.rs","edge-test.rs","linked.log","epilogue-abi-regression.patch")]
    for form,item in abi["forms"].items():
        src=edge/form
        checkfile(src/"entry.o",item["object"]);checkfile(src/"worker",item["worker"])
        check(item["input_words"]==25 and item["overlap_word_24"]=="INVALID" and item["direct"]==["UNSUPPORTED",3] and item["normal"]==["INVALID",4] and item["untouched_on_refusal"],"edge contracts")
        members.extend((form+"/"+name,file) for name,file in tree(src))
    cp(edge/"linked-evidence.json",out/"focused/abi-recovery.json")
    bundle(out/"focused"/"abi-recovery.tar.gz",members)
    summary["focused"]={"focused_compiler_tests":2,"existing_native_product_tests":66,"workspace_tests":3,"ABI_forms":list(abi["forms"])}
    for arm in ARMS:
        unit=ep/"workspace-sizing"/("qualified-"+arm)
        r=read(unit/"qualification.json")
        check(r["compiler_sha256"]==ids[arm] and r["calls_timed"]==0 and r["complete"],"workspace actor")
        cp(unit/"qualification.json",out/"optional-workspace"/(arm+".json"))
        bundle(out/"optional-workspace"/(arm+".tar.gz"),tree(unit))
    resize=ep/"workspace-sizing/changed-shape"
    r=read(resize/"qualification.json")
    check(r["calls_timed"]==0 and set(r["results"])==set(ARMS),"changed shape")
    work=[(n,f) for n,f in tree(resize) if not n.startswith("previous-original-first-compile/")]
    bundle(out/"optional-workspace"/"changed-shape.tar.gz",work)
    cp(resize/"qualification.json",out/"optional-workspace/changed-shape.json")
    host=read(q/"host-identity.json")
    check(host["compiler_sha256"]==ids and host["changed_optimization"]==list(CASES),"host identity actors")
    checkfile(prepared/"binding.json",host["prepared_binding_sha256"])
    for stage,digest in host["primary_plan_sha256"].items():checkfile(q/stage/"plan.json",digest)
    check(set(host["primary_plan_sha256"])=={f"gemm-{lane}-{stage}" for lane,stage in itertools.product(("whole","kernel"),STAGES)}, "scope")
    work_rows={}
    for arm in ARMS:
        r=read(q/("work-"+arm)/"report.json")["cases"]["gemm"]
        actual={form:dict(materialized=sum(row["materialized_cells"] for row in r[form+"-work"]["source_work"].values()),**r[form+"-work"]["heap_totals"]) for form in FORMS}
        check(actual["original"]==actual["decoded"], "source-work forms")
        work_rows[arm]=actual["original"]
    check([(w["materialized"],w["payload_requests"],w["requested_bytes"],w["peak_payload_bytes"]) for w in work_rows.values()]==[(2000,4,16000,12000),(500,1,4000,4000)],"compiled work transition")
    summary["work_change"]=work_rows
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
    summary["build_source_commit"]=build["source_commit"]
    summary["compiler_sha256"]=ids
    summary["commit_when_packaged"]=subprocess.check_output(["git","rev-parse","HEAD"],cwd=repo,text=True).strip()
    write(out/"summary.json",summary)
    (out/"README.md").write_text(overview(summary))
    inventory={name:{"sha256":sha(f),"bytes":f.stat().st_size} for name,f in tree(out)}
    write(out/"files.json",inventory)
    print("verified",len(inventory),"files",sum(i["bytes"] for i in inventory.values()),"bytes",flush=True)

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    for key in ("scratch","repo","out"):parser.add_argument("--"+key,type=lambda x:Path(x).resolve(),required=True)
    opts=parser.parse_args();check(not opts.out.exists(),"output already exists")
    with tempfile.TemporaryDirectory(prefix=".automatic-evidence-",dir=opts.out.parent) as stage:
        root=Path(stage)/"package";root.mkdir();main(opts,root);root.rename(opts.out)
