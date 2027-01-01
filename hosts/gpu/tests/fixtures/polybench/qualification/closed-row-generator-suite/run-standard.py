#!/usr/bin/env python3
"""Pin, run and package the prepared-entry campaign selected by its separate declaration."""
import argparse,hashlib,json,os,random,runpy,shutil,subprocess,sys
from pathlib import Path
from itertools import permutations
D=Path(__file__).resolve().parent
R=D.parent
S=R.parents[1]
P=Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
T=S/"b-stream-timing/campaign.py"
A=S/"transactional-projection/reviewed/qualified-driver"
B=R/"deriche-qualified-driver"
ARMS={"previous":A,"candidate":B}
def env():
    return {k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
def read(path):return json.loads(path.read_bytes())
def sha(path):
    with path.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
def pin(path):return {"path":str(path),"sha256":sha(path)}
def write(path,x):
    with path.open("x") as f:json.dump(x,f,indent=2);f.write("\n")
def run(cmd):
    subprocess.run([sys.executable,*map(str,cmd)],cwd=P,check=True,env=env())
def campaign(stage,*args):run([T,stage,"--repo",P,"--out",D,*args])
def evidence(flags):return [p for f in flags for p in ("--evidence",Path(f).resolve())]
def schedule(stage,names):
    c=runpy.run_path(str(T));intent=read(D/"intent.json")
    return c["schedule"](intent["study"],stage,names)
def validate_qualified():
    q={a:read(D/f"all-{a}/qualification.json") for a in ARMS}
    for a,driver in ARMS.items():
        assert q[a]["compiler_sha256"]==sha(driver)
        assert len(q[a]["cases"])==30
    assert q["previous"]["worker_source_sha256"]==q["candidate"]["worker_source_sha256"]
    for name,v in q["previous"]["cases"].items():
        ref=v["original"]["calls"]["actual"]
        for arm in ARMS:
            for form in ("original","decoded"):
                r=q[arm]["cases"][name][form]
                assert r["source_sha256"]==v["original"]["source_sha256"]
                for call in ("warm","actual"):
                    x=r["calls"][call];assert x["status"]==0
                    for k in ("status","origin","cells","shapes","liveout_sha256","max_absolute_error"):assert x[k]==ref[k]
    return {"cases":30,"qualified_forms_per_arm":60,"calls_timed":0,"worker_source_sha256":q["previous"]["worker_source_sha256"],
            "source_and_decoded_output_agreement":"all 30 cases on both compilers, warm and actual",
            "qualifications":{arm:pin(D/f"all-{arm}/qualification.json") for arm in ARMS}}
def bind(extra):
    qual=validate_qualified()
    write(D/"fresh-qualification.json",qual)
    campaign("bind","--a-driver",A,"--b-driver",B,"--a-qualification",D/"all-previous","--b-qualification",D/"all-candidate",
             "--strict-c",S/"rebuilt-c",*evidence([R/"intent.json",D/"fresh-qualification.json",*extra]))
    manifest=read(D/"binding.json")
    assert manifest["expected"]==manifest["changed"]==manifest["decoded_changed"]==manifest["changed_workers"]==["deriche"]
    intent=read(D/"intent.json")
    splits=read(P/"hosts/gpu/tests/fixtures/polybench/optimization-protocol.json")
    for stage,names in (("screen",manifest["changed"]),("confirm",manifest["changed"]),("milestone",splits["optimization"])):
        plan={"stage":stage,"scope":names,"lane":intent["lane"],"blocks":24,"seed":intent["seeds"][stage],"schedule":schedule(stage,names),
              "actor_hashes":{n:manifest["optimization_actor_hashes"][n] for n in names},"intent":pin(D/"intent.json"),"binding":pin(D/"binding.json")}
        write(D/f"{stage}-frozen.json",plan)
def check_stage(stage):
    folder=D/stage;plan=read(folder/"plan.json");res=read(folder/"result.json")
    assert res["plan"]==pin(folder/"plan.json") and res["raw"]==pin(folder/"observations.jsonl")
    if stage!="holdout":
        declared=read(D/f"{stage}-frozen.json")
        assert all(plan.get(k)==v for k,v in declared.items()),"execution plan differs from freeze"
    rows=[json.loads(line) for line in (folder/"observations.jsonl").read_text().splitlines()]
    assert len(rows)==res["observations"]==3*24*len(plan["scope"])
    it=iter(rows)
    for epoch in range(4):
        assert sorted(x["order"] for x in plan["schedule"][epoch*6:epoch*6+6])==sorted("".join(x) for x in permutations("ABC"))
    for i,b in enumerate(plan["schedule"]):
        assert len(b["cases"])==len(set(b["cases"])) and set(b["cases"])==set(plan["scope"])
        for name in b["cases"]:
            for j,role in enumerate(b["order"]):
                row=next(it)
                assert (row["case"],row["block"],row["position"],row["order"],row["actor"])==(name,i,j,b["order"],role)
    print(f"Verified {stage} plan and {len(rows)} observation pins.",flush=True)
def freeze(decision,build,extra):
    b=read(build)
    assert b["compiler_sha256"]==sha(B)
    args=evidence([D/"fresh-qualification.json",build,*extra])
    campaign("freeze","--candidate-commit",b["source_commit"],"--candidate-build-receipt",build,"--decision",decision,*args)
    with (D/"frozen-sha256.txt").open("x") as f:f.write(sha(D/"freeze.json")+"\n")
def stage_driver(args):
    if args.stage=="candidate":
        assert B.is_file()
        run([P/"scripts/qualify-polybench-compact-call.py","--driver",B,"--out",D/"all-candidate"])
    elif args.stage=="bind":bind(args.evidence)
    elif args.stage=="optimization":
        assert args.decision_file
        decision=args.decision_file.read_text().strip();assert decision
        campaign("milestone","--decision",decision,*evidence([D/"fresh-qualification.json",*args.evidence]));check_stage("milestone")
    elif args.stage=="freeze":
        assert args.decision_file and args.build
        decision=args.decision_file.read_text().strip(); assert decision==read(D/"selection.json")["decision"]
        freeze(decision,args.build,args.evidence)
    elif args.stage=="holdout":
        frozen=(D/"frozen-sha256.txt").read_text().strip()
        assert frozen==sha(D/"freeze.json")
        campaign("holdout","--freeze-sha256",frozen);check_stage("holdout")
    elif args.stage in ("screen","confirm"):
        campaign(args.stage);check_stage(args.stage)

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("stage",choices=("candidate","bind","screen","confirm","optimization","freeze","holdout"))
    p.add_argument("--decision-file",type=Path);p.add_argument("--build",type=Path)
    p.add_argument("--evidence",action="append",type=Path,default=[])
    stage_driver(p.parse_args())
