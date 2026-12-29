"""Attribute warm entry PCs to stack load/store instructions before and after."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from collections import Counter
import shutil
import subprocess
import json
import re

ROOT=Path(__file__).resolve().parent
BASE=Path("./scratch/costs")
OBJDUMP="/opt/homebrew/opt/llvm/bin/llvm-objdump"
NAMES=("radix","merge","md")

def build(name):
    out=ROOT/"profiles"/name
    out.mkdir(parents=True)
    case=ROOT/"qualified"/name/"original"
    for file in ("entry.o","packets.rs"):
        shutil.copy2(case/file,out/file)
    shutil.copytree(case/"compact_runtime",out/"compact_runtime")
    shutil.copy2(BASE/"local_pc_sampler.o",out)
    source=(BASE/name/"local-profile.rs").read_text()
    code=json.loads((case/"entry.metadata.json").read_bytes())["code_bytes"]
    source,count=re.subn(r"diagnostic_profile_report\(active_entry as usize, \d+\)",f"diagnostic_profile_report(active_entry as usize, {code})",source)
    assert count==1
    (out/"local-profile.rs").write_text(source)
    link=json.loads((case/"entry-link.json").read_bytes())
    link=["local-profile.rs" if a=="entry.rs" else "local-profile" if a=="mech-entry" else a for a in link]
    subprocess.run([*link,"-C","link-arg=local_pc_sampler.o"],cwd=out,check=True,capture_output=True)
    return out

def classify(out,expected):
    assembly=subprocess.check_output([OBJDUMP,"-d",out/"entry.o"],text=True)
    (out/"disassembly.txt").write_text(assembly)
    [base]=re.findall(r"^([0-9a-f]+) <_mech_compact_closed_v2>:",assembly,re.M)
    ops={int(n,16)-int(base,16): (opcode,args) for n,opcode,args in re.findall(r"^\s*([0-9a-f]+): [0-9a-f]+ +\t(\w+)\s*(.*)$",assembly,re.M)}
    counts=Counter()
    for line in expected.splitlines():
        if line.startswith("pc "):
            _,section,offset=line.split()
            counts["samples"]+=1
            if section=="entry":
                counts["entry"]+=1
                word=int(offset,16)
                if word not in ops:
                    raise ValueError(f"unmapped reached instruction {word:x}")
                opcode,args=ops[word]
                if opcode.startswith(("ld","st")) and "[sp" in args:
                    counts["entry_stack_load_store"]+=1
    assert counts["samples"] > 400
    return dict(counts)

def collect(name):
    out=ROOT/"profiles"/name
    raw=subprocess.check_output(["./local-profile","profile"],cwd=out,text=True)
    (out/"candidate.stdout").write_text(raw)
    stats=classify(out,raw)
    base=BASE/name
    # The archived baseline was collected on the same host with this sampler.
    reference=dict()
    reference["samples"]=sum(l.startswith("pc ") for l in (base/"local-profile.stdout").read_text().splitlines())
    reference["entry"]=sum(l.startswith("pc entry ") for l in (base/"local-profile.stdout").read_text().splitlines())
    costs=Path("./frozen-results/partition-v1/optimization-costs.json")
    prior=next(record["warm_replay"] for record in json.loads(costs.read_bytes())["cases"].values() if record["runner_case"]==name)
    assert reference["samples"]==prior["sample_count"] and reference["entry"]==prior["entry_count"]
    reference["entry_stack_load_store"]=prior["entry_stack_load_store_count"]
    print(name,reference,stats,flush=True)
    return name,{"archived_baseline":reference,"candidate":stats}

if __name__=="__main__":
    with ThreadPoolExecutor(max_workers=3) as pool:
        list(pool.map(build,NAMES))
    result=dict(map(collect,NAMES))
    (ROOT/"profiles"/"results.json").write_text(json.dumps(result,indent=2)+"\n")
