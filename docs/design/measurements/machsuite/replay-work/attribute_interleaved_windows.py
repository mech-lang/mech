"""Inspect emitted accumulator scheduling separately from timing."""
from pathlib import Path
from itertools import groupby
import re, subprocess,sys
from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest,read,write

before, after = sys.argv[1:3]
changed = read(Path(after+"-probe-objects/results.json"))
assert len(changed)==30
scope = sorted(name for name, entry in changed.items() if entry["changed"])
assert scope==["stencil2d/large","stencil2d/small","stencil2d/stock"],scope
report={}
timed = "--timed" in sys.argv[3:]

def code(blob):
    lines=re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+(\S+)",blob)
    final=max(i for i,(_,_,op) in enumerate(lines) if op.startswith("ret"))+1
    return int(lines[0][0],16),[word for _,word,_ in lines[:final]]

for case in scope:
    assert case.startswith("stencil2d/")
    folder = Path(after+"-proof",case)
    folder.mkdir(parents=True,exist_ok=True)
    pair={}
    for role, label, filename in [
        ("A","previous",Path(before+"-qualified",case,"original/entry.o")),
        ("B","candidate",Path(after+"-probe-objects",case,"entry.o"))]:
        text = subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols=_.Lfn6",filename],text=True)
        (folder/(role+".asm")).write_text(text)
        asm=decode(text)
        at,end,ops=max((body for body in loops(asm) if body[2]["smlal.4s"] and body[2]["b.lo"]==1),
                        key=lambda body:body[2]["smlal.4s"])
        seq=[asm[pc] for pc in range(at,end+4,4)]
        math=[(op,args.split(",")[0]) for op,args in seq if op.startswith(("smull","smlal"))]
        chain=sorted((len(list(g)) for _,g in groupby(math,lambda data:data[1])),reverse=True)
        pair[label] = dict(object_sha256=digest(filename),begin=at,end=end,insts=len(seq),arithmetic=len(math),
            loads=sum(2 if op=="ldp" else 1 for op,args in seq
                      if op in ("ldr","ldur","ldp") and args.startswith("q")),
            stack=sum("[sp" in args for op,args in seq),longest_run=max(chain),runs=chain)
        if timed:
            name, size = case.split("/")
            plan=read(Path(after+"-matched/plan.json"))
            offset=read(Path(after+f"-placement-{name}-{size}","plan.json"))
            where={kind+"/primary":plan["actors"][kind][case][role] for kind in ("entry","whole")}
            where.update({key:actors[role] for key,actors in offset["actors"].items()})
            pair[label]["linked"]={}
            for kind,actor in where.items():
                worker=Path(actor["path"],actor["binary"])
                assert digest(worker)==actor["binary_sha256"]
                assert digest(worker.parent/"entry.o")==pair[label]["object_sha256"]
                linked=subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols=_.Lfn6",worker],text=True)
                addr,blob=code(linked)
                assert blob==code(text)[1]
                pair[label]["linked"][kind]=dict(root=actor["entry_address"],helper=addr,loop=addr+at)
    for field in ("arithmetic","insts","loads","stack"):
        assert pair["previous"][field]==pair["candidate"][field]
    assert pair["previous"]["longest_run"]==9 and pair["candidate"]["longest_run"]==2
    if timed:
        for lane in pair["previous"]["linked"]:
            a,b=(pair[k]["linked"][lane] for k in ("previous","candidate"))
            assert a==b,(case,lane,a,b)
    report[case]=pair
    print(case,{tag:[row["longest_run"],row["arithmetic"],row["insts"],row["loads"],row["stack"]]
             for tag,row in pair.items()},flush=True)
write(Path(after+"-proof/results.json"),report)
