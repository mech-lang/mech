#!/usr/bin/env python3
"""Check immutable campaign evidence, then collect it without rerunning any timed actors."""
from collections import Counter
from pathlib import Path
from statistics import median
from itertools import permutations
from math import isfinite, isclose
import argparse, gzip, hashlib, json, random, shutil, subprocess, tarfile

HERE = Path(__file__).resolve().parent
ROOT = Path("/private/tmp/mech-polybench-optimization")
REPO = Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
COMMIT = "b6bddc5a8a0361e6ddf77608434c6650dccd491c"
CONTROL = ROOT / "gram-complete-control/control"
FORMS = ("original","decoded")
ARMS = ("previous","candidate")
STANDARD = "da3703a0a02a1dab716641386ff92abaee453d512907aaee7cde93e254b3652b"
CHANGED = "d811dbb081414c83d62396a87a29e25a571158a1f4311e9c8ba488092d6ffdd1"
read = lambda path: json.loads(Path(path).read_bytes())
def sha(path):
    return hashlib.file_digest(Path(path).open("rb"), "sha256").hexdigest()
def dump(path, obj):
    path.write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n")
def close(left,right):
    if isinstance(right,list):
        assert len(left)==len(right)
        for a,b in zip(left,right): close(a,b)
    else:
        assert isclose(left,right,rel_tol=1e-14), (left,right)

def checked_stdout(path, row):
    blocks, samples = {}, []
    for line in path.read_text().splitlines():
        tag,*fields=line.split()
        if tag=="call":
            name,status,origin=fields
            assert name in ("warm","actual") and name not in blocks and (status,origin)==("0","0")
            block=blocks[name]={"bits":bytearray(),"shapes":[]}
        elif tag=="shape": block["shapes"].append(list(map(int,fields)))
        elif tag=="word": block["bits"].extend(bytes.fromhex(fields[0]))
        elif tag=="verified": assert int(fields[0])==2100 and float(fields[1])==0
        elif tag=="sample": samples.append(float(fields[0]))
        else: raise ValueError(line)
    assert samples==[row["seconds"]] and set(blocks)=={"warm","actual"}
    for block in blocks.values():
        assert block["shapes"]==[[20,30],[30,30],[20,30]] and len(block["bits"])==16800
        assert hashlib.sha256(block["bits"]).hexdigest()==row["validated_liveout_sha256"]==STANDARD

def verify_stage(lane, phase):
    whole=lane=="whole"
    folder=HERE/(f"whole-{phase}" if whole else f"prepared/{phase}")
    planfile=folder/"plan.json"
    rawfile=folder/"observations.jsonl"
    plan,result=read(planfile),read(folder/"result.json")
    raw=[json.loads(s) for s in rawfile.read_text().splitlines()]
    roles=("previous","candidate","complete-c") if whole else ("A","B","C")
    if whole:
        assert result["complete"] and result["holdout_observations"]==0
        assert result["plan_sha256"]==sha(planfile) and result["observations_sha256"]==sha(rawfile)
        assert result["evidence"]["sha256"]==sha(folder/"evidence.tar.gz")
        recorded=result
    else:
        assert result["count"]==1 and result["observations"]==72
        assert result["plan"]["sha256"]==sha(planfile) and result["raw"]["sha256"]==sha(rawfile)
        frozen=read(HERE/f"prepared-{phase}-frozen.json")
        assert all(plan[k]==v for k,v in frozen.items())
        recorded=result["programs"]["gramschmidt"]
    schedule=[tuple(x if whole else x["order"]) for x in plan["schedule"]]
    assert len(raw)==72 and len(schedule)==24
    for first in range(0,24,6):
        assert sorted(schedule[first:first+6])==sorted(permutations(roles))
    values={r:[] for r in roles}
    for idx,row in enumerate(raw):
        block,position=divmod(idx,3)
        role=row["actor"]
        assert (row["block"],row["position"],role)==(block,position,schedule[block][position])
        assert isfinite(row["seconds"]) and row["seconds"]>0
        values[role].append(row["seconds"])
        if whole:
            stem=f"{block:02}-{position}-{role}"
            for suffix in ("stdout","stderr"):
                assert sha(folder/(stem+"."+suffix))==row[suffix+"_sha256"]
            checked_stdout(folder/(stem+".stdout"),row)
        else: assert row["case"]=="gramschmidt" and tuple(row["order"])==schedule[block]
    def ratios(indices):
        a,b,c=(median(values[r][i] for i in indices) for r in roles)
        return a/c,b/c,a/b
    estimates=ratios(range(24))
    rng=random.Random(plan["seed"]+1)
    draws=[[] for _ in estimates]
    for _ in range(10000):
        indices=[s+rng.randrange(6) for s in range(0,24,6) for _ in range(6)]
        for d,v in zip(draws,ratios(indices)): d.append(v)
    summary={}
    for name,estimate,draw in zip(("previous_ratio","new_ratio","speedup"),estimates,draws):
        draw.sort()
        summary[name]=estimate
        summary[name+"_interval95"]=[draw[250],draw[9749]]
    summary["speedup_percent"]=(estimates[2]-1)*100
    for key,value in summary.items():
        if key in recorded: close(recorded[key],value)
    if not whole:
        for key,value in result["aggregate"].items(): close(summary[key],value)
    lo,hi=summary["speedup_interval95"]
    summary.update(assessment="gain" if lo>1 else "loss" if hi<1 else "inconclusive",observations=72,seed=plan["seed"])
    return summary

def qualify():
    allq={a:read(HERE/f"all-{a}/qualification.json") for a in ARMS}
    work={a:read(HERE/f"work-{a}/report.json") for a in ARMS}
    bank={a:read(HERE/f"bank-{a}/evidence.json") for a in ARMS}
    whole={a:read(HERE/f"whole-{a}/qualification.json") for a in ARMS}
    assert len(allq["previous"]["cases"])==30 and set(allq["previous"]["cases"])==set(allq["candidate"]["cases"])
    keys=("status","origin","shapes","cells","liveout_sha256","max_absolute_error")
    for case in allq["previous"]["cases"]:
        reference=allq["previous"]["cases"][case]["original"]["calls"]["actual"]
        for a in ARMS:
            for form in FORMS:
                rec=allq[a]["cases"][case][form]
                assert all(rec["calls"][call][k]==reference[k] for call in ("warm","actual") for k in keys)
                assert reference["status"]==0 and isfinite(reference["max_absolute_error"])
    binding=read(HERE/"prepared/binding.json")
    assert read(HERE/"declared.json")["expected_changed_optimization"]==["gramschmidt"]
    for k in ("expected","changed","changed_workers","decoded_changed"): assert binding[k]==["gramschmidt"]
    c=read(CONTROL/"qualification.json")
    assert c["complete"] and c["calls_timed"]==0
    assert c["strict_kernel_sha256"]==sha(ROOT/"rebuilt-c/gramschmidt") and c["control_sha256"]==sha(CONTROL/"strict-complete")
    for phase in ("screen","confirm"):
        p=read(HERE/f"whole-{phase}/plan.json")
        assert p["hashes"]["complete_c"]==c["control_sha256"]
        assert p["hashes"]["c_qualification"]==sha(CONTROL/"qualification.json")
    rollback=read(HERE/"arithmetic-rollback/receipt.json")
    assert rollback["scenarios_sha256"]==sha(HERE/"arithmetic-rollback/scenarios.input")
    for form in FORMS:
        before=rollback["results"]["previous/"+form]["cases"]
        after=rollback["results"]["candidate/"+form]["cases"]
        for k in ("finite","late-overflow","retry"):
            assert all(before[k][x]==after[k][x] for x in ("status","shapes","cells","liveout_sha256","nonfinite"))
        assert [after[k]["admitted_transitions"] for k in ("finite","late-overflow","retry")]==[1,0,1]
        assert after["late-overflow"]["storage"]==before["late-overflow"]["storage"]
        assert after["late-overflow"]["nonfinite"]==21 and after["finite"]==after["retry"]
    for group in bank["candidate"]["cases"]:
        old=bank["previous"]["cases"][group]["trials"]
        new=bank["candidate"]["cases"][group]["trials"]
        assert len(old)==len(new)==10
        for trial in old:
            for k in ("status","shapes","cells","liveout_sha256","max_error"): assert old[trial].get(k)==new[trial].get(k)
        assert new["late-failure"]["status"]==[103425,26] and new["retry"]["status"]==[0,0]
    performance={}
    for a in ARMS:
        q=whole[a]
        assert q["complete"] and q["calls_timed"]==0
        compiler=q["compiler_sha256"]
        assert all(doc["compiler_sha256"]==compiler for doc in (allq[a],work[a],bank[a]))
        for form in FORMS:
            d=HERE/f"whole-{a}"/form
            r=q["forms"][form]
            for file,key in (("score","score_sha256"),("probe","probe_sha256"),("entry.o","object_sha256"),("entry.metadata.json","metadata_sha256")):
                assert sha(d/file)==r[key]
            for measured in ("score","probe"):
                changes=r["changes"][measured+"-whole-changed"]
                assert [changes[k]["liveout_sha256"] for k in ("warm","changed","retry")]==[STANDARD,CHANGED,STANDARD]
            orig=allq[a]["cases"]["gramschmidt"][form]
            data=HERE/f"all-{a}/gramschmidt"/form
            assert sha(data/"worker")==orig["worker_sha256"] and sha(data/"entry.o")==orig["object_sha256"]==r["object_sha256"]
            for phase in ("screen","confirm"):
                p=read(HERE/f"whole-{phase}/plan.json")["hashes"][a]
                assert p["receipt_sha256"]==sha(HERE/f"whole-{a}/qualification.json") and p["compiler_sha256"]==compiler
                assert p["forms"][form]["score_sha256"]==r["score_sha256"]
                pins=read(HERE/f"prepared/{phase}/plan.json")["actor_hashes"]["gramschmidt"]
                assert pins["C"]==c["strict_kernel_sha256"]
                assert pins["A" if a=="previous" else "B"]=={"worker":orig["worker_sha256"],"object":orig["object_sha256"]}
        records=work[a]["cases"]["gramschmidt"]
        original,decoded=(records[form+"-work"] for form in FORMS)
        assert original==decoded
        meta=read(HERE/f"work-{a}/gramschmidt/original-score/entry.metadata.json")
        physical=q["forms"]["original"]["probe"]["whole"]["actual"]
        performance[a]={"compiler_sha256":compiler,"object_sha256":orig["object_sha256"],"source_work":original["heap_totals"],
            "emitted_copy_bytes":sum(s["emitted_copy_bytes"] for s in original["source_work"].values()),
            "admitted_projection_transitions":original["source_work"].get("48",{}).get("phase_calls",0),
            "system_allocation_requests":physical["system_allocations"],"system_allocated_bytes":physical["system_bytes"],
            "native_function_stack_bytes":meta["stack_bytes"],"native_function_code_bytes":meta["code_bytes"],
            "private_bank_offsets":[t["private_bank_offsets"] for t in meta.get("projection_transitions",[])]}
    assert [performance[a]["admitted_projection_transitions"] for a in ARMS]==[0,29]
    return performance

def package(dest, timings, work):
    dest.mkdir(parents=True,exist_ok=False)
    def copy(src,rel):
        out=dest/rel
        out.parent.mkdir(exist_ok=True,parents=True)
        shutil.copy2(src,out)
    for lane in ("whole","prepared"):
        for phase in ("screen","confirm"):
            src=HERE/(f"whole-{phase}" if lane=="whole" else f"prepared/{phase}")
            for name in ("plan.json","observations.jsonl","result.json"):
                copy(src/name,f"{lane}/{phase}/{name}")
            if lane=="whole":
                copy(src/"evidence.tar.gz",f"{lane}/{phase}/evidence.tar.gz")
            else:
                copy(HERE/f"prepared-{phase}-frozen.json",f"{lane}/{phase}/frozen.json")
    for filename in ("intent.json","binding.json"): copy(HERE/"prepared"/filename,"prepared/"+filename)
    for a in ARMS:
        for family,filename in (("all","qualification.json"),("whole","qualification.json"),("bank","evidence.json"),("work","report.json")):
            copy(HERE/f"{family}-{a}"/filename,f"qualification/{family}-{a}.json")
        for form in FORMS:
            for mode in ("work","score"):
                copy(HERE/f"work-{a}/gramschmidt"/f"{form}-{mode}"/"entry.metadata.json",f"qualification/emission/{a}-{form}-{mode}.json")
    copy(CONTROL/"qualification.json","qualification/strict-c.json")
    copy(HERE/"arithmetic-rollback/receipt.json","qualification/arithmetic-rollback.json")
    copy(HERE.parent/"build-qualified.log","tests/build-qualified.log")
    copy(HERE.parent/"projection-tests.log","tests/initial.log")
    final=HERE.parent/"projection-tests-final.log"
    assert final.is_file() and "test result: ok" in final.read_text() and "test result: FAILED" not in final.read_text()
    copy(final,"tests/final.log")
    copy(HERE.parent/"unsafe-final.log","tests/unsafe-boundaries.log")
    copy(HERE/"verify-published.py","verify-published.py")
    for file in ("declared.json","qualification-summary.json","run-stage.sh","qualify-and-plan.py","freeze-plans.py",Path(__file__).name):
        copy(HERE/file,file)
    with tarfile.open(dest/"prepared/actors.tar.gz","w:gz",compresslevel=2) as t:
        for a in ARMS:
            src=HERE/f"all-{a}/gramschmidt/original"
            for name in ("entry.metadata.json","entry.o","worker","main.rs","inputs.json","packets.rs","call.stdout","call.stderr","compact_runtime"):
                t.add(src/name,arcname=f"{a}/{name}")
        t.add(ROOT/"rebuilt-c/gramschmidt",arcname="c/strict-kernel")
        t.add(CONTROL/"raw-c",arcname="c/raw-c")
    with tarfile.open(dest/"qualification/native-witnesses.tar.gz","w:gz",compresslevel=2) as t:
        t.add(ROOT/"bank-qualification/check.py",arcname="witness/check.py")
        t.add(ROOT/"bank-qualification/host.rs",arcname="witness/host.rs")
        t.add(HERE/"arithmetic-rollback.py",arcname="witness/arithmetic-rollback.py")
        t.add(HERE/"arithmetic-rollback",arcname="witness/arithmetic-rollback")
        t.add(CONTROL,arcname="strict-c")
        for a in ARMS:
            for form in FORMS:
                for shape in ("mini","generic"):
                    d=HERE/f"bank-{a}"/shape/form
                    for name in ("execute.stdout","execute.stderr","entry.o","entry.metadata.json","scenarios.input","layout.rs"):
                        t.add(d/name,arcname=f"bank-{a}/{shape}/{form}/{name}")
                d=HERE/f"whole-{a}"/form
                for p in sorted(d.glob("*-whole-*.stdout")):
                    t.add(p,arcname=f"whole-{a}/{form}/{p.name}")
                for mode in ("work","score"):
                    d=HERE/f"work-{a}/gramschmidt/{form}-{mode}"
                    for name in ("run.stdout","run.stderr","entry.o"):
                        if (d/name).is_file(): t.add(d/name,arcname=f"work-{a}/{form}-{mode}/{name}")
    git=lambda *args:subprocess.check_output(["git","-C",str(REPO),*args])
    assert git("rev-parse",COMMIT).decode().strip()==COMMIT
    production=git("diff-tree","--no-commit-id","--name-only","-r",COMMIT).decode().splitlines()
    manifest={name:hashlib.sha256(git("show",COMMIT+":"+name)).hexdigest() for name in production}
    dump(dest/"source.json",{"candidate_source_commit":COMMIT,"changed_files_at_source_commit_sha256":manifest})
    dump(dest/"summary.json",{"schema":"mech.polybench.compact-transactional-projection.v1",
         "benchmark":"gramschmidt","compiler_source":COMMIT,"timings":timings,"physical_work":work,
         "timing_scope":"Single prospectively declared optimization case. Four independent stages, each 24 balanced triples and 72 observations. Zero holdout timing observations.",
         "validation_scope":"30 cases, two compiler versions, original and decoded, warm and actual calls. Independent aliases, changed inputs, late failure and retry on MINI and a 6 x 4 geometry, 40 native checks per version. Added finite, late-overflow and retry checks preserve all 2100 words.",
         "allocation_scope":"Source payload reservations and compiler-emitted copy counts come from separate source instrumentation. Allocation intercept counts measure complete calls. Function stack and code sizes are emitted static metadata. No procedure-level maximum RSS was measured.",
         "whole_boundary":"Ordinary Mech invocation includes input binding, result/heap construction, compute and cleanup. C mutates its bound A,R,Q in place and requires only scalar kernel locals. Both restore inputs before the measured region and verify all live outputs outside the timer.",
         "prepared_boundary":"Prepared compact ABI invocation with packets and heap ready versus the pinned upstream strict C kernel. Input restoration, validation and final reclamation are outside the kernel timer.",
         "raw_evidence":"Each whole archive retains the exact actor binaries, stdout/stderr and all samples. Prepared JSONL records every duration and stdout/stderr digest. The prepared runner retains individual stdout/stderr bodies only for untimed qualification."})
    build=ROOT/"bank-milestone/build.json"
    assert read(build)["source_commit"]==COMMIT and read(build)["compiler_sha256"]==work["candidate"]["compiler_sha256"]
    copy(build,"source-build.json")
    for log in (dest/"tests").glob("*.log"):
        log.with_suffix(".log.gz").write_bytes(gzip.compress(log.read_bytes(),mtime=0))
        log.unlink()
    copy(HERE/"README-publication.md","README.md")
    filelist={str(p.relative_to(dest)):sha(p) for p in sorted(dest.rglob("*")) if p.is_file()}
    dump(dest/"files.json",filelist)
    assert all(sha(dest/p)==h for p,h in read(dest/"files.json").items())
    print("Verified",len(filelist),"files in",dest)

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out",type=Path,help="New scratch destination, omitted to verify results only")
    args=parser.parse_args()
    work=qualify()
    timings={lane:{phase:verify_stage(lane,phase) for phase in ("screen","confirm")} for lane in ("whole","prepared")}
    assert len({r["seed"] for series in timings.values() for r in series.values()})==4
    print(json.dumps({"timings":timings,"physical_work":work},indent=2))
    if args.out: package(args.out,timings,work)
