"""Count the stack traffic and packed divides on the exact normalization Objects."""
from collections import Counter
from common import *

api_path=SCRATCH/"row-run-projection-suite/count-native.py"
code=api_path.read_text().replace('"stur","fdiv","sub"','"stur","fdiv","fdiv.2d","sub"')
api={}
exec(compile(code,str(api_path),'exec'),api)
roots={
    "separate":SCRATCH/"private-column-division/qualified/arm/arm.json",
    "forwarded":SCRATCH/"private-projection-factors/qualified/arm/arm.json",
    "admitted":HERE/"qualified/arm/arm.json",
}
records={}
for role,ref in roots.items():
    case=read(ref)["inventory"]["cases"]["gramschmidt"]
    assert case["original"]["object"]["sha256"]==case["decoded"]["object"]["sha256"]
    obj=valid(case["original"]["object"])
    doc=read(valid(case["original"]["metadata"]))
    phase=doc["numeric_phases"][0]
    placements={v["placement"] for v in phase["direct_private_maps"]}
    assert ("register-column-division" in placements)==(role!="separate")
    ops=api["disassemble"](obj)
    scoped={p:i for p,i in ops.items() if p<phase["code_bytes"]}
    loads=("ldr","ldur","ldp"); stores=("str","stur","stp")
    sites={}
    for pc,o in scoped.items():
        op,args=o["op"],o["args"]
        if op=="fdiv.2d":
            sites[pc]="packed_divide"
        elif "[sp" in args and args.startswith("q"):
            if op in loads:sites[pc]="stack_vector_load"
            if op in stores:sites[pc]="stack_vector_store"
        elif role=="separate" and 0x428<pc<0x6ec and op in loads and args.startswith("x") and "[sp" in args:
            m=__import__('re').search(r"\[sp, #(0x[0-9a-f]+|[0-9]+)\]",args)
            if m and 0x60<=int(m[1],0)<=0xf8:
                sites[pc]="normalization_word_copy_load"
    if role=="separate":
        assert list(sites.values()).count("normalization_word_copy_load")==20
    r=api["run_counts"](obj.parent,HERE/"factor-probes"/role,phase["symbol"],sites)
    counts=Counter()
    for site in r["sites"]:
        count=site["hits_per_call"]
        if site["op"] in ("ldp","stp"):
            count*=2
        counts[site["group"]]+=count
    assert counts["packed_divide"]==300
    if role=="separate":
        assert counts["normalization_word_copy_load"]==600
    records[role]={"counts":dict(counts),"Object_sha256":sha(obj),
                   "phase":{"code_bytes":phase["code_bytes"],"stack_bytes":phase["stack_bytes"]}}
    print(role,records[role],flush=True)
write(HERE/"physical.json",records)
