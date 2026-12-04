import re
import runpy
import subprocess

from common import BASE, HERE, read, sha, valid, write

native = runpy.run_path(str(HERE / "count-native.py"))
arms = {role: read(path) for role, path in {"A": BASE, "B": HERE / "qualified/arm/arm.json"}.items()}
result = {}
for form in ("original", "decoded"):
    for role, arm in arms.items():
        rec = arm["inventory"]["cases"]["2mm"][form]
        obj = valid(rec["object"])
        numeric = read(valid(rec["metadata"]))["automatic_matrix_storage"]["arithmetic"]
        symbol = numeric["symbol"]
        asm = subprocess.check_output(["xcrun","llvm-objdump","-d",obj],text=True)
        code = native["disassemble"](obj)
        start = int(next(l for l in asm.splitlines() if f"<_{symbol}>:" in l).split()[0],16)
        end = start + numeric["code_bytes"]
        split={start,end}
        for at in range(start,end,4):
            ins = code[at]
            if ins["op"] == "b" or ins["op"].startswith(("b.","cb","tb")):
                split.add(at+4)
                match = re.search(r"0x([0-9a-f]+) <",ins["args"])
                if match and start <= int(match[1],16) < end:
                    split.add(int(match[1],16))
        bodies = {}
        for first,last in zip(sorted(split),sorted(split)[1:]):
            body = [(at,code[at]) for at in range(first,last,4)]
            products = [at for at,ins in body if ins["op"] == "fmul.2d"]
            if len(products) not in (4,16) or sum(ins["op"]=="fadd.2d" for _,ins in body)!=len(products):
                continue
            branch = body[-1][1]
            target = re.search(r"0x([0-9a-f]+) <",branch["args"])
            if not target or int(target[1],16) > first:
                continue
            bodies[products[0]] = {
                "one_term_bodies": int(len(products)==4),
                "four_term_bodies": int(len(products)==16),
                "products":len(products),
                "broadcast_loads":sum(ins["op"]=="ld1r.2d" for _,ins in body),
                "stack_vector_accesses":sum(ins["op"] in ("ldr","ldur","ldp","str","stur","stp") and ins["args"].startswith("q")
                                            and bool(re.search(r"\[(?:sp|x29)\b", ins["args"])) for _,ins in body),
                "reached_instructions":len(body),
            }
        counted = HERE / "reach" / role / form
        receipt = native["run_counts"](obj.parent,counted,symbol,dict.fromkeys(bodies,"ordered vector block"))
        (counted / "object.asm").write_text(asm)
        (counted/"object.asm").write_text(asm)
        assert bodies
        counts = {key:sum(site["hits_per_call"] * bodies[site["object_offset"]][key] for site in receipt["sites"])
                  for key in next(iter(bodies.values()))}
        result[f"{role}-{form}"] = {
            "counts_per_call": counts, "object_sha256":sha(obj),
            "trace_sha256":sha(counted/"counts.json"), "arithmetic":numeric,
        }
        print(form,role,counts,flush=True)
    before,after = (result[f"{key}-{form}"]["counts_per_call"] for key in "AB")
    assert before["products"] == after["products"] and after["four_term_bodies"] > 0
result["eligible_for_timing"] = all(
    result[f"B-{form}"]["counts_per_call"]["stack_vector_accesses"] == 0 and
    result[f"B-{form}"]["counts_per_call"]["broadcast_loads"] == result[f"A-{form}"]["counts_per_call"]["broadcast_loads"]
    for form in ("original","decoded"))
write(HERE/"physical-work.json",result)
