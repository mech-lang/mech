"""Extract the hot fixed stencil calculation from the linked worker."""
from collections import Counter
import json
from pathlib import Path
import re
import sys

out = Path(__file__).resolve().parent
listing, label = sys.argv[1:3]
rows = [(int(pc, 16), op, args.strip()) for pc,op,args in re.findall(
    r"(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(\S+)([^\n]*)$", Path(listing).read_text()
)]
# The checked continuing path takes nonzero counter branches. Follow its
# tail and its header back to the first arithmetic instruction.
calculation = [index for index,(_,op,_) in enumerate(rows) if op in {"fadd.2d", "fmul.2d"}]
assert len(calculation) == 84
start, last = calculation[0]-1, calculation[-1]
assert rows[start][1] in {"sub", "uzp1.2d", "uzp2.2d"}
body = rows[start:last+1]
by_pc = {at: (at, op, args) for at, op, args in rows}
pos = rows[last][0] + 4
while pos != body[0][0]:
    assert len(body) < 105, body[-10:]
    pc, op, args = by_pc[pos]
    assert op in {"b", "b.ne", "b.eq", "cbnz", "cbz", "sub", "subs", "cmp", "mov"}, (op,args)
    body.append((pc, op, args))
    if op in {"b", "b.ne", "cbnz"}:
        pos = int(re.search(r"0x([0-9a-f]+)", args)[1], 16)
    else:
        pos += 4
end = body[-1][0]
instructions = []
for _,op,args in body:
    if op == "b":
        args = ".Lloop"
    elif op.startswith("b.") or op in {"cbz","cbnz"}:
        args = re.sub(r"0x[0-9a-f]+(?:\s+<[^>]+>)?", ".Lloop", args)
    instructions.append(f"  {op} {args}")
counts = dict(Counter(op for _,op,_ in body))
(out/f"{label}-hot.json").write_text(json.dumps({
    "counts": counts, "begin":hex(body[0][0]), "end": hex(end),
},indent=2)+"\n")
(out/f"{label}-model.s").write_text(".text\n.Lloop:\n" + "\n".join(instructions) + "\n")
print(label,counts)
