"""Identify the continuing ordered producer and consumer loops in the linked entry."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

trial = Path(__file__).resolve().parent
symbol = "_mech_compact_borrowed_f64_packet_v1"
known = json.loads(Path(sys.argv[3]).read_bytes())
rows, _ = known["A"]["shape"]
width, columns = known["D"]["shape"]
assert rows == width and rows % 2 == 0
shared = known["B"]["shape"][1]
pagesize = os.sysconf("SC_PAGESIZE")
def dump(image, label):
    asm = subprocess.check_output(
        ["xcrun", "llvm-objdump", "-d", "--disassemble-symbols=" + symbol, image], text=True,
    )
    (trial/f"{label}.s").write_text(asm)
    rows = {int(pc,16): (op,args) for pc,op,args in re.findall(
        r"(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(\S+)([^\n]*)$",asm)}
    loops=[]
    for pc,(op,args) in rows.items():
        if op not in ("cbnz", "b.ne", "b.lo", "b.lt", "b.hi"):
            continue
        target=re.search(r"0x([0-9a-f]+)\b",args)
        if not target or int(target[1],16)>=pc:
            continue
        start=int(target[1],16)
        counts=Counter(c for k,(c,_) in rows.items() if start<=k<=pc)
        if counts["fmul.2d"] == 0:
            continue
        loops.append({"start":hex(start),"end":hex(pc),
            "instructions":sum(counts.values()),
            "fits_page": start//pagesize==pc//pagesize,
            "op_counts":dict(counts)})
    return {"sha256":hashlib.sha256(Path(image).read_bytes()).hexdigest(),
            "loops":loops}

report = {}
for label, image in zip(("baseline","candidate"), sys.argv[1:3]):
    report[label] = dump(image, label)
    loops = report[label]["loops"]
    producer = min((row for row in loops if row["op_counts"]["fmul.2d"] == shared),
                   key=lambda row: row["instructions"])
    report[label]["producer"] = producer
    allowed = tuple(tile * (shared + 1) for tile in (4, 8))
    consumer = min((row for row in loops if row["op_counts"]["fmul.2d"] in allowed),
                   key=lambda row: row["instructions"])
    report[label]["consumer"] = consumer
assert all(report[label]["producer"]["fits_page"] and report[label]["consumer"]["fits_page"]
           for label in report)
tile = report["candidate"]["consumer"]["op_counts"]["fmul.2d"] // (shared + 1)
assert tile in (4, 8) and columns % tile == 0
report["output_tile"] = tile
assert report["baseline"]["producer"]["op_counts"]["ld1.d"] == 1
assert report["candidate"]["producer"]["op_counts"].get("ld1.d", 0) == 0
assert report["candidate"]["producer"]["op_counts"].get("fmov", 0) == 0
assert report["candidate"]["producer"]["op_counts"]["uzp1.2d"] == 1
report["producer_factor_loads"] = rows // 2 * known["A"]["shape"][1]
(trial/"reached-loops.json").write_text(json.dumps(report, indent=2)+"\n")
print(json.dumps(report, indent=2))
