#!/usr/bin/env python3
"""Audit the Durbin changed-group comparison and export its portable evidence."""
import argparse
from collections import Counter
import hashlib
import importlib.util
import itertools
import json
import math
from pathlib import Path
import random
import shutil
import subprocess
import tarfile

BASE = Path("/private/tmp/mech-polybench-optimization")
COMMIT = "cedade075f3ea8f839733e3e4d594aa2c98352f3"
REPO = Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
CAMPAIGN = BASE / "reflected-phase/verified-campaign"
STUDY = BASE / "b-stream-timing/study-reflected-verified-ordinary"
NAME = "durbin"


def sha(path):
    with Path(path).open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def read(path):
    return Path(path).read_text()


def data(path):
    return json.loads(read(path))


def write(path, obj):
    path.write_text(json.dumps(obj, indent=2, allow_nan=False) + "\n")


def copy(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, target)


def module(path):
    spec = importlib.util.spec_from_file_location(path.stem, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


def audit_order(schedule, rows):
    orders = {tuple(order) for order in itertools.permutations(schedule[0])}
    assert len(orders) == 6 and len(schedule) == 24 and len(rows) == 72
    for start in range(0, 24, 6):
        assert set(map(tuple, schedule[start:start+6])) == orders
    for (index, position, actor), row in zip(
        ((i, j, arm) for i, order in enumerate(schedule) for j, arm in enumerate(order)), rows, strict=True
    ):
        assert (row["block"], row["position"], row["actor"]) == (index, position, actor)
        assert math.isfinite(row["seconds"]) and row["seconds"] > 0
    return {actor: [r["seconds"] for r in rows if r["actor"] == actor] for actor in schedule[0]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=REPO)
    parser.add_argument("--campaign", type=Path, default=CAMPAIGN)
    parser.add_argument("--study", type=Path, default=STUDY)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    root, study, repo = args.campaign.resolve(), args.study.resolve(), args.repo.resolve()
    target = args.out.resolve()
    if target.exists():
        raise ValueError(f"Output already exists: {target}")
    binding = data(study / "binding.json")
    intent = data(study / "intent.json")
    # Read the exact measured runner. Later compiler experiments may already be in the checkout.
    primary_path = root / "pinned-runner/benchmark-polybench-automatic-storage.py"
    with tarfile.open(root/"whole-confirm/evidence.tar.gz") as archived:
        runner = archived.extractfile("scripts/" + primary_path.name).read()
    assert runner == subprocess.check_output(["git","show",f"{COMMIT}:scripts/{primary_path.name}"],cwd=repo)
    primary_path.parent.mkdir(exist_ok=True)
    if primary_path.exists():
        assert primary_path.read_bytes() == runner
    else:
        primary_path.write_bytes(runner)
    receipt = data(root/"build-receipt.json")
    assert receipt["source_commit"] == COMMIT
    assert receipt["compiler_sha256"] == binding["arms"]["B"]["compiler"]["sha256"]
    assert receipt["previous_compiler_sha256"] == binding["arms"]["A"]["compiler"]["sha256"]
    for evidence in binding["evidence"]:
        assert sha(evidence["path"]) == evidence["sha256"]
    generic_path = Path(intent["runner"]["path"])
    scoring, generic = module(primary_path), module(generic_path)
    assert sha(generic_path) == intent["runner"]["sha256"]
    assert all(binding[key] == [NAME] for key in ("expected", "changed", "decoded_changed", "changed_workers"))
    assert binding["calls_timed"] == intent["observations"] == 0
    source_paths = subprocess.check_output(["git","diff-tree","--no-commit-id","--name-only","-r",COMMIT],cwd=repo,text=True).splitlines()
    source_hashes = {}
    for name in source_paths:
        blob = subprocess.check_output(["git", "show", f"{COMMIT}:{name}"], cwd=repo)
        source_hashes[name] = hashlib.sha256(blob).hexdigest()
    assert source_hashes == receipt["source_hashes"]
    allq, c = {}, data(root / "control/qualification.json")
    assert c["calls_timed"] == 0 and c["changed_oracle"]["raw_sha256"] == sha(root / "control/changed.stdout")
    assert c["calls"]["actual"]["max_absolute_error"] == 0 and c["calls"]["actual"]["cells"] == 40
    prepared = []
    arm_pins = {}
    for key, role in (("previous","A"), ("candidate","B")):
        cfg = data(root / f"durbin-{key}/qualification.json")
        allq[key] = data(root / f"all-{key}/qualification.json")
        pin = binding["arms"][role]["compiler"]
        assert sha(pin["path"]) == cfg["compiler_sha256"] == allq[key]["compiler_sha256"] == pin["sha256"]
        assert cfg["changed_control"]["receipt_sha256"] == sha(root / "control/qualification.json")
        assert cfg["calls_timed"] == 0 and len(allq[key]["cases"]) == 30
        for form in ("original","decoded"):
            rec=cfg["forms"][form]
            assert rec["object_sha256"] == allq[key]["cases"][NAME][form]["object_sha256"]
            hashes=set()
            for change in rec["changes"].values():
                assert change["retry"]["liveout_sha256"] == change["warm"]["liveout_sha256"] == c["calls"]["actual"]["liveout_sha256"]
                assert all(v["max_absolute_error"]==0 and v["status"]==0 and v["cells"]==40 for v in change.values())
                hashes.add(change["changed"]["liveout_sha256"])
            assert len(hashes)==1
            prepared.extend(hashes)
        arm_pins[key] = {"driver":pin, "object":cfg["forms"]["original"]["object_sha256"],
                         "ordinary_cost_probe":cfg["forms"]["original"]["probe"]["whole"]["actual"]}
    assert len(set(prepared))==1
    for name in allq["previous"]["cases"]:
        liveouts = {r[f]["calls"][call]["liveout_sha256"] for q in allq.values() for r in [q["cases"][name]]
                    for f in ("original","decoded") for call in ("actual","warm")}
        assert len(liveouts)==1
    results = {}
    copylist = []
    stage_seeds = set()
    for phase in ("screen","confirm"):
        for lane in ("whole","prepared","system-prepared"):
            is_generic = lane=="system-prepared"
            src = study/phase if is_generic else root/f"{lane}-{phase}"
            plan, result = data(src/"plan.json"), data(src/"result.json")
            rows = [json.loads(s) for s in read(src/"observations.jsonl").splitlines()]
            if is_generic:
                assert plan["repo_head_before_execution"] == COMMIT and plan["scope"] == [NAME]
                assert plan["intent"]["sha256"] == sha(study/"intent.json") and plan["binding"]["sha256"] == sha(study/"binding.json")
                assert result["raw"]["sha256"] == sha(src/"observations.jsonl") and result["plan"]["sha256"] == sha(src/"plan.json")
                assert plan["actor_hashes"][NAME] == binding["optimization_actor_hashes"][NAME]
                assert plan["schedule"] == generic.schedule(intent["study"],phase,[NAME])
                assert all(r["case"]==NAME for r in rows)
                samples=audit_order([list(x["order"]) for x in plan["schedule"]],rows)
                recalculated=generic.estimate({NAME:samples},[NAME],random.Random(plan["seed"]+1),False)
                assert recalculated["aggregate"]==result["aggregate"] and recalculated["programs"]==result["programs"]
                stats=result["aggregate"]
            else:
                roles, seed, sched=scoring.order(NAME,lane,phase)
                assert (seed,sched)==(plan["seed"],plan["schedule"]) and sha(primary_path)==plan["hashes"]["harness_sha256"]
                assert result["observations_sha256"]==sha(src/"observations.jsonl") and result["plan_sha256"]==sha(src/"plan.json")
                assert result["holdout_observations"]==plan["holdout_observations"]==0 and result["counts"]==dict(Counter(r["actor"] for r in rows))
                assert result["evidence"]["sha256"]==sha(src/"evidence.tar.gz")
                samples=audit_order(plan["schedule"],rows)
                stats=scoring.summarize(samples,roles,seed)
                assert all(result[k]==v for k,v in stats.items())
                for r in rows:
                    assert r["validated_liveout_sha256"]==c["calls"]["actual"]["liveout_sha256"]
                    prefix=f"{r['block']:02}-{r['position']}-{r['actor']}"
                    for ext in ("stdout","stderr"):
                        assert sha(src/f"{prefix}.{ext}")==r[ext+"_sha256"]
                copylist.append((src/"evidence.tar.gz",Path(lane)/phase/"evidence.tar.gz"))
            assert plan["seed"] not in stage_seeds
            stage_seeds.add(plan["seed"])
            for name in ("plan.json","observations.jsonl","result.json"):
                copylist.append((src/name,Path(lane)/phase/name))
            results[lane+"/"+phase]={key:stats[key] for key in ("previous_ratio","new_ratio","speedup_percent","speedup_interval95")}
    for arm in ("previous","candidate"):
        for category in ("durbin","all"):
            copylist.append((root/f"{category}-{arm}/qualification.json",Path("qualification")/f"{category}-{arm}.json"))
    copylist.extend([(root/"build-receipt.json",Path("build-receipt.json")),(Path(binding["evidence"][0]["path"]),Path("qualification/source-work.json")),
                     (root/"score-all.sh",Path("score-all.sh")),(study/"binding.json",Path("system-prepared/binding.json")),(study/"intent.json",Path("system-prepared/intent.json")),
                     (generic_path,Path("system-prepared/campaign.py")),(root/"control/qualification.json",Path("qualification/strict-c.json")),
                     (root/"control/changed.stdout",Path("qualification/strict-c-changed.stdout")),
                     (root/"run-stage.sh",Path("run-stage.sh")),(Path(__file__),Path("verify-and-package.py"))])
    target.mkdir(parents=True)
    for source,dest in copylist:
        copy(source,target/dest)
    host_identity = {}
    for form in ("original","decoded"):
        folder_a = root/"durbin-previous"/form
        folder_b = root/"durbin-candidate"/form
        paths = ["main.rs","automatic.rs","durbin.rs","allocation_probe.rs","durbin_oracle.rs","packets.rs","inputs.json"] + [
            str(p.relative_to(folder_a)) for p in sorted((folder_a/"compact_runtime").rglob("*.rs"))]
        hashes = {name:sha(folder_a/name) for name in paths}
        assert all(sha(folder_b/name)==digest for name,digest in hashes.items())
        hosts = [data(root/f"durbin-{arm}/qualification.json")["forms"][form] for arm in ("previous","candidate")]
        choices = ("score_link","score-prepared_link","probe_link","probe-prepared_link")
        assert all(hosts[0][k] == hosts[1][k] for k in choices)
        host_identity[form] = {"identical_source_sha256":hashes,"link_arguments":{k:hosts[0][k] for k in choices}}
    write(target/"qualification/host-identity.json",host_identity)
    with tarfile.open(target/"qualification/change-validation.tar.gz","x:gz") as out:
        for arm in ("previous","candidate"):
            for form in ("original","decoded"):
                for f in sorted((root/f"durbin-{arm}"/form).glob("*.stdout")):
                    if "-changed." in f.name or "-check." in f.name:
                        out.add(f,arcname=f"{arm}/{form}/{f.name}")
    with tarfile.open(target/"system-prepared/actors.tar.gz","x:gz") as out:
        for arm in ("previous","candidate"):
            for name in ("entry.o","worker","entry.metadata.json","packets.rs","main.rs","call.stdout"):
                out.add(root/f"all-{arm}"/NAME/"original"/name,arcname=f"{arm}/{name}")
    write(target/"summary.json",{"schema":"mech.polybench.reflected-ordinary-timing.v1","candidate_source_commit":COMMIT,
        "candidate_changed_source_sha256":source_hashes,"compilers":arm_pins,"source_work_receipt_sha256":binding["evidence"][0]["sha256"],
        "changed_optimization_programs":[NAME],"programs_checked_per_compiler":30,"qualified_forms_per_compiler":60,
        "qualification_changed_oracle_output_sha256":prepared[0],"holdout_observations":0,"aggregate_optimization15_observations":0,
        "observations_per_stage":72,"total_observations":432,"results":results,
        "verification":"Validated 24 ordered and epoch-balanced triples per timing stage, checked all 432 rows, and reproduced reported ratios and 10,000-draw paired intervals from retained samples."})
    write(target/"files.json",{p.relative_to(target).as_posix():sha(p) for p in sorted(target.rglob("*")) if p.is_file()})
    print(target/"summary.json")

if __name__ == "__main__":
    main()
