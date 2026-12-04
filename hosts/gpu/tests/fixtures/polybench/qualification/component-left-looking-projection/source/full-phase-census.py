from common import *
from collections import Counter
import re
import runpy

counting=runpy.run_path("count-native.py")
out=HERE/"full-phase-census"
out.mkdir()
release=read(BASE)
candidate=read(HERE/"split-lifetimes/qualified/arm/arm.json")
result={}
for role,arm in (("A",release),("B",candidate)):
    for form in ("original","decoded"):
        data=arm["inventory"]["cases"]["gramschmidt"][form]
        path=valid(data["object"])
        meta=read(valid(data["metadata"]))["numeric_phases"][0]
        start=counting["MACH"]["symbol"](out,str(path),meta["symbol"])
        ops=counting["disassemble"](path)
        memory={"ldr","str","ldur","stur","ldp","stp","ld1r.2d"}
        floating={"fmul","fmul.2d","fadd","fadd.2d","fsub","fsub.2d","fsqrt","fsqrt.2d","fdiv","fdiv.2d"}
        sites={}
        for address,op in ops.items():
            if not start<=address<start+meta["code_bytes"]:
                continue
            tag,args=op["op"],op["args"]
            if tag in memory and "[" in args and "pc" not in args:
                direction="store" if tag.startswith("st") else "load"
                base=args[args.index("["):]
                kind="stack" if base.startswith(("[sp","[x29")) else "data"
                lanes=2 if args.startswith("q") or tag=="ld1r.2d" else 1
                pair=2 if tag in ("ldp","stp") else 1
                sites[address]=f"{kind} {direction}/{lanes*pair}"
            elif tag in floating:
                sites[address]=tag
        receipt=counting["run_counts"](path.parent,out/role/form,meta["symbol"],sites)
        derived=Counter()
        for d in receipt["sites"]:
            op=d["group"]
            hits=d["hits_per_call"]
            if '/' in op:
                kind,words=op.split("/")
                derived[kind+" instructions"]+=hits
                derived[kind+" words"]+=hits*int(words)
            else:
                derived[op]+=hits
        result[role+"/"+form]={"metadata":{k:meta.get(k) for k in ("code_bytes","stack_bytes","left_looking_projection")},
                                "reached":dict(derived),"evidence_sha256":sha(out/role/form/"counts.json")}
        print(role,form,dict(derived),flush=True)
write(out/"summary.json",result)
