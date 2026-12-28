"""Attribute independent warm profiles to the exact linked C and Mech routines."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import runpy
import shutil
import struct
import subprocess

here=Path(__file__).resolve().parent
repo=Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
scratch=Path("/private/tmp/mech-polybench-optimization")
accepted=scratch/"wide-private-projection-tiles/qualified/entry/gramschmidt/original"
c=Path("/private/tmp/mech-polybench-optimization/rebuilt-c/gramschmidt")
def sha(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source,"sha256").hexdigest()
def line(cmd):
    return subprocess.check_output(cmd,cwd=here,text=True)
def run(cmd,**kw):
    subprocess.run(cmd,cwd=here,check=True,**kw)

full = scratch / "wide-private-projection-tiles/studies/wide-private-projection-tiles/plan.json"
plan = json.loads(full.read_bytes())
for boundary in ("whole", "entry"):
    for role in ("A", "B", "C"):
        actor = plan["actors"][boundary]["gramschmidt"][role]
        assert sha(Path(actor["argv"][0])) == actor["sha256"]
assert sha(c) == plan["actors"]["entry"]["gramschmidt"]["C"]["sha256"]
assert sha(accepted / "worker") == plan["actors"]["entry"]["gramschmidt"]['B']["sha256"]

for file in ("packets.rs","entry.o","entry.metadata.json"):
    shutil.copyfile(accepted/file,here/file)
shutil.copytree(accepted/"compact_runtime",here/"compact_runtime")
meta=json.loads((here/"entry.metadata.json").read_bytes())
assert sha(here/"entry.o")==meta["object_sha256"]
[phase]=meta["numeric_phases"]
reported=json.loads((repo/"hosts/gpu/tests/fixtures/polybench/baseline-m3-mini.json").read_text())
assert sha(c)==reported["runs"]["gramschmidt-mini"]["c_binary_sha256"]
pins=json.loads((scratch/"round-243/compact-gram-copy/profile-provenance.json").read_bytes())
assert sha(here/"strict-kernel.bin")==pins["strict_c_kernel_sha256"]
run(["clang","-O2","-c","sampler.c","-o","sampler.o"])
run(["clang","-c","strict-kernel.S","-o","strict-kernel.o"])
link = runpy.run_path(str(repo/"scripts/qualify-polybench-compact-call.py"))["compact_runtime_link"]
for role,obj in (("compact","entry.o"),("strict","strict-kernel.o")):
    cmd = ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","--cfg",role,
           "-C","link-arg="+obj,"-C","link-arg=sampler.o","profile-worker.rs","-o",role+"-profile"]
    if role == "compact":
        cmd = link(cmd,here/obj)
    run(cmd)
    run(["./"+role+"-profile","0","0","999999","0"],stdout=subprocess.DEVNULL)

def routines(binary,names):
    out={}
    for name in names:
        text=line(["otool","-tvV","-p","_"+name,binary]).split("\n_"+name+":\n",1)[1]
        current={}
        for raw in text.splitlines():
            m=re.match(r"^([0-9a-f]{16})\s+(\S+)(.*)$",raw)
            if not m:break
            current[int(m[1],16)]=[m[2],m[3].strip()]
        assert current
        out[name]=current
    return out
def executable_slice(path,start,size):
    data=path.read_bytes()
    assert data[0:4]==bytes.fromhex("cffaedfe")
    cmd=32
    for _ in range(struct.unpack_from("<I",data,16)[0]):
        kind,length=struct.unpack_from("<II",data,cmd)
        if kind==0x19 and data[cmd+8:cmd+24].rstrip(b"\0")==b"__TEXT":
            address,span,offset=struct.unpack_from("<QQQ",data,cmd+24)
            assert address<=start<start+size<=address+span
            return data[offset+start-address:offset+start-address+size]
        cmd+=length
    raise ValueError("missing executable segment")
compact=routines("compact-profile",[phase["symbol"],"mech_compact_closed_v2"])
strict=routines("strict-profile",["strict_gramschmidt"])
strict_start=next(iter(strict["strict_gramschmidt"]))
assert executable_slice(here/"strict-profile",strict_start,(here/"strict-kernel.bin").stat().st_size)==(
    here/"strict-kernel.bin").read_bytes()
starts={name:next(iter(insts)) for name,insts in compact.items()}
base=starts[phase["symbol"]]
start=starts["mech_compact_closed_v2"]
regions={"compact":[(phase["symbol"],base,phase["code_bytes"],compact[phase["symbol"]]),
                    ("entry",start,meta["code_bytes"],compact["mech_compact_closed_v2"])],
         "strict":[("C",strict_start,(here/"strict-kernel.bin").stat().st_size,strict["strict_gramschmidt"])]}
binding={"published_plan":sha(full),"measured_boundary_actors":{n:plan["actors"][n]["gramschmidt"] for n in ("whole","entry")},"compact_object":sha(here/"entry.o"),"strict_c_executable":sha(c),
         "strict_c_kernel":sha(here/"strict-kernel.bin"),"regions":{k:[(n,start,length) for n,start,length,_ in vs]
              for k,vs in regions.items()},"diagnostic_executables":{name:sha(here/(name+"-profile")) for name in regions}}
(here/"binding.json").write_text(json.dumps(binding,indent=2)+"\n")
results={}
for role,period in (("compact",127),("strict",127),("strict",223),("compact",223)):
    specs=regions[role]
    origin=min(address for _,address,_,_ in specs)
    extent=max(address+length for _,address,length,_ in specs)-origin
    key=f"{role}-{period}"
    out=here/(key+".txt")
    with out.open("x") as file:
        run(["./"+role+"-profile",str(160000),
             str(extent),str(period),str(origin-start if role=="compact" else 0)],stdout=file)
    counts=Counter()
    hot=Counter()
    external=Counter()
    for row in out.read_text().splitlines():
        stage,count,pc,lr,name=row.split(" ",4)
        stage,count,pc,lr=map(int,[stage,count,pc,lr])
        if stage!=1:continue
        pc=origin+pc if pc>=0 else -1
        for region,address,length,insns in specs:
            if address<=pc<address+length:
                counts[region]+=count
                hot[(region,pc-address,tuple(insns.get(pc,["gap",""])))]+=count
                break
        else:
            external[name]+=count
    results[key]={"entry_samples":sum(counts.values())+sum(external.values()),
                  "routine_samples":counts,"external_samples":external.most_common(12),
                  "hot_instructions":[[k,ct] for k,ct in hot.most_common(42)]}
    print(key,results[key]["entry_samples"],dict(counts),external.most_common(3),flush=True)
(here/"summary.json").write_text(json.dumps(results,indent=2)+"\n")
