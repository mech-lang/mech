"""Recompute event counts and reached steady instructions from packed native traces."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import sys
import tarfile

def sha(data):
    return hashlib.sha256(data).hexdigest()

def main(root):
    meta=json.loads((root/"index.json").read_bytes())
    assert sha((root/"evidence.tar.gz").read_bytes())==meta["evidence_sha256"]
    with tarfile.open(root/"evidence.tar.gz") as ar:
        def block(name):return ar.extractfile(name).read()
        def read(name):return json.loads(block(name))
        assert all(sha(block(file))==digest for file,digest in meta["files"].items())
        equiv = read("physical-equivalence.json")
        for row in equiv.values():
            assert row["prototype"] == row["integrated"] and row["baseline_rebound"] == row["baseline_published"]
            for role, name in (("candidate","integrated"),("accepted","baseline_rebound")):
                for form, ident in row[name].items():
                    case = row["source_case"]
                    expected = meta["cases"][case][role][form]
                    assert ident["object"] == expected["object_sha256"] and ident["entry"] == expected["worker_sha256"]
        for case, arms in meta["cases"].items():
            expected=read(case+"/expected.json")
            for role,identity in arms.items():
                prefix=case+"/"+role+"/"
                evidence=read(prefix+"workload.json")
                for form,report in evidence["forms"].items():
                    folder=prefix+form+"/"
                    counts=read(folder+"counts.json")
                    assert counts["object_sha256"]==identity[form]["object_sha256"]==sha(block(folder+"entry.o"))
                    calls=block(folder+"counted.stdout")
                    assert sha(calls)==counts["full_output_sha256"]==sha(block(folder+"normal.stdout"))
                    sets=calls.decode().split("call actual ")
                    assert len(sets)==2
                    for call in sets:
                        got=[int(w,16) for w in re.findall(r"(?m)^word ([0-9a-f]+)$",call)]
                        assert got==expected,case
                    recorded=dict((int(i),int(n)) for i,n in re.findall(rb"(?m)^site (\d+) (\d+)$",block(folder+"counted.stderr")))
                    assert len(recorded)==len(counts["sites"]) and counts["consecutive_identical_calls"]==2
                    grouped=Counter()
                    for i,site in enumerate(counts["sites"]):
                        assert recorded[i]==site["hits_two_calls"]==2*site["hits_per_call"]
                        grouped[site["group"]]+=site["hits_per_call"]
                    if case=="seidel-2d":
                        assert dict(grouped)==report["counts_per_complete_call"]
                        assert len(report["steady_path"]["object_offsets"])==report["steady_path"]["instruction_count"]
                        assert grouped["fast division"]+grouped["ordinary fallback division"]+grouped["private fallback division"]==28880
                    else:
                        times={hex(site["object_offset"]):site["hits_per_call"] for site in counts["sites"]}
                        work=Counter()
                        for row in report["blocks"]:
                            assert row["reaches_per_call"]==times[row["probe_pc"]]
                            assert (row["end"]-row["start"])//4==row["instructions"]==sum(row["opcodes"].values())
                            for op,n in row["opcodes"].items():work[op]+=n*row["reaches_per_call"]
                        assert dict(work)==report["weighted_opcode_counts"]
                        assert sum(work.values())==report["totals"]["executed_instructions_in_these_blocks"]
                assert evidence["forms"]["original"]==evidence["forms"]["decoded"]
    print("Verified exact original/decoded output bits, machine-code fingerprints, raw instruction counts, and selected-block instruction totals.")
if __name__=="__main__":main(Path(__file__).resolve().parent)
