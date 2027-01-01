from collections import Counter
import re
import runpy
import subprocess

from common import BASE, HERE, read, sha, valid, write

native = runpy.run_path(str(HERE / "count-native.py"))
arms = {"A": read(BASE), "B": read(HERE / "qualified/arm/arm.json")}
evidence = {}
for name in ("gemm", "atax"):
    evidence[name] = {}
    for role, arm in arms.items():
        case = arm["inventory"]["cases"][name]["original"]
        obj = valid(case["object"])
        plan = read(valid(case["metadata"]))["automatic_matrix_storage"]
        if role == "B":
            section = plan["ordinary_entry"]
        elif name == "gemm":
            section = plan["arithmetic"]
        else:
            section = plan["streamed_column_product"]["arithmetic"]
        symbol = section["symbol"]
        code = native["disassemble"](obj)
        asm = subprocess.check_output(["xcrun", "llvm-objdump", "-d", obj], text=True)
        start = int(next(line for line in asm.splitlines() if f"<_{symbol}>:" in line).split()[0], 16)
        end = start + section["code_bytes"]
        edges = {start, end}
        for at in range(start, end, 4):
            op = code[at]["op"]
            if op == "b" or op.startswith(("b.", "cb", "tb")):
                edges.add(at + 4)
                target = re.search(r"0x([0-9a-f]+) <", code[at]["args"])
                if target and start <= int(target[1], 16) < end:
                    edges.add(int(target[1], 16))
        bodies = {}
        for first, last in zip(sorted(edges), sorted(edges)[1:]):
            body = {i: code[i] for i in range(first, last, 4)}
            indicator = next((i for i, ins in body.items() if ins["op"] in ("fmul", "fmul.2d")), None)
            if indicator is not None:
                bodies[indicator] = body
        label = HERE / "attribution" / ("counted-" + name + "-" + role)
        record = native["run_counts"](obj.parent, label, symbol, dict.fromkeys(bodies, "F64 multiply block"))
        counts = Counter()
        for site in record["sites"]:
            hits = site["hits_per_call"]
            body = bodies[site["object_offset"]]
            counts["reached_instructions"] += hits * len(body)
            for ins in body.values():
                op, args = ins["op"], ins["args"]
                counts[op] += hits
                if op.startswith(("ld", "st")) and ("[sp" in args or "[x29" in args):
                    counts["stack_access_in_measured_block"] += hits
        print(name, role, dict(counts), flush=True)
        evidence[name][role] = {
            "measured_operation_blocks": counts, "Object_sha256": sha(obj), "symbol": symbol,
            "counted_trace_sha256": sha(label / "counts.json"),
        }
write(HERE / "attribution/physical.json", evidence)
