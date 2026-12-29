"""Summarize the actual packed-window loops and compare their emitted stores."""
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


baseline, trial = sys.argv[1:3]
root = Path(trial + "-proof")
root.mkdir(exist_ok=True)
changes = read(Path(trial + "-probe-objects/results.json"))
assert len(changes) == 30
keys = {name for name, row in changes.items() if row["changed"]}
assert keys and keys <= {f"{kernel}/{size}" for kernel in ("stencil2d","stencil3d") for size in ("small","stock","large")}, keys
nm = Path(OBJDUMP).with_name("llvm-nm")


def evidence(folder, location):
    code = folder / "entry.o"
    meta = read(folder / "entry.metadata.json")
    assert digest(code) == meta["object_sha256"]
    listing = subprocess.check_output([nm, "-n", code], text=True)
    local = re.findall(r"(?m)^[a-f0-9]+ t (_\.Lfn\d+)$", listing)
    choices = []
    for symbol in local:
        asm = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=" + symbol, code], text=True)
        instructions = decode(asm)
        numeric = [item for item in loops(instructions) if item[1]-item[0] < 768 and
                   sum(n for op,n in item[2].items() if op.startswith(("smlal", "mla."))) >= 2]
        if not numeric:
            continue
        choices.append((symbol, asm, instructions, numeric))
    [(symbol, asm, instructions, numeric)] = choices
    location.write_text(asm)
    result = []
    for lo,hi,ops in numeric:
        stores = []
        for pc,(op,args) in instructions.items():
            if lo <= pc <= hi and op in ("stp","str","stur") and args.startswith("q"):
                stores.append((pc,op,args))
        if stores:
            shape=Counter(x[1] for x in stores)
            macs={op:n for op,n in ops.items() if op.startswith(("smlal","mla.","smull","mul."))}
            result.append(dict(begin=lo,end=hi,operations=sum(ops.values()),qstores=dict(shape),macs=macs))
    return dict(symbol=symbol, object_sha256=meta["object_sha256"], root_bytes=meta["code_bytes"],
                stack_bytes=meta["stack_bytes"], loops=result)


results = {}
for name in sorted(keys):
    folder = root / name
    folder.mkdir(parents=True, exist_ok=True)
    a = evidence(Path(baseline + "-qualified", name, "original"), folder / "A.asm")
    b = evidence(Path(trial + "-probe-objects", name), folder / "B.asm")
    assert b["object_sha256"] == changes[name]["sha256"]
    shared = []
    for old in a["loops"]:
        for new in b["loops"]:
            if old["macs"] == new["macs"] and old["qstores"].get("str",0) > new["qstores"].get("str",0) and new["qstores"].get("stp",0) > old["qstores"].get("stp",0):
                shared.append((old,new))
    assert shared, (name, a, b)
    results[name] = dict(before=a,after=b,comparable=shared)
    print(name, [(x["operations"],y["operations"],x["qstores"],y["qstores"]) for x,y in shared], flush=True)
write(root / "attribution.json", results)
