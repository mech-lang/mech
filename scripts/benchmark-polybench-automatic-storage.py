#!/usr/bin/env python3
"""Predeclare or run independent automatic-storage whole-call and direct-kernel comparisons."""
import argparse
import hashlib
import importlib.util
import itertools
import json
import math
import os
from pathlib import Path
import random
import statistics
import struct
import subprocess
import tarfile


def require(value, message):
    if not value:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_text())


def write(path, record):
    with path.open("x") as f:
        f.write(json.dumps(record, indent=2, allow_nan=False) + "\n")


def checks(path):
    spec = importlib.util.spec_from_file_location("compact_validation",path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.validation


KEYS = ("status","origin","cells","shapes","liveout_sha256","max_absolute_error")


def validated_arm(folder, case_name, source, expected_count, required):
    receipt = read(folder/"qualification.json")
    require(receipt["schema"] == "mech.polybench.automatic-storage-qualification.v2"
            and receipt["case"]==case_name and receipt["complete"] and receipt["calls_timed"]==0,
            f"unqualified Mech arm {folder}")
    require(receipt["source_sha256"]==source and len(receipt["compiler_sha256"])==64,"compile provenance")
    forms = receipt["forms"]
    require(set(forms)=={"original","decoded"},"both original and decoded required")
    fingerprints = {}
    for form,f in forms.items():
        fingerprints[form]={}
        files = [("entry.o","object_sha256"),("score","score_sha256"),("probe","probe_sha256"),("packets.rs","packet_source_sha256")]
        if "raw" in required:
            files.extend([("score-raw","score-raw_sha256"),("probe-raw","probe-raw_sha256")])
        if "prepared" in required:
            files.extend([("score-prepared","score-prepared_sha256"),("probe-prepared","probe-prepared_sha256")])
        for file,key in files:
            fingerprint=sha(folder/form/file)
            require(fingerprint==f[key],f"{folder}/{form}/{file} fingerprint changed")
            fingerprints[form][key]=fingerprint
        for mode in required:
            check=f["actors"][mode]["actual"]
            require(all(k in check for k in KEYS) and check["status"]==0 and check["cells"]==expected_count
                    and len(check["liveout_sha256"])==64 and math.isfinite(check["max_absolute_error"]),
                    f"missing qualified {form}/{mode} outputs")
    for mode in required:
        a,b=[forms[form]["actors"][mode]["actual"] for form in ("original","decoded")]
        require(all(a[k]==b[k] for k in KEYS),f"{mode} decoded result disagreement")
    require(all(forms["original"]["actors"][mode]["actual"]["liveout_sha256"] ==
                forms["original"]["actors"]["whole"]["actual"]["liveout_sha256"] for mode in required),
            "raw and ordinary results disagree")
    return {"receipt_sha256":sha(folder/"qualification.json"),"compiler_sha256":receipt["compiler_sha256"],"forms":fingerprints},forms["original"]["actors"]


def setup(args):
    prev,cand,control,strict,repo=args.previous,args.candidate,args.control,args.strict_kernel,args.repo
    fixture=repo/"hosts/gpu/tests/fixtures/polybench"
    case_name=args.case
    case=next(r for r in read(fixture/"cases.json")["cases"] if r["name"]==case_name)
    require(case_name in read(fixture/"optimization-protocol.json")["optimization"],"not an optimization-set case")
    source=sha(fixture/(case_name+".mec"))
    require(source==case["mech_sha256"],"source changed")
    n=len(case["expected"])
    prepared=args.lane=="prepared"
    require(not (case_name in ("deriche","durbin") and args.lane=="kernel"),"This program requires the prepared ordinary entry")
    pf,pa=validated_arm(prev,case_name,source,n,["whole","prepared"] if prepared else ["whole"])
    modes=["whole","raw"] if args.lane=="kernel" else ["whole","prepared"] if prepared else ["whole"]
    cf,ca=validated_arm(cand,case_name,source,n,modes)
    require(pa["whole"]["actual"]["liveout_sha256"]==ca["whole"]["actual"]["liveout_sha256"],"cross-compiler output disagreement")
    for form in ("original","decoded"):
        require(pf["forms"][form]["packet_source_sha256"] == cf["forms"][form]["packet_source_sha256"],
                "ordinary workers require identical packet source")
        older, newer = (read(folder/"qualification.json") for folder in (prev,cand))
        require(older["worker_source_sha256"] == newer["worker_source_sha256"]
                and older["forms"][form]["score_link"] == newer["forms"][form]["score_link"],
                "ordinary workers require identical host sources and build flags")
        if prepared:
            require(older["forms"][form]["score-prepared_link"]==newer["forms"][form]["score-prepared_link"],
                    "prepared entry requires identical mutually checked host flags")
    c=read(control/"qualification.json")
    pinned=read(fixture/"baseline-m3-mini.json")["runs"][case_name+"-mini"]["c_binary_sha256"]
    validation=repo/"scripts/qualify-polybench-compact-call.py"
    require(c["schema"]=="mech.polybench.automatic-c-control.v1" and c["complete"] and c["case"]==case_name
            and c["calls_timed"]==0 and c["strict_kernel_sha256"]==sha(strict)==pinned
            and c["control_sha256"]==sha(control/"strict-complete")
            and c["checks_sha256"]==sha(validation) and c["source_sha256"]==sha(control/"control.c")
            and c["raw_check_sha256"]==sha(control/"check.stdout") and c["expected_header_sha256"]==sha(control/"expected.inc")
            and c["common_header_sha256"]==sha(control/"complete-control.h")
            and c["strict_kernel_timer"]["retained_binary_sha256"]==pinned
            and c["strict_kernel_timer"]["retained_build_sha256"]==sha(control/"raw-c/build-record.json")
            and c["strict_kernel_timer"]["generated_source_sha256"]==sha(control/"raw-c"/(case_name+".c"))
            and c["strict_kernel_timer"]["generator_sha256"]==sha(repo/"scripts/prepare-polybench-c.py")
            and all(h==sha(control/"upstream"/path) for path,h in c["published_sources"].items()),
            "strict controls or qualification changed")
    require(all(c["calls"][name]["cells"]==n and c["calls"][name]["status"]==0 for name in ("warm","actual")),
            "missing complete C live-outs")
    if case_name=="gramschmidt":
        require(args.lane=="whole" and c["whole_timer_segments"]==["kernel_gramschmidt"]
                and c["upstream_scratch"]==[] and c["upstream_mutated_inputs"]==["A","R","Q"]
                and c["visible_shapes"]==[case["inputs"][name]["shape"] for name in ("A","R","Q")],
                "Gram–Schmidt requires complete ordinary calls and three native live-outs")
        for folder in (prev,cand):
            evidence=read(folder/"qualification.json")
            require(evidence["changed_control"]=={"receipt_sha256":sha(control/"qualification.json"),
                    "raw_sha256":sha(control/"changed.stdout")},"changed Gram–Schmidt oracle differs")
            for form in ("original","decoded"):
                require(sha(folder/form/"gram_oracle.rs")==evidence["forms"][form]["changed_oracle_source_sha256"]
                        and evidence["forms"][form]["actors"]["whole"]["actual"]["liveout_sha256"]==c["calls"]["actual"]["liveout_sha256"],
                        "Gram–Schmidt input oracle or output bits differ")
    if case_name=="deriche":
        require(c["upstream_mutated_inputs"]==[] and c["upstream_scratch"]==["y1","y2"]
                and c["visible_shape"]==case["inputs"]["imgIn"]["shape"]
                and c["whole_timer_segments"]==["allocate imgOut/y1/y2; kernel_deriche","free y2/y1/imgOut"]
                and c["changed_oracle"]["raw_sha256"]==sha(control/"changed.stdout"),"Deriche control scope or oracle changed")
        for folder in (prev,cand):
            rec=read(folder/"qualification.json")
            require(rec["changed_control"]=={"receipt_sha256":sha(control/"qualification.json"),"raw_sha256":sha(control/"changed.stdout")}
                    and all(rec["forms"][form]["changed_oracle_source_sha256"]==sha(folder/form/"deriche_oracle.rs")
                            for form in ("original","decoded")),"Deriche worker changed-input oracle differs")
    if case_name=="durbin":
        require(c["upstream_mutated_inputs"]==[] and c["visible_shape"]==case["inputs"]["y"]["shape"]
                and c["changed_oracle"]["raw_sha256"]==sha(control/"changed.stdout"),
                "Durbin requires the checked strict recurrence and changed-r oracle")
        for arm in (prev,cand):
            receipt=read(arm/"qualification.json")
            require(receipt["changed_control"]=={"receipt_sha256":sha(control/"qualification.json"),
                                                 "raw_sha256":sha(control/"changed.stdout")},"changed control mismatch")
            for form in ("original","decoded"):
                require(receipt["forms"][form]["changed_oracle_source_sha256"]==
                        sha(arm/form/"durbin_oracle.rs"),"changed input header mismatch")
    if case_name=="deriche":
        for form in ("original","decoded"):
            evidence=[read(folder/"qualification.json")["forms"][form]["edge_witness"] for folder in (prev,cand)]
            require(evidence[0]["empty_errors"]==evidence[1]["empty_errors"] and all(row["alias_feedback_cells"]==4096 for row in evidence),
                    "Deriche candidate must preserve source-order empty-axis errors and retained output aliases")
    if case_name=="gemm":
        matrices={k:case["inputs"][k]["shape"] for k in ("A","B","C")}
        require(c["matrix_shapes"]==matrices and c["visible_shape"]==matrices["C"]
                and c["scalars"]=={k:case["inputs"][k] for k in ("alpha","beta")}
                and c["upstream_mutated_inputs"]==["C"] and c["upstream_scratch"]==[]
                and c["whole_timer_segments"]==["kernel_gemm"]
                and all(x["shapes"]==[matrices["C"]] for x in c["calls"].values()),
                "GEMM requires the published in-place C geometry and single kernel interval")
    workers={"previous":[str(prev/"original/score"),"whole"],"candidate":[str(cand/"original/score"),"whole"],
             "complete-c":[str(control/"strict-complete"),"whole"],"raw":[str(cand/"original/score-raw"),"raw"],
             "pinned-c":[str(strict),"1"]}
    fingerprint={"previous":pf,"candidate":cf,"source_sha256":source,"strict_kernel_sha256":pinned,
                 "complete_c":sha(control/"strict-complete"),"c_qualification":sha(control/"qualification.json"),
                 "validation_sha256":sha(validation),"harness_sha256":sha(Path(__file__))}
    expected={"previous":pa["whole"]["actual"],"candidate":ca["whole"]["actual"],"complete-c":c["calls"]["actual"]}
    if "raw" in modes:
        expected["raw"]=ca["raw"]["actual"]
    if prepared:
        for role,folder,arm in [("previous-prepared",prev,pa),("candidate-prepared",cand,ca)]:
            workers[role]=[str(folder/"original/score-prepared"),"prepared"]
            expected[role]=arm["prepared"]["actual"]
    return workers,fingerprint,expected,case["expected"],checks(validation)


def order(case,lane,phase):
    seed=int.from_bytes(hashlib.sha256((case+"/automatic-storage-uniform-host-v2/"+lane+"/"+phase).encode()).digest()[:8],"big")
    rng=random.Random(seed)
    roles=(["previous","candidate","complete-c"] if lane=="whole" else
           ["previous-prepared","candidate-prepared","pinned-c"] if lane=="prepared" else ["raw","pinned-c"])
    permutations=list(itertools.permutations(roles))
    schedule=[]
    for _ in range(4):
        epoch=permutations*(6//len(permutations))
        rng.shuffle(epoch)
        schedule.extend([list(values) for values in epoch])
    return roles,seed,schedule


def summarize(samples,roles,seed):
    def ratios(indices):
        medians=[statistics.median(samples[role][index] for index in indices) for role in roles]
        if len(medians)==2:
            return {"new_ratio":medians[0]/medians[1]}
        a,b,c=medians
        return {"previous_ratio":a/c,"new_ratio":b/c,"speedup":a/b}
    ratios_all=ratios(range(24))
    rng=random.Random(seed+1)
    draws={key:[] for key in ratios_all}
    for _ in range(10000):
        indexes=[start+rng.randrange(6) for start in range(0,24,6) for _ in range(6)]
        for key,value in ratios(indexes).items():
            draws[key].append(value)
    result=dict(ratios_all)
    for key,values in draws.items():
        values.sort()
        result[key+"_interval95"]=[values[250],values[9749]]
    if "speedup" in result:
        lo,hi=result["speedup_interval95"]
        result["speedup_percent"]=(result["speedup"]-1)*100
        result["speedup_percent_interval95"]=[(value-1)*100 for value in (lo,hi)]
        result["assessment"]="speedup" if lo>1 else "slowdown" if hi<1 else "inconclusive"
    else:
        lo,hi=result["new_ratio_interval95"]
        result["assessment"]="below C" if hi<1 else "above C" if lo>1 else "inconclusive against C parity"
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("action",choices=("plan","run"))
    for key in ("repo","previous","candidate","control","strict-kernel","out"):
        p.add_argument("--"+key,type=lambda arg:Path(arg).resolve(),required=True)
    p.add_argument("--case",choices=("3mm","doitgen","gemm","durbin","gramschmidt","deriche"),default="3mm")
    p.add_argument("--lane",choices=("whole","kernel","prepared"),required=True)
    p.add_argument("--phase",choices=("screen","confirm"),required=True)
    args=p.parse_args()
    if args.case=="gramschmidt" and args.lane!="whole":
        p.error("Gram–Schmidt is qualified for --lane whole")
    if args.lane=="prepared" and args.case not in ("durbin","deriche"):
        p.error("the prepared ordinary-entry lane currently has complete Durbin and Deriche controls")
    workers,fingerprints,expected,values,validation=setup(args)
    roles,seed,schedule=order(args.case,args.lane,args.phase)
    whole=args.lane=="whole"
    fixed={"schema":"mech.polybench.automatic-storage-timing-plan.v1","case":args.case,"phase":args.phase,"lane":args.lane,
           "hashes":fingerprints,"actors":{role:workers[role] for role in roles},"seed":seed,"schedule":schedule,
           "holdout_observations":0,"blocks":24,"fresh_process_per_observation":True,"warmups_per_process":1,
           "cache_flush_bytes":32770*1024,
           "boundary":("Complete ordinary calls: charge output/temporary storage preparation, compute and final cleanup. "
                       "Inputs are already available; restore any mutable input before matched cache preparation. Validate live-outs between computation and cleanup outside both timers."
                       if whole else "Complete numerical kernel: the candidate direct entry performs current-geometry checks and compiler-generated scratch planning on every invocation; only the input and visible destination are ready externally. Published pinned C begins with all upstream buffers prepared. Validation excluded."),
           "estimand":("previous whole/C whole and new whole/C whole; previous whole/new whole speedup" if whole else
                       "candidate direct / pinned kernel C; absolute ratio only"),
           "uncertainty":"10,000 joint block bootstrap draws stratified by four balanced six-block epochs; percentile 95% limits",
           "calls_timed":0}
    if args.lane=="prepared":
        fixed["boundary"]="One complete ordinary mech_compact_closed_v2 call on a prepared packet, system heap and result descriptor. Source-required storage, allocation, numerical work and owned output construction are inside. Input setup, inspection and release are outside. Compare to the published strict C kernel with its returned y storage ready and recurrence scratch local to the kernel."
        fixed["estimand"]="previous prepared ordinary / pinned kernel C and candidate prepared ordinary / pinned kernel C; previous/candidate speedup"
    if args.case=="deriche" and args.lane=="prepared":
        fixed["boundary"]="One complete ordinary mech_compact_closed_v2 call with prepared input, heap and result descriptor, including its internal allocation and returned owned matrix. Strict C times all four recursive filters, both image combines and coefficient computation with imgIn, imgOut, y1 and y2 prepared outside."
    out=args.out
    if args.action=="plan":
        out.mkdir(parents=True,exist_ok=False)
        write(out/"plan.json",fixed)
        print(out/"plan.json")
        return
    require(read(out/"plan.json")==fixed,"campaign differs from its frozen actor/schedule plan")
    env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
    samples={role:[] for role in roles}
    with (out/"observations.jsonl").open("x") as obs:
        for block,sequence in enumerate(schedule):
            for position, role in enumerate(sequence):
                prefix=f"{block:02}-{position}-{role}"
                stdout,stderr=(out/(prefix+ext) for ext in (".stdout",".stderr"))
                with stdout.open("xb") as o,stderr.open("xb") as e:
                    subprocess.run(workers[role],cwd=args.repo,env=env,stdout=o,stderr=e,timeout=180,check=True)
                message=stdout.read_text()
                if role=="pinned-c":
                    entry=json.loads(message.splitlines()[-1])
                    seconds,=entry["samples_seconds"]
                    require(len(entry["values"])==len(values) and all(math.isfinite(v)
                            and math.isclose(v,w,rel_tol=1e-10,abs_tol=1e-9)
                            for v,w in zip(entry["values"],values)), "pinned C output mismatch")
                    liveout=hashlib.sha256(b"".join(struct.pack(">d",v) for v in entry["values"])).hexdigest()
                else:
                    result=validation(message,len(values),True)
                    want=expected[role]
                    require(all(record[k]==want[k] for record in result.values() for k in KEYS),
                            f"actual or warm {role} result differs from untimed qualification")
                    require(sum(line.startswith("sample ") for line in message.splitlines())==1,"missing or repeated sample")
                    seconds=result["actual"]["seconds"]
                    liveout=want["liveout_sha256"]
                require(math.isfinite(seconds) and seconds>0,"invalid sample")
                samples[role].append(seconds)
                print(json.dumps({"block":block,"position":position,"actor":role,"seconds":seconds,
                                  "validated_liveout_sha256":liveout,"stdout_sha256":sha(stdout),"stderr_sha256":sha(stderr)}),
                      file=obs,flush=True)
    result={"schema":"mech.polybench.automatic-storage-timing.v1","complete":True,"case":args.case,"phase":args.phase,
            "lane":args.lane,"boundary":fixed["boundary"],"plan_sha256":sha(out/"plan.json"),
            "observations_sha256":sha(out/"observations.jsonl"),"counts":{role:len(v) for role,v in samples.items()},
            "holdout_observations":0,**summarize(samples,roles,seed)}
    archive=out/"evidence.tar.gz"
    with tarfile.open(archive,"x:gz",compresslevel=6) as tar:
        for f in sorted(out.iterdir()):
            if f.suffix in (".json",".jsonl",".stdout",".stderr"):
                tar.add(f,arcname="timing/"+f.name)
        for role,folder in [("previous",args.previous),("candidate",args.candidate)]:
            tar.add(folder/"qualification.json",arcname=role+"/qualification.json")
            for form in ("original","decoded"):
                tar.add(folder/form/"entry.o",arcname=f"{role}/{form}/entry.o")
            tar.add(folder/"original/score",arcname=role+"/original/score")
            if args.lane=="prepared":
                tar.add(folder/"original/score-prepared",arcname=role+"/original/score-prepared")
            if args.case=="gramschmidt":
                tar.add(folder/"original/gram_oracle.rs",arcname=role+"/original/gram_oracle.rs")
            if args.case=="deriche":
                for form in ("original","decoded"):
                    for support in ("deriche_oracle.rs","deriche_feedback.rs","deriche_edges.rs","edges.stdout"):
                        tar.add(folder/form/support,arcname=f"{role}/{form}/{support}")
            if args.case=="durbin":
                tar.add(folder/"original/durbin_oracle.rs",arcname=role+"/original/durbin_oracle.rs")
        if args.lane=="kernel":
            tar.add(args.candidate/"original/score-raw",arcname="candidate/original/score-raw")
        for f in sorted(args.control.rglob("*")):
            if f.is_file(): tar.add(f,arcname="c-control/"+f.relative_to(args.control).as_posix())
        tar.add(args.strict_kernel,arcname="c-kernel/pinned-"+args.case)
        tar.add(Path(__file__),arcname="scripts/"+Path(__file__).name)
        tar.add(args.repo/"scripts/qualify-polybench-compact-call.py",arcname="scripts/qualify-polybench-compact-call.py")
        tar.add(args.repo/"hosts/gpu/tests/fixtures/polybench"/(args.case+".mec"),arcname=args.case+".mec")
    result["evidence"]={"path":archive.name,"sha256":sha(archive),"bytes":archive.stat().st_size}
    write(out/"result.json",result)
    print(json.dumps({k:v for k,v in result.items() if k.endswith(("ratio","interval95")) or k in ("assessment","speedup_percent")},indent=2))

if __name__=="__main__":
    main()
