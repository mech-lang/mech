"""Check live coefficient registers, memory operands and timed helper placements."""
from pathlib import Path
from collections import Counter
from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write
import re, subprocess, sys

previous, candidate = sys.argv[1:3]
timed = "--timed" in sys.argv[3:]
symbol = "_.Lfn6"

def dump(binary):
    return subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols="+symbol, binary], text=True)

def words(blob):
    rows = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+(\S+)", blob)
    final = max(i for i,(_,_,op) in enumerate(rows) if op.startswith("ret"))+1
    return int(rows[0][0],16),[word for _,word,_ in rows[:final]]

def product(asm, result, pc):
    op, operands = asm[pc]
    source1, source2 = (arg.strip() for arg in operands.split(",")[-2:])
    indexed = re.match(r"(v[0-9]+)(?:\.h)?\[([0-7])\]$",source2)
    if indexed:
        result["indexed"].append((pc, op, indexed[1], int(indexed[2])))
    else:
        result["plain"].append((pc, op, source1, source2))

def inspect(case, side, root, folder):
    obj = Path(root+"-qualified",case,"original/entry.o") if side=="A" else Path(root+"-probe-objects",case,"entry.o")
    blob = dump(obj)
    (folder/(side+".asm")).write_text(blob)
    _, expected = words(blob)
    asm = decode(blob)
    circuits = loops(asm)
    [scan] = [body for body in circuits if body[2]["sqxtn.2s"]>=4 and sum(body[2].values())==46]
    low, high, hist = max((r for r in circuits if r[2]["smlal.4s"] and r[2]["b.lo"]==1),
                         key=lambda r:r[2]["smlal.4s"])
    main = range(low,high+4,4)
    info = dict(symbol=symbol, object_sha256=digest(obj), code_bytes=4*len(expected),
        scan_size=sum(scan[2].values()), scan_range=list(scan[:2]), main_size=len(main),
        main_range=[low,high], indexed=[], plain=[], stack=[], loads=[], stores=[])
    for pc in main:
        op, args = asm[pc]
        if op.startswith(("smull","smlal")):
            product(asm,info,pc)
        if op in ("ldr","ldur","ldp") and args.startswith("q"):
            info["loads"].append([pc,2 if op=="ldp" else 1])
        if op in ("str","stur","stp") and args.startswith("q"):
            info["stores"].append([pc,2 if op=="stp" else 1])
        if "[sp" in args:
            info["stack"].append([pc,op,args])
    products = len(info["indexed"])+len(info["plain"])
    assert products%9==0
    info["output_cells"] = 4*(products//9)
    info["vector_loads"] = sum(n for _,n in info["loads"])
    info["vector_stores"] = sum(n for _,n in info["stores"])
    if info["indexed"]:
        assert {lane for pc,op,register,lane in info["indexed"]}==set(range(8))
        regs = {register for pc,op,register,lane in info["indexed"]}
        assert len(regs)==1 and all(int(r[1:])<16 for r in regs)
        stationary = set.intersection(*(set((first,second)) for _,_,first,second in info["plain"]))
        assert len(stationary)==1
        info["coefficient_registers"]=sorted(regs|stationary)
    else:
        groups = [set.intersection(*(set((first,second)) for _,_,first,second in info["plain"][i::9]))
                  for i in range(9)]
        assert all(len(group)==1 for group in groups)
        info["coefficient_registers"]=sorted(set.union(*groups))
    if timed:
        key, size = case.split("/")
        plan = read(Path(candidate+"-matched/plan.json"))
        alternatives = read(Path(candidate+f"-placement-{key}-{size}","plan.json"))
        actors = {lane+"/primary":plan["actors"][lane][case][side] for lane in ("entry","whole")}
        actors.update({lane: row[side] for lane,row in alternatives["actors"].items()})
        info["placements"] = {}
        for lane, actor in actors.items():
            folder = Path(actor["path"])
            binary = folder/actor["binary"]
            assert digest(binary)==actor["binary_sha256"]
            assert digest(folder/"entry.o")==info["object_sha256"]
            address, reached = words(dump(binary))
            assert reached==expected
            info["placements"][lane]=dict(root=actor["entry_address"],helper=address)
    return info

inventory = read(Path(candidate+"-probe-objects/results.json"))
assert len(inventory)==30
scope={key for key,row in inventory.items() if row["changed"]}
assert scope=={"stencil2d/"+size for size in ("small","stock","large")},scope
result={}
for case in sorted(scope):
    folder=Path(candidate+"-proof",case)
    folder.mkdir(parents=True,exist_ok=True)
    before,after=(inspect(case,side,root,folder) for side,root in [("A",previous),("B",candidate)])
    assert before["scan_size"]==after["scan_size"]==46
    assert len(before["coefficient_registers"])==9
    assert len(after["coefficient_registers"])==2
    assert len(after["indexed"])==after["output_cells"]*2
    if timed:
        assert before["placements"]==after["placements"],(case,before["placements"],after["placements"])
    result[case]={"before":before,"after":after}
    print(case, "output cells",before["output_cells"],"→",after["output_cells"],
          "main instructions",before["main_size"],"→",after["main_size"],
          "vector loads",before["vector_loads"],"→",after["vector_loads"],
          "coefficient registers",len(before["coefficient_registers"]),"→",len(after["coefficient_registers"]),
          "stack operands",len(before["stack"]),"→",len(after["stack"]),flush=True)
write(Path(candidate+"-proof/attribution.json"),result)
