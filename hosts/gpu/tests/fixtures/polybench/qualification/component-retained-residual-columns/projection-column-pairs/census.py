"""Count reached residual writes and the hottest loop on the exact qualified Objects."""
import re
import runpy
from concurrent.futures import ThreadPoolExecutor
from common import *

probe = runpy.run_path(str(HERE/"count-native.py"))
roots = {"A": BASE.parent.parent/"entry", "B": HERE/"qualified/entry"}
expected_hash = {
    "A": "928c0b4f1d7c490968835d1a46da2797427e1e670b44efd54b422b9994d215dc",
    "B": "da16b10b4a5480f2817c690ef14aebbf997398460dcfa87476c94778f713eb2e",
}
mem = {"ldp", "ldr", "ldur", "stp", "str", "stur"}
arithmetic = {"fmul", "fmul.2d", "fmul.d", "fadd", "fadd.2d", "fsub", "fsub.2d", "fdiv", "fdiv.2d", "fsqrt"}

def inspect(job):
    role, form = job
    root = roots[role]/"gramschmidt"/form
    obj = root/"entry.o"
    assert sha(obj) == expected_hash[role]
    phase, = read(root/"entry.metadata.json")["numeric_phases"]
    symbol = phase["symbol"]
    start = probe["MACH"]["symbol"](HERE,obj,symbol)
    end = start + phase["code_bytes"]
    ops = {pc-start: op for pc,op in probe["disassemble"](obj).items() if start<=pc<end}

    if role == "A":
        residual = {pc for pc in ops if
            (0x554 <= pc <= 0x684 or 0x7bc <= pc <= 0x8ec or 0xb00 <= pc <= 0xd70)
            and ops[pc]["op"] == "str"}
        # Operand bases observed through the preceding signed checked loop.
        assert [(sum(ops[pc]["args"].startswith(prefix) for pc in residual)) for prefix in ["d", "q"]] == [20,60]
    else:
        residual={0x105c}
        for pc,i in ops.items():
            if not (0x1060 <= pc < 0x12b4 or 0x1638 <= pc < 0x1878):
                continue
            if i["op"] == "add" and re.match(r"x\d+, x15,",i["args"]):
                to=i["args"].split(",")[0]
                store=ops[pc+4]
                assert store["op"]=="str" and re.fullmatch(fr"d\d+, \[{to}, x1\]",store["args"])
                residual.add(pc+4)
        assert len(residual)==40
    extracted={}
    for pc,inst in ops.items():
        op,args=inst["op"],inst["args"]
        if pc in residual:
            extracted[pc+start]="residual store"
        elif role=="B" and 0xe08 <= pc < 0xf80 and (op in mem or op in arithmetic):
            extracted[pc+start]="retained inner "+op
        elif op in mem and re.match(r"[dq]\d+,",args) and "[" in args:
            extracted[pc+start]=("sp " if "[sp" in args else "via pointer ")+op
        elif op in arithmetic:
            extracted[pc+start]=op
    out=HERE/"reach"/role/form
    trace=probe["run_counts"](root,out,symbol,extracted)
    counts={}
    cells=0
    for site in trace["sites"]:
        if site["group"]=="residual store":
            cells += site["hits_per_call"] * (2 if site["args"].startswith("q") else 1)
        counts[site["group"]]=counts.get(site["group"],0)+site["hits_per_call"]
    assert cells == {"A":8700,"B":600}[role], (role,form,cells)
    if role == "B":
        assert counts["retained inner str"] == 210
        assert counts["retained inner ldr"] == 2310
        assert counts["retained inner fsub.2d"] == 4200
    report={"object_sha256":sha(obj),"trace_sha256":sha(out/"counts.json"),
            "liveout_sha256":trace["full_output_sha256"],"numerical_body_residual_cells_stored":cells,
            "counts":counts,"code_bytes":phase["code_bytes"],"stack_bytes":phase["stack_bytes"]}
    print(role,form,report,flush=True)
    return report

results={role:{} for role in roots}
jobs=[(role,form) for role in roots for form in ("original","decoded")]
with ThreadPoolExecutor(max_workers=2) as pool:
    for (role,form),result in zip(jobs,pool.map(inspect,jobs)):
        results[role][form]=result
assert len({v["liveout_sha256"] for rows in results.values() for v in rows.values()})==1
write(HERE/"physical-work.json",results)
