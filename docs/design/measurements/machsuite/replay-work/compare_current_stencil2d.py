"""Inventory the currently published Stencil 2D native and strict Clang loops."""
from pathlib import Path
import re, subprocess, sys
from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

compiler = sys.argv[1]
out = Path(compiler + "-stencil2d-comparison")
out.mkdir(exist_ok=True)
record = {}
timed = read(Path(compiler+"-matched/plan.json"))["actors"]["entry"]

def code_words(blob):
    return re.findall(r"(?m)^[ \t]*[0-9a-f]+:[ \t]+([0-9a-f]{8})[ \t]+",blob)


for size in ("small","stock","large"):
    key = "stencil2d/"+size
    record[size]={}
    for label, role, symbol in [("Mech","B","_.Lfn6"),("Clang","C","_stencil")]:
        actor = timed[key][role]
        binary = Path(actor["path"],actor["binary"])
        assert digest(binary)==actor["binary_sha256"]
        asm = subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols="+symbol,binary],text=True)
        if role=="B":
            obj = binary.parent/"entry.o"
            assert digest(obj)==digest(Path(compiler+"-qualified",key,"original/entry.o"))
            compare = subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols="+symbol,obj],text=True)
            assert code_words(asm)==code_words(compare)
        (out/(size+"-"+label+".asm")).write_text(asm)
        decoded=decode(asm)
        matches=[]
        for lo, hi, hist in loops(decoded):
            products=sum(n for op,n in hist.items() if op.startswith(("mul.4s","mla.4s","smull","smlal")))
            if products < 9 or hi-lo>768:
                continue
            data = [decoded[i] for i in range(lo,hi+4,4)]
            if not all(op not in ("b","ret","blr") and (not op.startswith("b.") or i==len(data)-1)
                       for i,(op,_) in enumerate(data)):
                continue
            loads=[(op,arg) for op,arg in data if op in ("ldr","ldur","ld1","ldp","ldnp")]
            stores=[(op,arg) for op,arg in data if op in ("str","stur","st1","stp","stnp")]
            stack=[(op,arg) for op,arg in data if "[sp" in arg]
            if products % 9:
                raise ValueError(f"{size}: {label} tiling needs manual inspection ({products} products)")
            matches.append(dict(first=lo,last=hi,instructions=len(data),products=products,cells=products//9*4,
                                loads=loads,stores=stores,stack=stack,ops=hist))
        record[size][label] = dict(symbol=symbol,binary=actor["binary_sha256"], loops=matches)
        print(size,label,[(row["instructions"],row["cells"],len(row["loads"]),len(row["stores"]),len(row["stack"])) for row in matches])
write(out/"results.json",record)
