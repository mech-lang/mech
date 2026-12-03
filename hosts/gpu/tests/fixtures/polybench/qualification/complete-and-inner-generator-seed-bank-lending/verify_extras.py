"""Verify the parity lists and cross-arm holdout identities from the qualified arm manifests."""
import hashlib
import json
from statistics import median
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
    def actor(role,n,form):
        return arms[role]["inventory"]["cases"][n][form]["object"]["sha256"]
    for form in ("original","decoded"):
        assert sum(actor("A",n,form)==actor("B",n,form) for n in held)==identity[f"identical_{form}_objects"]
    for lane in ("whole","entry"):
        actors = fr["actors"][lane]
        assert sum(actors[n]["A"]["sha256"]==actors[n]["B"]["sha256"] for n in held)==identity[f"identical_{lane}_executables"]
    transfer = read("holdout-storage.json")
    assert set(transfer) == {n for n in held if actor("A",n,"original") != actor("B",n,"original")}
    for role in "AB":
        qualified = read("qualification/" + role + "-entry.json")["cases"]
        for name, row in transfer.items():
            for form in ("original", "decoded"):
                receipt = qualified[name][form]
                assert receipt["object_sha256"] == row[role]["object_sha256"] == actor(role,name,form)
                assert receipt["calls"]["actual"]["storage"] == row[role]["actual_payload"]
    print("Verified strict below-C winners, measured denominators, holdout identities and payload counters.")


if __name__=="__main__":
    verify_extra(Path(__file__).resolve().parent)
