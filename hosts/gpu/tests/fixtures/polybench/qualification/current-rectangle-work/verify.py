"""Reconstruct rectangular-map correctness and payload totals from linked workers."""
import hashlib
import json
from pathlib import Path
import re
import tarfile

root=Path(__file__).resolve().parent
def load(name):
    return json.loads((root/name).read_bytes())
def sha(data):
    return hashlib.sha256(data).hexdigest()
shapes=load("shape-witness.json")
nominal=load("nominal-correlation.json")
build=load("qualified-compiler.json")
scope=load("optimization-scope.json")
assert shapes["timed_calls"]==scope["timing_observations"]==build["holdout_timing_observations"]==0
assert set(scope["changed"]["object"]) == {"correlation"}
assert all(arm["source_and_decoded_programs"]==30 for arm in scope["qualifications"].values())
assert sha((root/"shape-witness.json").read_bytes())==build["source_witness_sha256"]
assert sha((root/"nominal-correlation.json").read_bytes())==build["nominal_work_sha256"]
assert sha((root/"optimization-scope.json").read_bytes())==build["scope_sha256"]
with tarfile.open(root/"raw.tar.gz","r:gz") as archive:
    raw={m.name:archive.extractfile(m).read() for m in archive.getmembers() if m.isfile()}
assert {k:sha(v) for k,v in raw.items()}==load("raw-members.json")
assert sha(raw["source/measured-source.patch"])==build["source_patch_sha256"]
assert sha(raw["source/native-tests.log"])==build["release_tests"]["sha256"]
passed=re.search(r"test result: ok\. (\d+) passed; (\d+) failed",raw["source/native-tests.log"].decode())
assert [int(n) for n in passed.groups()]==[build["release_tests"]["passed"],build["release_tests"]["failed"]]==[106,0]
assert set(shapes["forms"])=={kind+"/"+form for kind in ("exclusive","inclusive") for form in ("original","decoded")}
scenarios=0
for group,arms in shapes["forms"].items():
    kind,form=group.split("/")
    a,b=(arms[role]["checks"] for role in "AB")
    for role,info in arms.items():
        prefix=f"witness/{group}/{role}/"
        assert sha(raw[prefix+"entry.o"])==info["object_sha256"]
        assert sha(raw[f"source/{kind}.mec"])==info["source_sha256"]
        if role=="B":
            assert info["compiler_sha256"]==build["compiler_sha256"]
        for name,cases in info["checks"].items():
            observed={}
            for line in raw[prefix+name+".stdout"].decode().splitlines():
                key,label,*rest=line.split()
                row=observed.setdefault(label,{"words":[],"shape":[],"sites":{}})
                if key=="out":
                    row["shape"].append(list(map(int,rest[:2])))
                    row["words"].extend(rest[2:])
                elif key=="site":
                    row["sites"][rest[0]]=list(map(int,rest[1:]))
                else:
                    row[key]=list(map(int,rest))
            assert observed==cases
            scenarios+=len(cases)
    for lane,cases in a.items():
        for label,base in cases.items():
            new=b[lane][label]
            assert [base[k] for k in ("status","shape","words")]==[new[k] for k in ("status","shape","words")]
            if lane!="regular":
                assert base["storage"]==new["storage"]
    assert a["regular"]["normal"]["storage"]==[12,1744,384,0,848]
    assert b["regular"]["normal"]["storage"]==[1,336,0,0,336]
    assert a["regular"]["late"]["live"]==b["regular"]["late"]["live"]
    assert b["regular"]["late"]["status"][0] and b["regular"]["retry"]["status"]==[0,0]
for role_and_form,data in nominal.items():
    prefix=f"nominal-source-work-v2/{role_and_form}/"
    assert data["timing_observations"]==0 and data["full_liveout_transcript_matches"]
    assert sha(raw[prefix+"entry.o"])==data["objects"]["observed"]
    assert raw[prefix+"run.stderr"].decode().splitlines()==data["trace"]
    assert data["run"]["storage"]==["storage 11 29376 0 0 14560"]*2
    for line in data["run"]["storage"]:
        assert line.encode() in raw[prefix+"run.stdout"]
print(f"Verified {scenarios} linked geometry observations, unchanged Correlation work and 106 release tests.")
