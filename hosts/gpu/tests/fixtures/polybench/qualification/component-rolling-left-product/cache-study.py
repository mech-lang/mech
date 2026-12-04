"""Diagnose the rolling 3mm body with controlled pre-timing cache sweeps."""
from common import *
from itertools import permutations
import os
import math
import random
import shutil
import statistics
import struct

root=HERE/"cache-study"
root.mkdir()
study=HERE/"studies/rolling-left-product"
plan=read(study/"plan.json")
reference,trial_arm=map(read,(BASE,HERE/"qualified/arm/arm.json"))
target="_mech_compact_f64_products_packed"
source_plan="old"  # filled with the verified production hash below
validate=__import__("runpy").run_path(str(TOOLS/"qualify-polybench-compact-call.py"))["validation"]
expected=plan["actors"]["entry"]["3mm"]["A"]["expected"]["liveout_sha256"]
actors={}
sizes=(0,64*1024,1024*1024,32770*1024)

def text_range(binary):
    image=binary.read_bytes()
    at=32
    for _ in range(struct.unpack_from("<I",image,16)[0]):
        kind,size=struct.unpack_from("<II",image,at)
        if kind==0x19:
            name, vm, _, pos, _ = struct.unpack_from("<16sQQQQ",image,at+8)
            if name.rstrip(b"\0")==b"__TEXT":
                count=struct.unpack_from("<I",image,at+64)[0]
                for _ in range(count):
                    label,_,addr,length,offset,*_flags=struct.unpack_from(
                        "<16s16sQQ8I",image,at+72+80*_,)
                    if label.rstrip(b"\0")==b"__text":
                        return (addr,image[offset:offset+length])
        at+=size
    raise ValueError(binary)

def placement(file, name):
    symbols=subprocess.check_output(["nm","-n",file],text=True)
    address,= [int(r.split()[0],16) for r in symbols.splitlines() if r.endswith(" "+name)]
    return address

def fingerprints(files):
    old,new=[text_range(p) for p in files]
    begin_a,begin_b=[placement(p,target) for p in files]
    assert old[0]==new[0] and begin_a==begin_b and len(old[1])==len(new[1])
    at=begin_a-old[0]
    end=at+2636
    assert old[1][:at]==new[1][:at] and old[1][end:]==new[1][end:]
    return {"address":hex(begin_a),"bytes":len(old[1]),"only_packed_arithmetic_differs":True,
            "sha256":{role:sha(file) for role,file in zip("AB",files)}}

for role,arm in zip("AB",(reference,trial_arm)):
    folder=root/role
    folder.mkdir()
    entry=arm["inventory"]["cases"]["3mm"]["original"]
    src=valid(entry["object"]).parent
    for name in ("entry.o","packets.rs"):
        shutil.copyfile(src/name,folder/name)
    shutil.copytree(src/"compact_runtime",folder/"compact_runtime")
    lines=(src/"main.rs").read_text()
    old='    let cache = black_box(vec![0f64; 32770 * 1024 / 8]);'
    assert lines.count(old)==1
    lines=lines.replace(old,'''    let bytes = std::env::args().nth(2).unwrap().parse::<usize>().unwrap();
    let cache = black_box(vec![0f64; bytes / 8]);''')
    (folder/"main.rs").write_text(lines)
    with (folder/"build.log").open("wb") as log:
        subprocess.run(["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
                        "-C","link-arg=entry.o","main.rs","-o","worker"],
                       cwd=folder,stdout=log,stderr=log,check=True)
    actors[role]=folder/"worker"

prod=[Path(plan["actors"]["entry"]["3mm"][arm]["argv"][0]) for arm in "AB"]
confirmed=[sha(p)==plan["actors"]["entry"]["3mm"][arm]["sha256"] for p,arm in zip(prod,"AB")]
assert all(confirmed)
control=Path(plan["actors"]["entry"]["3mm"]["C"]["argv"][0])
assert sha(control)==plan["actors"]["entry"]["3mm"]["C"]["sha256"]

# Plan a balanced series of matched A, B and unchanged strict C workers at
# every size. This comparison diagnoses the two Mech entries. C stays stock.
rng=random.Random(620054)
orders=list(permutations("ABC"))
schedule=[[(size,order) for size in rng.sample(sizes,len(sizes))] for order in
          [p for epoch in range(4) for p in rng.sample(orders,len(orders))]]
study_plan={"production":fingerprints(prod),"diagnostic":fingerprints(list(actors.values())),
            "strict":sha(control),"sizes":sizes,"schedule":schedule}
write(root/"plan.json",study_plan)
samples={size:{role:[] for role in "ABC"} for size in sizes}
with (root/"observations.jsonl").open("x") as log:
    for block,conditions in enumerate(schedule):
        for size,order in conditions:
            for role in order:
                argv=plan["actors"]["entry"]["3mm"][role]["argv"] if role=="C" else [actors[role],"sample",str(size)]
                result=subprocess.check_output(argv)
                if role=="C":
                    measured=json.loads(result.splitlines()[-1])
                    expected_c=next(c["expected"] for c in read(FIXTURE/"cases.json")["cases"] if c["name"]=="3mm")
                    assert len(measured["values"])==len(expected_c)
                    assert all(math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-9) for a,b in zip(measured["values"],expected_c))
                    seconds,=measured["samples_seconds"]
                else:
                    row=validate(result.decode(),352,True)["actual"]
                    assert row["liveout_sha256"]==expected
                    seconds=row["seconds"]
                assert seconds>0 and math.isfinite(seconds)
                samples[size][role].append(seconds)
                log.write(json.dumps({"block":block,"sweep_bytes":size,"role":role,"seconds":seconds,
                                      "stdout_sha256":hashlib.sha256(result).hexdigest()})+"\n")
            log.flush()

result={}
for size,data in samples.items():
    median=statistics.median
    previous=median(data["A"])/median(data["C"])
    current=median(data["B"])/median(data["C"])
    draws=[]
    for _ in range(20000):
        idx=[epoch+rng.randrange(6) for epoch in (0,6,12,18) for _ in range(6)]
        draws.append(median(data["A"][i] for i in idx)/median(data["B"][i] for i in idx))
    draws.sort()
    result[size]={"previous_ratio":previous,"new_ratio":current,
                  "speedup_percent":100*(previous/current-1),
                  "speedup_interval95":[draws[500],draws[19499]]}
write(root/"result.json",result)
print(json.dumps(result),flush=True)
