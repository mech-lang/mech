from common import *
import re

name="streamed-product-register-seed"
plan=read(HERE/"studies"/name/"plan.json")
recheck=read(HERE/"studies"/(name+"-recheck")/"plan.json")
assert plan["arms"]==recheck["arms"]
case=next(row for row in read(FIXTURE/"cases.json")["cases"] if row["name"]=="atax")
shared,extent=case["inputs"]["A"]["shape"]
assert case["inputs"]["x"]["shape"]==[extent,1]

def arithmetic(role,form):
    arm=read(valid(plan["arms"][role]))
    obj=valid(arm["inventory"]["cases"]["atax"][form]["object"])
    selected=read(obj.with_suffix(".metadata.json"))["automatic_matrix_storage"]["streamed_column_product"]
    assert selected["reached_scratch_slots"]==0
    routine=selected["arithmetic"]
    assert routine["symbol"]=="mech_compact_f64_streamed_product_column"
    assembly=subprocess.check_output(["otool","-tvV","-p","_"+routine["symbol"],obj],text=True)
    lines=assembly.splitlines()[3:]
    start=int(lines[0].split()[0],16)
    reached=[(int(addr,16),op,operands) for line in lines
             if (m:=re.match(r"^([0-9a-f]+)\t([^\t]+)\t(.*)",line))
             for addr,op,operands in [m.groups()]
             if int(addr,16)<start+routine["code_bytes"]]
    by_address={addr:(op,operand) for addr,op,operand in reached}
    report={**routine,"object_sha256":sha(obj)}
    if role=="B":
        # The checked nonempty path jumps directly past the empty-axis zero
        # store loop. Its first tile adds the products to the zero register.
        nonempty=next((addr,operand) for addr,op,operand in reached if op=="cbnz")
        seed=int(nonempty[1].split(", ")[-1],16)
        assert nonempty[0]<seed
        assert any(nonempty[0]<addr<seed and op=="str" and "[x1" in operands
                   for addr,op,operands in reached)
        witness=[]
        for addr,op,operands in reached:
            if addr<seed or op!="movi.16b" or operands.split(", ")[-1]!="#0x0":continue
            zero=operands.split(", ")[0]
            before=by_address.get(addr-4)
            after=[by_address.get(addr+4*i) for i in range(1,5)]
            if before and before[0]=="ldr" and [x[0] if x else None for x in after]==[
                    "dup.2d","fmul.2d","fadd.2d","str"] and after[2][1].split(", ")[1]==zero:
                assert "[" in before[1] and "[" in after[3][1]
                assert before[1].split("[",1)[1].split(",",1)[0].split("]")[0] != after[3][1].split("[",1)[1].split(",",1)[0].split("]")[0]
                witness.append([f"{at:x}" for at in range(addr-4,addr+20,4)])
        assert len(witness)==2,witness
        report["first_row_zero_register_code_addresses"]=witness
    else:
        assert any(op=="str" and "[x1" in operands for _,op,operands in reached)
    if form=="original":
        (HERE/f"{role}.asm").write_text(assembly)
    return report

forms={form:{role:arithmetic(role,form) for role in "AB"} for form in ("original","decoded")}
assert forms["original"]==forms["decoded"]
edges=read(HERE/"edge-B/qualification.json")
calls=sum(lane["calls"] for case in edges.values() for form in case.values() for lane in form["runs"].values())
write(HERE/"physical.json",{"forms":forms,"shared_axis_rows":shared,"output_rows":extent,
    "zero_stores_removed_f64":extent,"initial_reloads_removed_f64":extent,
    "zero_store_bytes_removed":extent*8,"initial_reload_bytes_removed":extent*8,
    "edge_calls_per_compiler":calls,"edge_evidence":sha(HERE/"edge-B/qualification.json")})
print(f"Omitted {extent} zero stores and {extent} first accumulator reloads per MINI call in both forms. {calls} linked comparisons passed.")
