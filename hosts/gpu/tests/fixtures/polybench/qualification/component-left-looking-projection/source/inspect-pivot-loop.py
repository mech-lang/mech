from common import *
from collections import Counter
import re
import runpy

counting = runpy.run_path("count-native.py")
root=HERE if sys.argv[1]=="original" else HERE/sys.argv[1]
out=root/"pivot-loop"
out.mkdir(exist_ok=True)
fixture = read(FIXTURE/"cases.json")["cases"]
gram=next(case for case in fixture if case["name"]=="gramschmidt")
rows,cols=gram["inputs"]["A"]["shape"]
active=gram["inputs"]["n"]["u64"]
expected=sum(min(j,active) for j in range(0,cols-1,2))
assert cols%2==0
reached={}
for form in ("original","decoded"):
    source=root/"qualified/entry/gramschmidt"/form
    subject=read(source/"entry.metadata.json")["numeric_phases"][0]["symbol"]
    obj=source/"entry.o"
    start=counting["MACH"]["symbol"](out,str(obj),subject)
    asm=subprocess.check_output(["xcrun","llvm-objdump","-d",obj],text=True)
    (out/(form+".asm")).write_text(asm)
    ops=counting["disassemble"](obj)
    memory={"ldr","str","ldur","stur","ldp","stp"}
    candidates=[]
    for pc,v in ops.items():
        if v["op"] not in {"b","b.ne","cbnz","cbz"}:
            continue
        target=re.match(r"(?:x\d+, )?0x([0-9a-f]+) <_"+subject+r"(?:\+0x[0-9a-f]+)?>",v["args"])
        if not target:
            continue
        head=int(target[1],16)
        if not start<=head<pc or pc-head>1000:
            continue
        body={address:op for address,op in ops.items() if head<=address<=pc}
        totals=Counter(op["op"] for op in body.values())
        if [totals[key] for key in ("fmul.2d","fadd.2d","fsub.2d")] == [rows*2,rows,rows]:
            candidates.append((head,pc,body,totals))
    assert len(candidates)==1, [(hex(x[0]),hex(x[1])) for x in candidates]
    head,tail,body,shape=candidates[0]
    sites={}
    probes=[pc for pc,op in body.items() if op["op"]=="fsub.2d"]
    for i in probes:sites[i]="updated vector"
    for pc,op in body.items():
        if op["op"]=="fmul.2d":
            sites[pc]="factor lane multiply" if '[' in op["args"] else "full vector multiply"
        if op["op"] not in memory:continue
        args=op["args"]
        if "[sp" in args or "[x29" in args:
            sites[pc]="stack transfer"
        elif op["op"] in ("ldr","ldur") and args.startswith("d"):
            sites[pc]="factor load"
        elif op["op"] in ("ldr","ldur") and args.startswith("q"):
            sites[pc]="nonstack matrix load"
        elif op["op"] in ("str","stur") and args.startswith("q"):
            sites[pc]="coefficient write"
    receipt=out/form/"counts.json"
    if receipt.exists():
        c=read(receipt)
        assert c["object_sha256"]==sha(obj)
        assert {site["object_offset"]:site["group"] for site in c["sites"]}==sites
    else:
        c=counting["run_counts"](source,out/form,subject,sites)
    counts=Counter()
    for x in c["sites"]: counts[x["group"]]+=x["hits_per_call"]
    assert all(x["hits_per_call"]==expected for x in c["sites"] if x["group"] in (
        "updated vector","coefficient write","factor lane multiply","full vector multiply"
    )), (form,counts,expected)
    assert counts["updated vector"]==expected*rows
    reached[form]={"earlier_pivot_iterations":expected,"inner_bounds":[hex(head),hex(tail)],"reached_counts":counts,
                   "inner_instruction_count":len(body),"output_sha256":c["full_output_sha256"],
                   "probe_sha256":sha(out/form/"counts.json")}
    print(form,reached[form],flush=True)
write(out/"reached-work.json",reached)
