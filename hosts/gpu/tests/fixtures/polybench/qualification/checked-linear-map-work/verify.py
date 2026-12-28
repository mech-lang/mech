"""Reconstruct the scalar-map publication, release and footprint evidence."""
import hashlib
import json
from pathlib import Path
import re
import tarfile

root=Path(__file__).resolve().parent
def read(name):
    return json.loads((root/name).read_bytes())
def sha(data):
    return hashlib.sha256(data).hexdigest()
with tarfile.open(root/"raw.tar.gz","r:gz") as tar:
    raw={member.name:tar.extractfile(member).read() for member in tar if member.isfile()}
assert {name:sha(data) for name,data in raw.items()}==read("raw-members.json")
cases=read("work-evidence.json")
scope=read("scope.json")
qualification=read("candidate-qualification.json")
assert qualification["holdout_timing_observations"]==scope["timing_observations"]==cases["timed_calls"]==0
assert qualification["release_tests"]["passed"]==106
assert sha(raw["source/native-tests.log"])==qualification["release_tests"]["sha256"]
assert sha(raw["source/measured-source.patch"])==qualification["source_patch_sha256"]
assert sha((root/"work-evidence.json").read_bytes())==qualification["source_witness_sha256"]
assert all(q["source_and_decoded_programs"]==30 for q in scope["qualifications"].values())
checks=0
for key,pair in cases["cases"].items():
    kind,form=key.split("/")
    assert sha(raw[f"source/{kind}.mec"])==pair["B"]["source_sha256"]==pair["A"]["source_sha256"]
    assert pair["B"]["compiler_sha256"]==qualification["compiler_sha256"]
    for role,record in pair.items():
        prefix=f"witness/{kind}/{form}/{role}/"
        assert sha(raw[prefix+"entry.o"])==record["object_sha256"]
        traces=raw[prefix+"ordinary.stderr"].decode().split("call late\n")[1].split("call ",1)[0].splitlines()
        assert traces==record["failure_allocations"]
        for lane,results in record["checks"].items():
            observed={}
            for line in raw[prefix+lane+".stdout"].decode().splitlines():
                record_kind,label,*values=line.split()
                row=observed.setdefault(label,{"words":[],"shape":[],"sites":{}})
                if record_kind=="out":
                    row["shape"].append(list(map(int,values[:2])))
                    row["words"].extend(values[2:])
                elif record_kind=="site":
                    row["sites"][values[0]]=list(map(int,values[1:]))
                else:
                    row[record_kind]=list(map(int,values))
            assert observed==results
            checks+=len(results)
    assert pair["B"]["failure_allocations"]==["allocate 96","release 96",*pair["A"]["failure_allocations"]]
    a,b=(pair[role]["checks"] for role in "AB")
    for lane,results in a.items():
        for label,old in results.items():
            new=b[lane][label]
            assert [old[k] for k in ("status","shape","words")]==[new[k] for k in ("status","shape","words")]
            if lane!="ordinary":
                assert old["storage"]==new["storage"]
    assert a["ordinary"]["normal"]["storage"][:2]==[1,128]
    new_normal=b["ordinary"]["normal"]
    cells=9 if kind=="range" else 12
    assert new_normal["storage"][:2]==[1,cells*8]
    assert sum(row[5] for row in new_normal["sites"].values())==cells
    assert b["ordinary"]["late"]["status"][0] and b["ordinary"]["retry"]["status"]==[0,0]
measured=read("outlined-source-work.json")["cases"]
assert set(measured)==set(scope["changed"]["object"]) | {"gramschmidt"}
for name,m in measured.items():
    for role in "AB":
        for form in ("original","decoded"):
            entry=json.loads(raw[f"scored/{role}/{name}/{form}/entry.metadata.json"])
            assert entry["object_sha256"]==m[role]["object"]
            assert entry["code_bytes"]==m[role]["entry_code_bytes"]
            assert entry["stack_bytes"]==m[role]["entry_stack_bytes"]
    if name=="gramschmidt":
        assert m["A"]==m["B"]
    else:
        assert m["inline"]["actual_payload"]==m["B"]["actual_payload"]
assert measured["gramschmidt"]["B"]["entry_code_bytes"]==40628
print(f"Verified {checks} linked observations, exact late replay, and entry code and frame sizes.")
