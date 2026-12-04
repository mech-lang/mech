"""Trace AArch64 load/splat selection in original and decoded automatic products."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
REPO = Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
BASE = HERE.parent / "grouped-projection-isolated/qualified/entry"
FIXTURES = REPO / "hosts/gpu/tests/fixtures/polybench"

def trace(case, form, replicate, blocks):
    variant = "retained" if replicate else "plain"
    if blocks:
        variant += "-ordered"
    path = HERE / "trace" / case / form / variant
    path.mkdir(parents=True, exist_ok=False)
    original = BASE / case / form
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    env = {name: value for name, value in os.environ.items()
           if not name.startswith(("MECH_", "DYLD_", "LD_"))}
    env["MECH_TRACE_PRODUCT_SPLATS"] = "1"
    if replicate:
        env["MECH_TRIAL_PRODUCT_LOAD_SPLATS"] = "1"
    if blocks:
        env["MECH_TRIAL_ORDERED_PRODUCT_BLOCKS"] = "1"
    obj = path / "entry.o"
    with (path / "emit.log").open("w") as log:
        subprocess.run([HERE / "compiler", FIXTURES / (case + ".mec"),
                        original / "inputs.json", "0", f"{mode}={obj}"], cwd=REPO,
                       env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
    if not replicate and not blocks:
        assert obj.read_bytes() == (original / "entry.o").read_bytes(), (case, form)
    math = json.loads((path / "entry.metadata.json").read_text())["automatic_matrix_storage"]["arithmetic"]
    symbol = "_" + math["symbol"]
    asm = subprocess.check_output(["xcrun", "llvm-objdump", "-d", "-r", obj], text=True)
    (path / "entry.asm").write_text(asm)
    start = int(re.search(rf"(?m)^([0-9a-f]+) <{symbol}>:$", asm)[1], 16)
    end = start + math["code_bytes"]
    lines = re.findall(r"(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(\S+)", asm)
    counts = Counter(op for pc, op in lines if start <= int(pc, 16) < end)
    lines = (path / "emit.log").read_text().splitlines()
    body = next(i for i, line in enumerate(lines)
                if line.startswith("product-body mech_compact_f64_products "))
    unique = {tuple(line.split(" ", 4)[1:]): line.split(" ", 4)[-1]
              for line in lines[body+1:] if line.startswith("load-splat ")}
    assert unique, (case, form, variant)
    reasons = Counter(unique.values())
    return {"case": case, "form": form, "variant": variant, "arithmetic": math,
            "trace_sites": dict(reasons),
            "load_and_replicate": counts["ld1r.2d"], "replicate_register": counts["dup.2d"],
            "packed_multiplies": counts["fmul.2d"],
            "object_sha256": hashlib.sha256(obj.read_bytes()).hexdigest()}

jobs = [(case, form, replicate, blocks)
        for case in ("2mm", "3mm")
        for form in ("original", "decoded")
        for blocks in ((False, True) if case == "2mm" else (False,))
        for replicate in (False, True)]
with ThreadPoolExecutor(4) as pool:
    summaries = list(pool.map(lambda args: trace(*args), jobs))
(HERE / "lowering-summary.json").write_text(json.dumps(summaries, indent=2) + "\n")
for s in summaries:
    print(s["case"], s["form"], s["variant"], s["load_and_replicate"], s["replicate_register"], s["trace_sites"])
