import re
import runpy
import subprocess

from common import BASE, HERE, read, sha, valid
from trials import signatures

native = runpy.run_path(str(HERE / "count-native.py"))
arms = {"A": read(BASE), "B": read(HERE / "qualified/arm/arm.json")}
assert signatures(arms["A"], "doitgen") == signatures(arms["B"], "doitgen")
stores = {
    ("gemm", "A"): (0x1EA0, 0x1EA4, 0x1EA8, 0x1EB0, 0x1EB8, 0x1EC0, 0x1EC4, 0x1ECC),
    ("gemm", "B"): (),
    ("atax", "A"): range(0x1C20, 0x1C40, 4),
    ("atax", "B"): range(0x1C28, 0x1C48, 4),
}
loads = {
    "gemm": range(0x150C, 0x152C, 4),
    "atax": range(0x1494, 0x14A8, 4),
}
symbol = "mech_compact_closed_v2"
result = {}
for name in ("gemm", "atax"):
    result[name] = {}
    for form in ("original", "decoded"):
        result[name][form] = {}
        for role, arm in arms.items():
            actor = arm["inventory"]["cases"][name][form]
            obj = valid(actor["object"])
            plan = read(valid(actor["metadata"]))["automatic_matrix_storage"]
            code = native["disassemble"](obj)
            asm = subprocess.check_output(["xcrun", "llvm-objdump", "-dr", obj], text=True)
            start = int(next(line for line in asm.splitlines() if f"<_{symbol}>:" in line).split()[0], 16)
            end = start + plan["ordinary_entry"]["code_bytes"]
            math_calls = [
                (int(at, 16), target)
                for at, target in re.findall(r"([0-9a-f]+):\s+ARM64_RELOC_BRANCH26\s+(_mech_compact_f64_\w+)", asm)
                if start <= int(at, 16) < end
            ]
            expected_calls = (1 if role == "A" else 0) if name == "gemm" else (2 if role == "A" else 1)
            assert len(math_calls) == expected_calls, math_calls
            sites = {}
            for pc in stores[name, role]:
                op, args = code[pc]["op"], code[pc]["args"]
                assert op == "stur" and "[sp" in args, code[pc]
                sites[pc] = "packet_store"
            if role == "A":
                for pc in loads[name]:
                    assert code[pc]["op"] == "ldr" and "[x0" in code[pc]["args"], code[pc]
                    sites[pc] = "packet_load"
            else:
                for pc in range(start, end, 4):
                    if code[pc]["op"] in ("fmul", "fmul.2d"):
                        sites[pc] = "inline_multiply"
            point = HERE / "counted" / name / form / role
            trace = native["run_counts"](obj.parent, point, symbol, sites)
            counts = {label: sum(probe["hits_per_call"] for probe in trace["sites"] if probe["group"] == label)
                      for label in ("packet_store", "packet_load", "inline_multiply")}
            assert counts["packet_store"] == (8 if role == "A" else 0), counts
            assert counts["packet_load"] == (len(loads[name]) if role == "A" else 0), counts
            assert (counts["inline_multiply"] > 0) == (role == "B"), counts
            result[name][form][role] = {
                "counts_per_call": counts,
                "object_sha256": sha(obj),
                "ordinary_entry": plan["ordinary_entry"],
                "potential_internal_calls": math_calls,
                "trace_sha256": sha(point / "counts.json"),
            }
            print(name, form, role, counts, plan["ordinary_entry"], flush=True)
result["doitgen_full_worker_identity"] = True
from common import write
write(HERE / "physical.json", result)
