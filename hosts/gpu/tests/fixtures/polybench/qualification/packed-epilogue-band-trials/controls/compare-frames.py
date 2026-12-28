"""Check the code emitted when preserving the existing stack reservation."""
import re
from common import *

def extract(path):
    metadata = read(path/"entry.metadata.json")["automatic_matrix_storage"]["packed_intermediate"]["arithmetic"]
    text = subprocess.check_output(
        ["xcrun", "llvm-objdump", "-d", "--disassemble-symbols=_" + metadata["symbol"], path/"entry.o"], text=True
    )
    instructions = [(int(a,16), word, asm) for a,word,asm in
                    re.findall(r"(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+([^\n]+)", text)]
    start = instructions[0][0]
    length = metadata["code_bytes"]//4
    return metadata, [(pc-start,word,asm) for pc,word,asm in instructions[:length]]

report={}
for form in ("original","decoded"):
    roots=[base/"qualified/entry/2mm"/form for base in (HERE.parent,HERE)]
    meta_a, code_a = extract(roots[0])
    meta_b, code_b = extract(roots[1])
    assert len(code_a)==len(code_b)==meta_a["code_bytes"]//4==meta_b["code_bytes"]//4
    changed = [{"start_relative_offset":a[0],"compact_frame":a[1:],"existing_frame":b[1:]}
               for a,b in zip(code_a,code_b) if a[1]!=b[1]]
    assert len(changed)==2
    report[form]={"small":meta_a,"existing":meta_b,"changed_instructions":changed}
    print(form,meta_a["stack_bytes"],meta_b["stack_bytes"],changed)
write(HERE/"frame-comparison.json",report)
