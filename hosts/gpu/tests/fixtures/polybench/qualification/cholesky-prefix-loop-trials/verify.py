"""Recompute the recorded matched ratios and verify exact actors without timing."""
from pathlib import Path
from random import Random
import hashlib
import json
import math
import runpy
import tarfile

root = Path(__file__).resolve().parent
def read(f):
    return json.loads((root/f).read_bytes())
def hash_bytes(data):
    return hashlib.sha256(data).hexdigest()
def sha(f):
    return hash_bytes((root/f).read_bytes())

assert all(sha(file)==digest for file,digest in read("files.json").items())
expected_actors=set(read("actors.json"))
with tarfile.open(root/"actors.tar.gz","r|gz") as archive:
    found=set()
    for member in archive:
        assert member.isfile() and member.name.startswith("by-sha256/")
        digest=member.name.split("/")[-1]
        assert digest not in found and hash_bytes(archive.extractfile(member).read())==digest
        found.add(digest)
    assert found==expected_actors
stats=runpy.run_path(str(root/"source/campaign.py"))
validator = runpy.run_path(str(root/"source/qualify-polybench-compact-call.py"))["validation"]
expected = read("source/expected.json")
total=0
for f in sorted(root.glob("comparisons/**/plan.json")):
    plan=json.loads(f.read_bytes())
    assert all(not key.startswith("holdout") for key in plan["stages"])
    for stage, spec in plan["stages"].items():
        base=f.parent/stage
        result=json.loads((base/"result.json").read_bytes())
        raw=(base/"observations.jsonl").read_bytes()
        assert result["plan_sha256"] == hash_bytes(f.read_bytes())
        if not spec["scope"]:
            assert result["coverage"]==result["observations"]==0 and not raw
            continue
        assert result["observations_sha256"] == hash_bytes(raw)
        case,=spec["scope"]
        actors=plan["actors"][spec["lane"]][case]
        samples={case:{role:[] for role in "ABC"}}
        lines=iter(raw.splitlines())
        with tarfile.open(base/"processes.tar.gz") as processes:
            for block in spec["schedule"]:
                assert block["cases"] == [case]
                for role in block["order"]:
                    event=json.loads(next(lines))
                    assert (event["actor"],event["case"],event["block"]) == (role,case,block["block"])
                    actor = actors[role]
                    assert event["binary_sha256"] in expected_actors
                    assert event["binary_sha256"] == actor["sha256"]
                    prefix=f"{block['block']:02}-{case}-{role}"
                    std=processes.extractfile(prefix+".stdout").read()
                    assert hash_bytes(std)==event["stdout_sha256"]
                    assert not processes.extractfile(prefix+".stderr").read()
                    if role == "C" and spec["lane"] == "entry":
                        data=json.loads(std.splitlines()[-1])
                        (seconds,)=data["samples_seconds"]
                        assert len(data["values"]) == len(expected[case])
                        assert all(math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-9)
                                   for a,b in zip(data["values"],expected[case]))
                    else:
                        result_values=validator(std.decode(),len(expected[case]),True)
                        seconds=result_values["actual"].pop("seconds")
                        assert all(all(v[k]==value for k,value in actor["expected"].items())
                                   for v in result_values.values())
                    assert math.isfinite(seconds) and seconds > 0
                    assert seconds == event["seconds"]
                    samples[case][role].append(seconds)
                    total+=1
        assert next(lines,None) is None
        obtained=stats["estimate"](samples,[case],Random(spec["seed"]+1),False)
        assert all(result[k]==v for k,v in obtained.items())
print(f"Verified the archived actors, matched ratios and intervals for {total} optimization observations.")
