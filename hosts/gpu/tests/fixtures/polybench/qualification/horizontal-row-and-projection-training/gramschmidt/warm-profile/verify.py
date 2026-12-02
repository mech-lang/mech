"""Recompute bounded warm-profile site, block, and host shares, and executed stack operand counts."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import tarfile

def sha(data):return hashlib.sha256(data).hexdigest()

def verify(path):
    info=json.loads((path/"index.json").read_bytes())
    assert sha((path/"evidence.tar.gz").read_bytes())==info["sha256"]
    with tarfile.open(path/"evidence.tar.gz") as ar:
        def file(name):return ar.extractfile(name).read()
        def read(name):return json.loads(file(name))
        assert all(sha(file(n))==h for n,h in info["files"].items())
        report=read("summary.json")
        assert report==json.loads((path/"summary.json").read_bytes())
        for role,r in report["roles"].items():
            obj=file(f"{role}/entry.o");assert sha(obj)==r["object_sha256"]
            raw_ins=read(f"{role}/disassembly.json")
            ins={int(pc):values for pc,values in raw_ins.items()}
            source={pc:rg["site"] for rg in read(f"{role}/machine-source-ranges.json") for pc in range(rg["start"],rg["end"],4)}
            blocks=read(f"{role}/workload.json")["forms"]["original"]["blocks"]
            by_block={pc:f"0x{b['start']:x} {b['group']}" for b in blocks for pc in range(b['start'],b['end'],4)}
            total=Counter()
            for b in blocks:
                for pc in range(b["start"],b["end"],4):
                    op=ins[pc]["op"]
                    kind="load" if op.startswith(("ldr","ldur","ldp")) else "store" if op.startswith(("str","stur","stp")) else None
                    if kind:
                        area="stack_addressed_" if re.search(r"\[(?:sp|x29)(?:,|\])",ins[pc]["args"]) else "other_"
                        total[area+kind]+=b["reaches_per_call"]
            assert dict(total)==r["selected_block_dynamic_memory"]
            for lane,periods in r["samples"].items():
                stem=f"{role}/{lane}/"
                identity=read(stem+"identity.json")
                code=file(stem+"linked.bin")
                assert sha(code)==identity["live_linked_code_sha256"] and len(code)==identity["code_bytes"]
                for period,obs in periods.items():
                    assert file(stem+period+".bin")==code
                    ext,loc,structural=Counter(),Counter(),Counter()
                    total=inside=0
                    for row in file(stem+period+".hits").decode().splitlines():
                        stage,ct,raw,_,sym=row.split()
                        if stage!="1":continue
                        ct=int(ct);pc=int(raw);total+=ct
                        if pc<0:
                            ext[sym]+=ct; continue
                        assert pc in ins
                        inside+=ct
                        site=source.get(pc)
                        loc["unattributed" if site in (None,4294967295) else str(site)]+=ct
                        structural[by_block.get(pc,"outside selected long vector blocks")]+=ct
                    assert (inside,total,inside*100/total)==(obs["generated"],obs["stage_one"],obs["generated_pct"])
                    assert ext==dict(obs["by_external_symbol"]) and loc==dict(obs["by_direct_source_site"]) and structural==dict(obs["by_block"])
    print("Verified eight live worker numerical code captures, all source/block/host sample counts, and weighted stack memory instructions.")
if __name__=="__main__":verify(Path(__file__).resolve().parent)
