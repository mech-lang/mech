"""Count the actually reached numerical instructions and distinct private bank addresses."""
from common import *
from collections import Counter
import re
import runpy

counters=runpy.run_path(str(HERE/"count-native.py"))
disassemble=counters["disassemble"]
run_counts=counters["run_counts"]
mach=counters["MACH"]
symbol="mech_compact_f64_products_packed"
a,b=map(read,(BASE,HERE/"qualified/arm/arm.json"))
summary={}
for role, arm in (("A",a),("B",b)):
    summary[role]={}
    for form in ("original","decoded"):
        ref=arm["inventory"]["cases"]["3mm"][form]
        obj=valid(ref["object"])
        info=read(valid(ref["metadata"]))["automatic_matrix_storage"]["packed_intermediate"]["arithmetic"]
        assert info["symbol"]==symbol
        listing=subprocess.check_output(["nm","-n",obj],text=True)
        addresses={int(line.split()[0],16):line.split()[-1] for line in listing.splitlines()
                   if len(line.split())==3}
        selected=[]
        for address,name in addresses.items():
            if name=="_"+symbol or name.startswith("_mech_compact_f64_right_product_rows_"):
                selected.append((address,min(q for q in addresses if q>address)))
        assert len(selected)==(12 if role=="B" else 1),selected
        sites={}
        for at,op in disassemble(obj).items():
            if not any(start<=at<end for start,end in selected):
                continue
            mnemonic,args=op["op"],op["args"]
            if mnemonic in ("str","stur") and re.fullmatch(r"[dq]\d+, \[x\d+(?:, (?:x\d+(?:, lsl #\d+)?|#-?\d+))?\]",args):
                group="matrix store"
            elif mnemonic=="ld1r.2d" or (mnemonic in ("ldr","ldur")
                    and args.startswith("d") and "[sp" not in args):
                group="scalar coefficients"
            elif mnemonic in ("ldr","ldur") and args.startswith("q"):
                group="stack vector loads" if "[sp" in args else "matrix vector loads"
            elif mnemonic in ("fmul","fmul.2d"):
                group="product"
            elif mnemonic in ("fadd","fadd.2d"):
                group="addition"
            elif mnemonic in ("add","sub","cmp","mul","madd"):
                group="integer "+mnemonic
            else:
                continue
            sites[at]=group
        measurement=run_counts(obj.parent,HERE/"reach"/role/form,symbol,sites)
        groups=Counter()
        for site in measurement["sites"]:
            groups[site["group"]]+=site["hits_per_call"]
        row={"arithmetic":info,"object":sha(obj),"reached":dict(groups),
             "distinct_written_stack_8byte_cells":len(measurement["matrix_scratch_store_offsets"])}
        summary[role][form]=row
        print(role,form,row,flush=True)
for form in ("original","decoded"):
    previous,current=(summary[role][form] for role in "AB")
    for key in ("product","addition","matrix store"):
        assert previous["reached"][key]==current["reached"][key], key
    assert current["reached"]["scalar coefficients"] < previous["reached"]["scalar coefficients"], form
write(HERE/"physical-work.json",summary)
