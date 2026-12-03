"""Count the exact reached normalization dividers and replay an exceptional result."""
from collections import Counter
import re
import shutil
from common import *

api_path=SCRATCH/"row-run-projection-suite/count-native.py"
code=api_path.read_text().replace('"stur","fdiv","sub"','"stur","fdiv","fdiv.2d","umaxp.4s","sub"')
code=code.replace("def invoke(cwd,*args):","def invoke(cwd,*args,input_data=None):")
code=code.replace("cwd=cwd,capture_output=True)","cwd=cwd,capture_output=True,input=input_data)")
code=code.replace('control=invoke(out,out/"linked"); actual=invoke(out,counted)', '''packet=form/"call.stdin"
    data=packet.read_bytes() if packet.exists() else None
    control=invoke(out,out/"linked",input_data=data); actual=invoke(out,counted,input_data=data)''')
api={}
exec(compile(code,str(api_path),'exec'),api)
records={}
for role,arm in (("A",BASE),("B",HERE/"qualified/arm/arm.json")):
    case=read(arm)["inventory"]["cases"]["gramschmidt"]
    assert case["original"]["object"]["sha256"]==case["decoded"]["object"]["sha256"]
    obj=valid(case["original"]["object"])
    phase=read(valid(case["original"]["metadata"]))["numeric_phases"][0]
    ops=api["disassemble"](obj)
    if role=="A":
        sites={0x052c:"normalization_loop_compare",0x0fc8:"row_dispatch_sub",
               0x0fe0:"scalar_divide",0x0fa8:"fallback_scalar_divide",0x1014:"packed_divide",
               0x0540:"normalization_mask_reduction"}
    else:
        q={pc:insn for pc,insn in ops.items() if 0x24c<=pc<=0x430}
        sites={p:"packed_divide" for p,i in q.items() if i["op"]=="fdiv.2d"}
        mask,=[p for p,i in q.items() if i["op"]=="umaxp.4s"]
        sites[mask]="normalization_mask_reduction"
        assert list(sites.values()).count("packed_divide")==10
    publication,=[p for p,i in ops.items() if p<0x120 and i["op"]=="mov"
                 and re.fullmatch(r"[wx]1, #(?:0xe9|233)",i["args"])]
    sites[publication]="private_publication"
    def observed(form, destination):
        report=api["run_counts"](form,destination,phase["symbol"],sites)
        totals=Counter()
        for x in report["sites"]: totals[x["group"]]+=x["hits_per_call"]
        return dict(totals)
    ordinary=observed(obj.parent,HERE/"division-probes"/role)
    assert ordinary["normalization_mask_reduction"]==30 and ordinary["private_publication"]==1
    if role=="A":
        assert ordinary["scalar_divide"]==600 and ordinary["packed_divide"]==0
        assert ordinary["normalization_loop_compare"]==630 and ordinary["row_dispatch_sub"]==600
    else:
        assert ordinary["packed_divide"]==300
    replay=HERE/"gram-replay/B/original"
    form=HERE/"zero-divisor-replay"/role
    form.mkdir(parents=True)
    for file in ("main.rs","layout.rs"):
        shutil.copy2(replay/file,form/file)
    shutil.copytree(replay/"compact_runtime",form/"compact_runtime")
    shutil.copy2(obj,form/"entry.o")
    packet=next(row for row in (replay/"ordinary.stdin").read_text().splitlines(keepends=True)
                if row.startswith("zero-norm ")).encode()*2
    (form/"call.stdin").write_bytes(packet)
    subprocess.run(["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg=entry.o","main.rs","-o","worker"],cwd=form,check=True)
    output=subprocess.check_output([form/"worker"],input=packet)
    (form/"call.stdout").write_bytes(output)
    exceptional=observed(form,HERE/"division-probes"/(role+"-zero-divisor"))
    assert exceptional["normalization_mask_reduction"]==2 and exceptional["private_publication"]==0
    if role=="B":
        assert exceptional["packed_divide"]==20
    records[role]={"ordinary":ordinary,"zero_divisor":exceptional,"Object_sha256":sha(obj),
                   "zero_divisor_output_sha256":hashlib.sha256(output).hexdigest(),
                   "phase":{k:phase[k] for k in ("code_bytes","stack_bytes")}}
assert records["A"]["zero_divisor_output_sha256"]==records["B"]["zero_divisor_output_sha256"]
write(HERE/"physical.json",records)
print(json.dumps(records,indent=2))
