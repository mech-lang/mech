"""Verify the two padding actors share the complete reached AArch64 body."""
import re
import runpy
import subprocess
from common import HERE, read, sha, write

control=runpy.run_path(HERE/"tail-fill-control.py")
roots=HERE/"tail-fill-control"
b=read(roots/"bodies.json")["B"]
size=b["bytes"]
original=HERE/"qualified/entry/3mm/original/entry.o"
start=control["symbol"](original,"B")
region=subprocess.check_output(
    ["xcrun","llvm-objdump","-d","-r","--disassemble-symbols="+control["SYMBOL"]["B"],original],
    text=True,
)
transfers=[]
for offset,op,args in re.findall(r"(?m)^\s*([0-9a-f]+):\s+[a-f0-9]{8}\s+(\S+)([^\n]*)",region):
    address=int(offset,16)
    if not start <= address < start+size:
        continue
    if op=="b" or op.startswith(("b.","cb","tb")):
        target=re.search(r"0x([0-9a-f]+) <",args)
        assert target and start<=int(target[1],16)<start+size,(op,args)
        transfers.append((address-start,int(target[1],16)-start))
    else:
        assert op not in ("adr","adrp","bl","blr","br"),(op,args)
        if op in ("ldr","ldur") and "[" not in args:
            target=re.search(r"0x([0-9a-f]+) <",args)
            assert target and start<=int(target[1],16)<start+size,(op,args)
results={}
for lane in ("whole","entry"):
    path=roots/lane/"A"
    first,second=path/"linked_B",path/"linked_B_nop"
    decl=read(roots/lane/"actors.json")["relinked"]
    assert sha(first)==decl["linked_B"]["worker_sha256"]
    assert sha(second)==decl["linked_B_nop"]["worker_sha256"]
    one,two=(control["text_section"](p.read_bytes()) for p in (first,second))
    assert one[0]==two[0]
    entry=control["symbol"](first,"A")
    assert entry==control["symbol"](second,"A")
    start_fill=entry-one[0]+size
    stop_fill=entry-one[0]+read(roots/"bodies.json")["A"]["bytes"]
    assert one[1][:start_fill]==two[1][:start_fill]
    assert one[1][stop_fill:]==two[1][stop_fill:]
    assert two[1][start_fill:stop_fill]==bytes.fromhex("1f2003d5")*((stop_fill-start_fill)//4)
    results[lane]={"entry":hex(entry),"body_bytes":size,"tail_bytes":stop_fill-start_fill,
                   "original_fill_worker_sha256":sha(first),"nop_fill_worker_sha256":sha(second),
                   "local_control_transfers":len(transfers)}
write(HERE/"tail-fill-identity.json",results)
print(results)
