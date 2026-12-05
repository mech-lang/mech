#!/usr/bin/env python3
"""Matched independent compiler comparisons using the validated A1 compact system entry."""
import argparse
import hashlib
import importlib.util
import itertools
import json
import math
import os
from pathlib import Path
import platform
import random
import statistics
import subprocess
import time

ROLES = ("A", "B", "C")
STAGES = ("screen", "confirm", "milestone", "holdout")
LANE = "compact-system-entry"

def fail(condition, message):
    if not condition:
        raise ValueError(message)

def read(path):
    return json.loads(Path(path).read_text())

def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def pin(path):
    path = Path(path).resolve()
    return {"path": str(path), "sha256": sha(path)}

def verified(item):
    path = Path(item["path"])
    fail(sha(path) == item["sha256"], f"pinned content changed: {path}")
    return path

def save(path, value):
    with path.open("x") as stream:
        print(json.dumps(value, indent=2, allow_nan=False), file=stream)

def module(path):
    spec = importlib.util.spec_from_file_location("compact_call", path)
    tool = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tool)
    return tool

def seed(study, stage):
    return int.from_bytes(hashlib.sha256((study+"/"+stage+"/b-compact-v1").encode()).digest()[:8], "big")

def schedule(study, stage, names):
    rng = random.Random(seed(study, stage))
    orders = list(itertools.permutations(ROLES))
    return [
        {"block": epoch*6+index, "order": "".join(order), "cases": rng.sample(names, len(names))}
        for epoch in range(4) for index, order in enumerate(rng.sample(orders, len(orders)))
    ]

def tree_hash(folder):
    h = hashlib.sha256()
    for path in sorted(folder.rglob("*.rs")):
        h.update(path.relative_to(folder).as_posix().encode() + b"\0" + sha(path).encode() + b"\n")
    return h.hexdigest()

def checked_call(record, shapes, count):
    fail(set(record) >= {"actual","warm"}, "qualification has missing invocations")
    for result in record.values():
        fail(result["status"] == 0 and result["cells"] == count and result["shapes"] == shapes,
             "live-out qualification differs from the fixed MINI case")
        fail("seconds" not in result, "use untimed validation in the scoring-qualification manifest")
    fail(record["actual"]["liveout_sha256"] == record["warm"]["liveout_sha256"], "warm and actual live-outs differ")

def inventory(paths, compiler, tool, cases, shapes, include):
    actors, qualifications = {}, []
    for item in paths:
        path = item.resolve() / "qualification.json"
        q = read(path)
        fail(q["lane"] == LANE and q["compiler_sha256"] == compiler["sha256"], "unbound qualification compiler/lane")
        fail(q["worker_source_sha256"] == sha(tool.WORKER), "different A1 measured-call wrapper")
        qualifications.append(pin(path))
        for name, row in q["cases"].items():
            if name not in include:
                continue
            forms = {}
            for form in ("original","decoded"):
                rec = row[form]
                folder = path.parent/name/form
                checked_call(rec["calls"], shapes[name]["output_shapes"], len(cases[name]["expected"]))
                fail(rec["source_sha256"] == cases[name]["mech_sha256"] == sha(tool.FIXTURE/(name+".mec")), "changed source")
                fail(sha(folder/"main.rs") == q["worker_source_sha256"], "different wrapper source")
                obj, worker, meta = [pin(folder/f) for f in ("entry.o","worker","entry.metadata.json")]
                fail((obj["sha256"],worker["sha256"],meta["sha256"]) ==
                     (rec["object_sha256"],rec["worker_sha256"],rec["metadata_sha256"]), "unbound worker/object/metadata")
                metadata = read(meta["path"])
                fail(metadata["symbol"] == "mech_compact_closed_v2" and metadata["concrete_heap_context"]
                     and not metadata["phase_observer"] and "source_work" not in metadata, "instrumented or wrong entry")
                forms[form] = {"object":obj,"worker":worker,"metadata":meta,"source_sha256":rec["source_sha256"],
                               "packets_sha256":sha(folder/"packets.rs"),"runtime_sha256":tree_hash(folder/"compact_runtime"),
                               "link":rec["link"],"qualified":rec["calls"]}
            fail(forms["original"]["qualified"]["actual"]["liveout_sha256"] == forms["decoded"]["qualified"]["actual"]["liveout_sha256"],
                 "source and bytecode-dispatched results differ")
            if name in actors:
                for form, actor in forms.items():
                    bound = actors[name][form]
                    fail(all(actor[key]["sha256"] == bound[key]["sha256"] for key in ("object","worker","metadata"))
                         and all(actor[key] == bound[key] for key in ("source_sha256","packets_sha256","runtime_sha256","link","qualified")),
                         "duplicate requalifications must preserve the original binding")
            else:
                actors[name] = forms
    fail(set(actors) == set(include), "incomplete qualification for fixed inventory")
    return {"compiler": compiler,"qualification":qualifications,"cases":actors}

def arm_inputs(args, previous=None):
    if previous is None:
        fail(args.a_driver and args.b_driver and args.a_qualification and args.b_qualification, "specify both driver and qualification pairs")
    arms = {}
    for role, driver, folders in (("A",args.a_driver,args.a_qualification),("B",args.b_driver,args.b_qualification)):
        if previous:
            bindings = previous[role]
            compiler = bindings["compiler"]
            verified(compiler)
            if driver:
                fail(pin(driver)["sha256"] == compiler["sha256"], "frozen compiler changed")
            roots = [verified(item).parent for item in bindings["qualification"]]
        else:
            compiler = pin(driver)
            roots = []
        for folder in folders or []:
            if folder.resolve() not in roots:
                roots.append(folder.resolve())
        arms[role] = (compiler, roots)
    return arms

def actors_for(names, arms, c_dir, c_pins):
    match = {}
    for name in names:
        previous,candidate = (arms[role]["cases"][name]["original"] for role in ("A","B"))
        for arm in (previous, candidate):
            for key in ("worker", "object", "metadata"):
                verified(arm[key])
        fail(previous["qualified"]["actual"]["liveout_sha256"] == candidate["qualified"]["actual"]["liveout_sha256"],
             f"{name}: compared compiler arms have different live-out bits")
        for key in ("runtime_sha256","packets_sha256","link"):
            fail(previous[key] == candidate[key], f"{name}: compiler comparison has different {key}")
        c = pin(c_dir/name)
        fail(c["sha256"] == c_pins[name+"-mini"]["c_binary_sha256"], f"{name}: strict C fingerprint differs")
        match[name] = {"A":previous,"B":candidate,"C":c}
    return match

def actor_manifest(match):
    return {name: {role: (row[role]["sha256"] if role == "C" else
                    {"worker":row[role]["worker"]["sha256"],"object":row[role]["object"]["sha256"]})
                   for role in ROLES} for name,row in match.items()}

def fingerprint(repo):
    return subprocess.check_output(["git","rev-parse","HEAD"],cwd=repo,text=True).strip()

def describe(args, state, split):
    intent = read(args.intent)
    if args.component:
        intent = intent[args.component]
    expected = intent["expected_changed_optimization"]
    fail(intent["study"] and intent["physical_work_hypothesis"] and len(set(expected)) == len(expected)
         and set(expected) <= set(split["optimization"]), "invalid compiler candidate intent")
    fail(intent.get("selection_input") == "optimization15 only", "incorrect selection population")
    state.mkdir(parents=True, exist_ok=False)
    fixture = args.repo / "hosts/gpu/tests/fixtures/polybench"
    references = ("optimization-protocol.json", "cases.json", "baseline-m3-mini.json",
                  "training-experiments/r233-compact-polybench-qualification.json")
    save(state/"intent.json", {**intent, "references":[pin(fixture/name) for name in references],"validation_script":pin(args.repo/"scripts/qualify-polybench-compact-call.py"),
         "worker_source":pin(args.repo/"scripts/polybench_compact/worker.rs"),"runner":pin(__file__),
         "lane":LANE,"cache_bytes":32770*1024,"fresh_processes":True,
         "stage_scopes":{"screen":"changed optimization objects","confirm":"same changed objects, independent new blocks",
             "milestone":"complete optimization15 once for the selected assembly","holdout":"complete holdout15 after hashed freeze, aggregate only"},
         "estimator":"24 blocks, 4 epochs; each epoch includes all 6 orders. Ratio of per-actor medians, equal-weight geometric mean. Paired 10,000-draw bootstrap resamples triples within each epoch using shared indices across cases.",
         "seeds":{stage:seed(intent["study"],stage) for stage in STAGES},
         "timer":"exactly one complete unobserved mech_compact_closed_v2 call; prepared system heap, input restoration, cache preparation, live-out inspection and final cleanup outside",
         "created_unix":time.time(),"observations":0})

def estimate(samples, names, rng, aggregate_only):
    def point(indices):
        rows={}
        for name in names:
            a,b,c = [statistics.median(samples[name][r][i] for i in indices) for r in ROLES]
            rows[name] = (a/c,b/c,a/b)
        return rows
    def group(rows, key):
        return math.exp(statistics.mean(math.log(row[key]) for row in rows.values()))
    raw = point(range(24))
    distr = []
    individual = {n:[] for n in names} if not aggregate_only else {}
    for _ in range(10000):
        picks = [6*epoch+rng.randrange(6) for epoch in range(4) for _ in range(6)]
        rows=point(picks)
        distr.append(group(rows,2))
        for name in individual:
            individual[name].append(rows[name][2])
    def stats(ratios, draws):
        draws.sort()
        return dict(previous_ratio=ratios[0],new_ratio=ratios[1],speedup_percent=100*(ratios[2]-1),
                    speedup_interval95=[draws[250],draws[9749]])
    result={"aggregate":stats([group(raw,k) for k in range(3)],distr)}
    if individual:
        result["programs"]={n:stats(raw[n],individual[n]) for n in sorted(names,key=lambda name:-raw[name][1])}
    return result

def run_stage(state, stage, intent, binding, tool, cases, split, freeze=None):
    active = freeze if stage == "holdout" else binding
    arms = active["arms"]
    for arm in arms.values():
        verified(arm["compiler"])
        for item in arm["qualification"]:
            verified(item)
    verified(intent["validation_script"])
    verified(intent["worker_source"])
    verified(intent["runner"])
    names = split["holdout"] if stage == "holdout" else split["optimization"] if stage == "milestone" else binding["changed"]
    strict=Path(binding["strict_c"])
    c_pins=read(tool.FIXTURE/"baseline-m3-mini.json")["runs"]
    match=actors_for(names,arms,strict,c_pins)
    if stage == "holdout":
        fail(actor_manifest(match) == freeze["holdout_actors"], "holdout actor hashes differ after freeze")
    folder = state/stage
    folder.mkdir()  # Each prospective stage can execute only once in this campaign.
    plan = {"stage":stage,"lane":LANE,"scope":names,"intent":pin(state/"intent.json"),"binding":pin(state/"binding.json"),
        "actor_hashes":actor_manifest(match),"seed":intent["seeds"][stage],
        "schedule":schedule(intent["study"],stage,names) if names else [],"blocks":24,
        "platform":platform.platform(),"start_unix":time.time(),"start_load":os.getloadavg(),
        "repo_head_before_execution":fingerprint(tool.ROOT)}
    if stage=="holdout":plan["freeze"]=pin(state/"freeze.json")
    save(folder/"plan.json",plan)
    if not names:
        save(folder/"result.json",{"stage":stage,"plan":pin(folder/"plan.json"),"scope":[],
            "observations":0,"aggregate":None,"assessment":"No changed optimization Object. No timing campaign was executed."})
        return
    env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
    samples={n:{r:[] for r in ROLES} for n in names}
    nobs=0
    with (folder/"observations.jsonl").open("x") as log:
        for block in plan["schedule"]:
            for name in block["cases"]:
                for position,role in enumerate(block["order"]):
                    info=match[name][role]
                    binary=info if role=="C" else info["worker"]
                    args=[binary["path"],"1" if role=="C" else "sample"]
                    run=subprocess.run(args,cwd=tool.ROOT,env=env,capture_output=True,timeout=180)
                    if run.returncode:
                        (folder/"failure.stderr").write_bytes(run.stderr)
                        (folder/"failure.stdout").write_bytes(run.stdout)
                        run.check_returncode()
                    if role=="C":
                        raw=json.loads(run.stdout.splitlines()[-1])
                        values=cases[name]["expected"]
                        fail(len(raw["values"])==len(values) and all(math.isfinite(v) and math.isclose(v,c,rel_tol=1e-10,abs_tol=1e-9)
                             for v,c in zip(raw["values"],values)), f"{name}: strict C live-outs differ")
                        seconds,=raw["samples_seconds"]
                    else:
                        actual=tool.validation(run.stdout.decode(),len(cases[name]["expected"]),True)
                        seconds=actual["actual"].pop("seconds")
                        fail(actual==info["qualified"],f"{name}: timed invocation differs from qualification")
                    fail(math.isfinite(seconds) and seconds>0,"invalid sample")
                    samples[name][role].append(seconds)
                    row={"case":name,"block":block["block"],"position":position,"order":block["order"],
                        "actor":role,"seconds":seconds,"unix":time.time(),"load":os.getloadavg(),
                        "stdout_sha256":hashlib.sha256(run.stdout).hexdigest(),"stderr_sha256":hashlib.sha256(run.stderr).hexdigest()}
                    print(json.dumps(row),file=log,flush=True)
                    nobs+=1
    for row in match.values():
        for role,info in row.items():
            if role == "C":
                verified(info)
            else:
                verified(info["worker"])
                verified(info["object"])
    result=estimate(samples,names,random.Random(plan["seed"]+1),stage=="holdout")
    result.update(stage=stage,lane=LANE,count=len(names),observations=nobs,plan=pin(folder/"plan.json"),
                  raw=pin(folder/"observations.jsonl"),finish_unix=time.time(),finish_load=os.getloadavg())
    save(folder/"result.json",result)
    print(json.dumps(result["aggregate"]),flush=True)

def component_receipt(folder, lane):
    binding = read(folder/"binding.json")
    stages = {}
    for label in ("screen","confirm"):
        path = folder/label/"result.json"
        result = read(path)
        plan_path = verified(result["plan"])
        plan = read(plan_path)
        fail(plan["stage"] == label and plan["lane"] == lane and
             plan["scope"] == binding["changed"] and verified(plan["binding"]) == (folder/"binding.json").resolve(),
             "component confirmation is for another candidate, stage or group")
        if binding["changed"]:
            verified(result["raw"])
        fail(result["observations"] == 24*3*len(binding["changed"]), "incomplete changed-path stage")
        stages[label] = pin(path)
    return {"binding":pin(folder/"binding.json"),"expected":binding["expected"],"changed":binding["changed"],**stages}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action",choices=("declare","bind","screen","confirm","milestone","freeze","holdout"))
    parser.add_argument("--repo",required=True,type=Path)
    parser.add_argument("--out",required=True,type=Path)
    parser.add_argument("--intent",type=Path)
    parser.add_argument("--component",help="select an intent from the named intent file")
    parser.add_argument("--a-driver",type=Path)
    parser.add_argument("--b-driver",type=Path)
    parser.add_argument("--a-qualification",type=Path,action="append")
    parser.add_argument("--b-qualification",type=Path,action="append")
    parser.add_argument("--strict-c",type=Path)
    parser.add_argument("--scope-explanation",type=Path)
    parser.add_argument("--evidence",type=Path,action="append",default=[])
    parser.add_argument("--decision")
    parser.add_argument("--component-study",type=Path,action="append",
                        help="changed-group study included in assembled milestone (defaults to this study)")
    parser.add_argument("--candidate-commit")
    parser.add_argument("--candidate-build-receipt",type=Path,help="JSON from build recording source_commit and compiler_sha256")
    parser.add_argument("--freeze-sha256")
    args=parser.parse_args()
    args.repo=args.repo.resolve()
    state=args.out.resolve()
    tool=module(args.repo/"scripts/qualify-polybench-compact-call.py")
    split=read(tool.FIXTURE/"optimization-protocol.json")
    fail(len(split["optimization"])==len(split["holdout"])==15 and
         len(set(split["optimization"]+split["holdout"]))==30,"invalid fixed split")
    if args.action=="declare":
        fail(args.intent,"supply the candidate intent before assessing changed Objects")
        describe(args,state,split)
        return
    intent=read(state/"intent.json")
    verified(intent["runner"])
    for item in [intent["validation_script"],intent["worker_source"],*intent["references"]]:
        verified(item)
    cases={row["name"]:row for row in read(tool.FIXTURE/"cases.json")["cases"]}
    shapes=read(tool.FIXTURE/"training-experiments/r233-compact-polybench-qualification.json")["cases"]
    if args.action=="bind":
        fail(args.strict_c and args.evidence,"bind pinned C controls and a source/qualification or witness receipt")
        arms={r:inventory(folders,driver,tool,cases,shapes,split["optimization"])
              for r,(driver,folders) in arm_inputs(args).items()}
        strict=args.strict_c.resolve()
        c_pins=read(tool.FIXTURE/"baseline-m3-mini.json")["runs"]
        match=actors_for(split["optimization"],arms,strict,c_pins)
        changed=[n for n in split["optimization"] if match[n]["A"]["object"]["sha256"] != match[n]["B"]["object"]["sha256"]]
        decoded_changed=[name for name in split["optimization"] if
            arms["A"]["cases"][name]["decoded"]["object"]["sha256"] != arms["B"]["cases"][name]["decoded"]["object"]["sha256"]]
        workers_changed=[n for n in split["optimization"] if match[n]["A"]["worker"]["sha256"] != match[n]["B"]["worker"]["sha256"]]
        expected=intent["expected_changed_optimization"]
        if set(changed) != set(expected) or set(decoded_changed) != set(changed) or set(workers_changed) - set(changed):
            fail(args.scope_explanation and args.scope_explanation.stat().st_size>0,
                 f"Expected {expected}; observed original {changed} and decoded {decoded_changed}, workers {workers_changed}. Reconcile before timings.")
        save(state/"binding.json",{"intent":pin(state/"intent.json"),"arms":arms,"strict_c":str(strict),
             "optimization_actor_hashes":actor_manifest(match),"changed":changed,"changed_workers":workers_changed,"decoded_changed":decoded_changed,"expected":expected,
             "inventory_explanation":pin(args.scope_explanation) if args.scope_explanation else None,
             "evidence":[pin(x) for x in args.evidence],"calls_timed":0})
        print(json.dumps({"expected":expected,"changed":changed}))
        return
    binding=read(state/"binding.json")
    verified(binding["intent"])
    if binding["inventory_explanation"]:verified(binding["inventory_explanation"])
    for item in binding["evidence"]:verified(item)
    if args.action in ("screen","confirm","milestone"):
        if args.action=="confirm":
            screen=read(state/"screen/result.json")
            verified(screen["plan"])
            if "raw" in screen:verified(screen["raw"])
        if args.action=="milestone":
            components = [component_receipt(folder.resolve(),LANE) for folder in args.component_study or [state]]
            covered = {name for component in components for name in component["changed"]}
            fail(set(binding["changed"]) <= covered, "assembled changed path lacks a matched component confirmation")
            fail(args.decision and args.evidence,"state the optimization-only integration decision and included component evidence")
            all_names = split["optimization"] + split["holdout"]
            full = {r:inventory(folders,driver,tool,cases,shapes,all_names)
                    for r,(driver,folders) in arm_inputs(args,binding["arms"]).items()}
            for name in all_names:
                a,b = (full[r]["cases"][name]["original"]["qualified"]["actual"] for r in ("A", "B"))
                fail(a["liveout_sha256"] == b["liveout_sha256"], f"{name}: comparative live-outs differ at integration")
            all_qualified = {r:{"compiler":arm["compiler"], "qualification":arm["qualification"]}
                             for r,arm in full.items()}
            save(state/"selection.json",{"source":"optimization15 evidence only","decision":args.decision,
                "all_qualified":all_qualified,"qualified_forms_per_arm":2*len(all_names),
                "component_studies":components,
                "integration_evidence":[pin(x) for x in args.evidence],"holdout_observations":0})
        return run_stage(state,args.action,intent,binding,tool,cases,split)
    if args.action=="freeze":
        fail(args.decision and args.candidate_commit and args.evidence,"supply exact candidate commit, decision and evidence of implementation, build provenance, and qualification")
        selection=read(state/"selection.json")
        for item in selection["integration_evidence"]: verified(item)
        for component in selection["component_studies"]:
            for key in ("binding","screen","confirm"): verified(component[key])
        milestone=read(state/"milestone/result.json")
        verified(milestone["plan"])
        verified(milestone["raw"])
        fail(milestone["count"]==15 and milestone["observations"]==15*24*3,"incomplete optimization milestone")
        candidate_commit=subprocess.check_output(["git","rev-parse","--verify",args.candidate_commit+"^{commit}"],cwd=args.repo,text=True).strip()
        fail(args.candidate_commit==candidate_commit,"freeze requires full resolved candidate commit")
        fail(args.candidate_build_receipt, "supply the candidate compiler build receipt")
        build = read(args.candidate_build_receipt)
        fail(build["source_commit"] == candidate_commit and
             build["compiler_sha256"] == binding["arms"]["B"]["compiler"]["sha256"],
             "candidate compiler's recorded source revision or binary differs")
        all_names=split["optimization"]+split["holdout"]
        arms={r:inventory(folders,driver,tool,cases,shapes,all_names) for r,(driver,folders)
              in arm_inputs(args,selection["all_qualified"]).items()}
        c_pins=read(tool.FIXTURE/"baseline-m3-mini.json")["runs"]
        match=actors_for(all_names,arms,Path(binding["strict_c"]),c_pins)
        fail(actor_manifest({n:match[n] for n in split["optimization"]}) == binding["optimization_actor_hashes"],
             "optimization actors changed between selection and freeze")
        fail(not (state/"holdout").exists(),"holdout was already started")
        freeze={"schema":"mech.polybench.compact-system-entry-milestone-freeze.v1","lane":LANE,
            "candidate_commit":candidate_commit,"candidate_build_receipt":pin(args.candidate_build_receipt),"included_changes":intent["physical_work_hypothesis"],"decision":args.decision,
            "arms":arms,"holdout_actors":actor_manifest({n:match[n] for n in split["holdout"]}),
            "selection":pin(state/"selection.json"),"milestone":pin(state/"milestone/result.json"),
            "binding":pin(state/"binding.json"),"intent":pin(state/"intent.json"),"proof_and_build_provenance":[pin(x) for x in args.evidence],
            "plan":{"entry":"mech_compact_closed_v2","timer":intent["timer"],"cache_bytes":intent["cache_bytes"],"comparison":"fresh A/B/strict C",
                "scope":split["holdout"],"blocks":24,"seed":intent["seeds"]["holdout"],"schedule":schedule(intent["study"],"holdout",split["holdout"]),
                "statistic":intent["estimator"],"release":"aggregate only"},
            "holdout_observations_before_freeze":0,"created_unix":time.time()}
        save(state/"freeze.json",freeze)
        print("freeze",sha(state/"freeze.json"))
        return
    fail(args.freeze_sha256==sha(state/"freeze.json"),"supply the recorded freeze SHA-256 to release holdout timing")
    freeze=read(state/"freeze.json")
    for item in [freeze["candidate_build_receipt"],freeze["selection"],freeze["milestone"],freeze["binding"],freeze["intent"],*freeze["proof_and_build_provenance"]]:
        verified(item)
    fail(freeze["plan"]["schedule"]==schedule(intent["study"],"holdout",split["holdout"]),"frozen schedule differs")
    run_stage(state,"holdout",intent,binding,tool,cases,split,freeze)

if __name__=="__main__":
    main()
