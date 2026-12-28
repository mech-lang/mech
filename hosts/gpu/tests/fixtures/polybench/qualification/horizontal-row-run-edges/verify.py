"""Verify original and decoded compact Object comparisons and the finite scalar oracle."""
import hashlib
import json
import re
import struct
import tarfile
from pathlib import Path

root = Path(__file__).resolve().parent
receipt = json.loads((root/"receipt.json").read_bytes())
selected = json.loads((root/"selected-compiler.json").read_bytes())
archive = root/"linked-edges.tar.gz"
def digest(blob):
    return hashlib.sha256(blob).hexdigest()

assert digest(archive.read_bytes()) == receipt["archive_sha256"]
with tarfile.open(archive) as tar:
    def raw(name):
        return tar.extractfile(name).read()

    assert set(tar.getnames()) == set(receipt["files"])
    for name, fingerprint in receipt["files"].items():
        assert digest(raw(name)) == fingerprint, name
    matrix = [(n % 8 - 3.75) * (n+1) for n in range(35)]
    for form in ("original","decoded"):
        for mode in ("ordinary","sufficient","bounded"):
            leaf = f"{form}/{mode}.stdout"
            assert raw("reference/"+leaf) == raw("candidate/"+leaf), leaf
        for mode in ("ordinary","denied","bounded"):
            leaf = f"grid/{form}-{mode}.stdout"
            a,b = (raw(r+"/"+leaf) for r in ("reference","candidate"))
            assert a == b
            statuses = {}
            outputs = {}
            for line in b.decode().splitlines():
                kind,tag,*fields = line.split()
                if kind == "status":
                    assert tag not in statuses
                    statuses[tag] = tuple(map(int,fields))
                if kind == "out":
                    assert fields[:2] == ["5","7"] and tag not in outputs
                    outputs[tag] = [int(x,16) for x in fields[2:]]
            assert len(statuses)==560 and set(outputs)=={t for t,(s,_) in statuses.items() if s==0}
            if mode=="denied":
                continue
            for tag,status in statuses.items():
                r,start,stop=map(int,re.fullmatch(r"r(\d+)c(\d+)s(\d+)",tag).groups())
                admitted=start>=stop or (2<=r<=4 and 2<=start and stop<=7)
                assert (status[0]==0)==admitted
                if admitted:
                    values=matrix.copy()
                    for col in range(start,stop):
                        at=(r-1)*7+col-1
                        values[at]=((values[at-7]+values[at-1])-values[at+8])/0.75
                    assert outputs[tag]==[struct.unpack(">Q",struct.pack(">d",x))[0] for x in values]
        for role in ("reference","candidate"):
            prefix=f"{role}/{form}/"
            meta=json.loads(raw(prefix+"entry.metadata.json"))
            runs=[r for phase in meta["numeric_phases"] for r in phase.get("row_runs",[])]
            assert runs == receipt["objects"][role][form]["row_runs"]
            assert (len(runs)==1 and runs[0][2:]==[3,2]) if role=="candidate" else runs==[]
            assert digest(raw(prefix+"entry.o"))==receipt["objects"][role][form]["object_sha256"]
            if role=="candidate":
                for leaf in ("entry.o", "entry.metadata.json"):
                    assert digest(raw(prefix+leaf))==selected["forms"][form][leaf]
print("Verified both forms, all workspace regimes, source failures, Object hashes and finite scalar outputs.")
