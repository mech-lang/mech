"""Change only two emitted frame instructions in the linked 2mm worker."""
from itertools import permutations
from statistics import median
from pathlib import Path
import json
import os
import hashlib
import random
import re
import shutil
import struct
import subprocess
import sys

HERE=Path(__file__).resolve().parent
ROOT=HERE.parent
SUBJECT="_mech_compact_f64_products"
RECORDS=HERE/"frame-control-fixed-path"
RECORDS.mkdir(exist_ok=False)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def run(*args):
    return subprocess.check_output(list(map(str,args)),text=True)

def symbols(path):
    return {name:int(at,16) for at,name in
            re.findall(r"(?m)^([0-9a-f]+) [a-zA-Z] (\S+)$",run("nm","-n",path))}

def section(image):
    assert struct.unpack_from("<I",image)[0] == 0xfeedfacf
    offset=32
    for _ in range(struct.unpack_from("<I",image,16)[0]):
        command,size=struct.unpack_from("<II",image,offset)
        if command==0x19:
            for i in range(struct.unpack_from("<I",image,offset+64)[0]):
                entry=offset+72+80*i
                if image[entry:entry+32].split(b"\0",1)[0]==b"__text":
                    address,n,at=struct.unpack_from("<QQI",image,entry+32)
                    return address,at,n
        offset+=size
    raise ValueError("Mach-O has no text section")

def words(obj,symbol,n):
    image=obj.read_bytes()
    base,offset,length=section(image)
    start=symbols(obj)[symbol]-base
    assert 0<=start<=length-n
    return image[offset+start:offset+start+n]

def preserve_text(source,names, old_body, changes, work):
    original=source.read_bytes()
    base,offset,length=section(original)
    original_symbol=names[SUBJECT]
    site=original_symbol-base
    assert original[offset+site:offset+site+len(old_body)]==old_body
    first=work/"same-frame"
    second=work/"smaller-frame"
    shutil.copyfile(source,first)
    first.chmod(0o755)
    revised=bytearray(original)
    for relative,word in changes:
        revised[offset+site+relative:offset+site+relative+4]=word
    second.write_bytes(revised)
    second.chmod(0o755)
    for control,should_match in ((first,original),(second,revised)):
        run("codesign","--force","--sign","-",control)
        assert symbols(control)==names
        result=control.read_bytes()
        new_base,new_offset,new_length=section(result)
        assert (new_base,new_length)==(base,length)
        assert result[new_offset:new_offset+length]==should_match[offset:offset+length]
    return first,second

def sample(argv,lane,role):
    alias = RECORDS / "actor"
    os.link(argv[0], alias)
    try:
        output = run(alias, *argv[1:])
    finally:
        alias.unlink()
    if role=="C" and lane=="entry":
        data=json.loads(output.splitlines()[-1])
        seconds,=data.pop("samples_seconds")
        return seconds,data
    rows=output.splitlines()
    seconds,=(float(line.split()[1]) for line in rows if line.startswith("sample "))
    return seconds,[line for line in rows if not line.startswith("sample ")]

arm_a=ROOT/"packed-product-continuation/final-qualified/entry/2mm/original"
arm_b=HERE/"qualified/entry/2mm/original"
old=words(arm_a/"entry.o",SUBJECT,1956)
new=words(arm_b/"entry.o",SUBJECT+"_short_row_band",1956)
changes=[(i,new[i:i+4]) for i in range(0,len(old),4) if old[i:i+4]!=new[i:i+4]]
assert [i for i,_ in changes]==[24,152]
assert tuple(int.from_bytes(word,"little") for _,word in changes)==(0xd11003ff,0x911003ff)

plan=json.loads((HERE/"studies/compact-short-row-band/plan.json").read_bytes())
final={}
for lane in ("whole","entry"):
    work=RECORDS/lane
    work.mkdir()
    actors=plan["actors"][lane]["2mm"]
    cmd={r:v["argv"] for r,v in actors.items()}
    for role in "ABC":
        assert sha(Path(cmd[role][0]))==actors[role]["sha256"]
    original=Path(cmd["A"][0])
    same,smaller=preserve_text(original,symbols(original),old,changes,work)
    copy = work / "copied-worker"
    shutil.copy2(original, copy)
    assert sha(copy)==sha(original)
    cmd.update(S=[str(same), *cmd["A"][1:]],P=[str(smaller), *cmd["A"][1:]])
    cmd["B"]=[str(copy), *cmd["A"][1:]]
    identities={r:sha(Path(argv[0])) for r,argv in cmd.items()}
    expected={r:sample(argv,lane,r)[1] for r,argv in cmd.items()}
    assert all(expected[r]==expected["A"] for r in "BSP")
    rand=random.Random("fixed launch path row-frame check:"+lane)
    schedule=list(permutations(cmd))
    rand.shuffle(schedule)
    records=[]
    with (work/"observations.jsonl").open("w") as logs:
        for i,sequence in enumerate(schedule):
            timings={}
            for role in sequence:
                elapsed,output=sample(cmd[role],lane,role)
                assert elapsed>0 and output==expected[role]
                timings[role]=elapsed
            records.append(timings)
            print(json.dumps({"block":i,"order":sequence,"seconds":timings}),file=logs,flush=True)
    assert identities=={r:sha(Path(argv[0])) for r,argv in cmd.items()}
    def point(rows):
        m={r:median(row[r] for row in rows) for r in cmd}
        return {**{r+"_over_C":m[r]/m["C"] for r in "ABSP"},
                "exact_copy_speedup":m["A"]/m["B"],
                "resign_control_speedup":m["A"]/m["S"],
                "frame_only_speedup":m["S"]/m["P"]}
    estimate=point(records)
    resampled=[point([rand.choice(records) for _ in records]) for _ in range(6000)]
    result={key:{"ratio":value,
                 "interval95":[sorted(r[key] for r in resampled)[i] for i in (149,5849)]}
            for key,value in estimate.items()}
    final[lane]={"actor_sha256":identities,"observation_sha256":sha(work/"observations.jsonl"),
                 "compared_blocks":len(records),"estimates":result,
                 "ordinary_symbol":hex(symbols(original)[SUBJECT]),
                 "copy_symbol":hex(symbols(Path(cmd["B"][0]))[SUBJECT])}
    print(lane,json.dumps(result),flush=True)
(RECORDS/"summary.json").write_text(json.dumps(final,indent=2)+"\n")
