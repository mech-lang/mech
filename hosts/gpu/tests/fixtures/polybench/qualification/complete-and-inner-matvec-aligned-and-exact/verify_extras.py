"""Verify the parity lists and cross-arm holdout identities from the qualified arm manifests."""
import hashlib
import json
import math
from statistics import geometric_mean, median
from pathlib import Path


def verify_extra(root):
    def read(name):
        return json.loads((root/name).read_bytes())
    parity = read("below-parity.json")
    opt = read("plan.json")
    fr = read("freeze.json")
    release = read("release.json")
    assert release["freeze_sha256"] == hashlib.sha256((root/"freeze.json").read_bytes()).hexdigest()
    assert len(release["preholdout_pushed_commit"]) == 40
    for group, plan in (("optimization",opt),("holdout",fr)):
        for lane in ("whole","entry","direct"):
            stage = group+"-"+lane
            stats = read(stage+"/result.json")
            programs = {}
            if stats["coverage"]:
                samples = {name: {role:[] for role in "ABC"} for name in plan["stages"][stage]["scope"]}
                for row in (root/stage/"observations.jsonl").read_text().splitlines():
                    x = json.loads(row)
                    samples[x["case"]][x["actor"]].append(x["seconds"])
                for name, observations in samples.items():
                    assert all(len(obs) == 24 for obs in observations.values())
                    a,b,c = [median(observations[role]) for role in "ABC"]
                    programs[name] = {"previous_ratio":a/c, "new_ratio":b/c}
            reported = parity[group][lane]
            assert set(programs)==set(plan["stages"][stage]["scope"])
            assert reported["population"]==len(plan["stages"][stage]["population"])
            assert reported["measured"]==len(programs)
            for key, field in (("previous","previous_ratio"),("current","new_ratio")):
                assert reported[key]=={n:r[field] for n,r in programs.items() if r[field] < 1.0}
    training = read("optimization-actor-identity.json")
    assert training["population"] == opt["stages"]["optimization-whole"]["scope"]
    for lane in ("whole","entry"):
        flags = [n for n in training["population"] if opt["actors"][lane][n]["A"]["sha256"] != opt["actors"][lane][n]["B"]["sha256"]]
        assert flags == training["changed"][lane] and set(flags) == set(opt["cases_with_changed_objects"])
    assert training["unchanged_whole_count"] == len(training["population"]) - len(training["changed"]["whole"])
    identity = read("holdout-actor-identity.json")
    arms = {r:read("qualification/"+r+"-arm.json") for r in "AB"}
    held = fr["stages"]["holdout-entry"]["scope"]
    assert identity["population"] == held
    for form in ("original","decoded"):
        def actor(role,n):
            return arms[role]["inventory"]["cases"][n][form]["object"]["sha256"]
        assert sum(actor("A",n)==actor("B",n) for n in held)==identity[f"identical_{form}_objects"]
    for lane in ("whole","entry"):
        actors = fr["actors"][lane]
        assert sum(actors[n]["A"]["sha256"]==actors[n]["B"]["sha256"] for n in held)==identity[f"identical_{lane}_executables"]
    transfer = root/"runtime-transfer"
    plan = read("runtime-transfer/plan.json")
    plan_pin = hashlib.sha256((transfer/"plan.json").read_bytes()).hexdigest()
    assert (transfer/"plan-sha256.txt").read_text().strip()==plan_pin
    assert plan["primary_freeze_sha256"]==release["freeze_sha256"]
    assert plan["calls_timed_before_freeze"]==0 and plan["same_compiler_objects_in_both_arms"]
    for stage, rules in plan["stages"].items():
        lane = rules["lane"]
        samples = {n:{r:[] for r in "ABC"} for n in rules["scope"]}
        assert sorted(samples)==sorted(held)
        result=read("runtime-transfer/"+stage+"/result.json")
        observations=(transfer/stage/"observations.jsonl").read_bytes()
        assert result["observations_sha256"]==hashlib.sha256(observations).hexdigest()
        assert result["plan_sha256"]==plan_pin and result["observations"]==1080
        for n in held:
            assert plan["actors"][lane][n]["B"]==fr["actors"][lane][n]["B"]
            assert plan["actors"][lane][n]["C"]==fr["actors"][lane][n]["C"]
        for observation in observations.splitlines():
            line = json.loads(observation)
            n, r = line["case"], line["actor"]
            assert plan["actors"][lane][n][r]["sha256"]==line["binary_sha256"]
            samples[n][r].append(line["seconds"])
        ratios={k:[] for k in ("previous_ratio","new_ratio")}
        for case, values in samples.items():
            assert all(len(a)==24 for a in values.values())
            base,current,c=(median(values[r]) for r in "ABC")
            for key,ratio in (("previous_ratio",base/c),("new_ratio",current/c)):
                ratios[key].append(ratio)
        assert all(math.isclose(geometric_mean(v),result["aggregate"][k],rel_tol=1e-14)
                   for k,v in ratios.items())
    print("Verified strict below-C winners, measured denominators, and holdout Object and worker identity.")


if __name__=="__main__":
    verify_extra(Path(__file__).resolve().parent)
