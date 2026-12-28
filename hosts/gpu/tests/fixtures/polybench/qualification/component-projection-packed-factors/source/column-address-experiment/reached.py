"""Count work on the existing, bit-matching benchmark Objects without timing them."""
from collections import Counter
from common import *

api_path = SCRATCH / "row-run-projection-suite/count-native.py"
code = api_path.read_text().replace(
    '"ldp","stp","orr","mov","and.16b","cmeq.2d"',
    '"ldp","stp","orr","mov","and.16b","cmeq.2d","dup.2d","fsub.2d","lsl"',
)
api = {}
exec(compile(code, str(api_path), 'exec'), api)
arms = {"A": BASE, "B": HERE/"qualified/arm/arm.json"}
spans = {"A": (0x1288, 0x1698, "lsl"), "B": (0x1064, 0x12c4, "ldr")}
report = {}
for role,path in arms.items():
    case = read(path)["inventory"]["cases"]["gramschmidt"]
    assert case["original"]["object"]["sha256"] == case["decoded"]["object"]["sha256"]
    obj = valid(case["original"]["object"])
    phase = read(valid(case["original"]["metadata"]))["numeric_phases"][0]
    assert phase["private_map_phase"]["register_projection"]
    first,last,first_op = spans[role]
    ops = api["disassemble"](obj)
    assert ops[first]["op"]==first_op and ops[last]["op"]=="b"
    sites = {}
    for pc,o in ops.items():
        mnemonic,args = o["op"],o["args"]
        if first <= pc < last:
            if mnemonic in ("ldr","ldur","str","stur"):
                group = "pair_stack" if "[sp" in args else "pair_"+mnemonic
            elif mnemonic in ("fmul.2d","fadd.2d","fsub.2d","dup.2d","mov.16b","cmeq.2d"):
                group = "pair_lane_multiply" if mnemonic == "fmul.2d" and "[" in args else "pair_"+mnemonic
            elif mnemonic in ("add","mov","lsl"):
                group = "pair_address_or_induction"
            else:
                continue
            sites[pc] = group
    sites[0x00ac] = "publication_scan_load"
    receipt = api["run_counts"](obj.parent, HERE/"probes"/role, phase["symbol"], sites)
    counts = Counter()
    for site in receipt["sites"]:
        counts[site["group"]] += site["hits_per_call"]
    report[role] = {"phase": {k:phase[k] for k in ("code_bytes", "stack_bytes", "symbol")},
                    "Object_sha256":sha(obj),"counts":dict(counts)}
a, b = (r["counts"] for r in report.values())
assert b["pair_lane_multiply"] == a["pair_fmul.2d"] == (210*40)
assert a["pair_stack"] == 210*14 and b.get("pair_stack",0) == 0
for key,num in (("pair_fadd.2d",20),("pair_fsub.2d",20),("pair_cmeq.2d",1),("pair_ldr",40),("pair_str",21)):
    assert a[key] == b[key] == 210*num, (key,a[key],b[key])
assert a["publication_scan_load"] == b["publication_scan_load"] == 300
packed = read(SCRATCH/"projection-packed-factors/physical.json")
assert packed["A"]["Object_sha256"] == report["A"]["Object_sha256"]
assert b["pair_address_or_induction"] <= 4*210
report["packing_alone"] = packed["B"]
write(HERE/"physical.json",report)
print(json.dumps(report,indent=2))
