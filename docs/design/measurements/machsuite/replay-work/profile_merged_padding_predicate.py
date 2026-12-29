"""Find the hot executed instructions in the current stock sparse-row kernel.

This is a warm diagnostic. Only the matched case observations determine timings.
"""
from collections import Counter
from pathlib import Path
from statistics import median
import json
import re
import subprocess
import sys

from profile_backprop_regression import profile
import profile_sparse_rows as sparse
from profile_sparse_rows import build, profile_c
from profile_radix_hot_paths import OBJDUMP
from recover_workers import CLANG, digest, read, write

stem, parent, role = sys.argv[1:4]
assert role in ('A','B')
case = "ellpack/stock"
match = Path(stem + "-matched")
out = Path(stem + "-ellpack-hot-profile-" + role)
out.mkdir()
sampler = sparse.SAMPLER.read_text()
before = "h->pc>=begin&&h->pc<begin+width"
assert sampler.count(before) == 1
sampler = sampler.replace(before, "h->pc>=begin-4096&&h->pc<begin+width")
sampler = sampler.replace("(intptr_t)(h->pc-begin)", "(intptr_t)h->pc-(intptr_t)begin")
sparse.SAMPLER = out / "adjusted-sampler.c"
sparse.SAMPLER.write_text(sampler)
plan = read(match / "plan.json")
main = read(match / "results.json")
raw = match / "observations.jsonl"
assert digest(raw) == main["observation_sha256"]
actors = {k: dict(v, B=v[role]) for k,v in plan["actors"]["entry"].items()}
actor = actors[case]["B"]
_, folder, reference, receipt, root, clang = build(
    Path((parent if role=="A" else stem) + "-qualified"), actors, out, "ellpack", "stock")
symbol_output = subprocess.check_output([Path(CLANG).with_name("llvm-nm"), "-n", folder / "entry.o"], text=True)
[symbol] = re.findall(r"(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$", symbol_output)

def read_instructions(binary, entry, name):
    text = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=_" + entry, binary], text=True)
    (folder / (name + ".asm")).write_text(text)
    rows = re.findall(r"(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(\S+)\s*([^\n]*)", text)
    assert rows
    return [(int(pc, 16), word, op, args.strip()) for pc, word, op, args in rows]

leaf = read_instructions(folder / "entry.o", symbol, "leaf-object")
locations = {}
for lane in ("entry", "whole", "profile"):
    if lane == "profile":
        binary = folder / "mech-entry"
    else:
        timed = plan["actors"][lane][case][role]
        binary = Path(timed["path"], timed["binary"])
        assert digest(binary) == timed["binary_sha256"]
        assert digest(binary.parent / "entry.o") == receipt["object_sha256"]
    body = read_instructions(binary, symbol, "leaf-" + lane)
    assert [word for _, word, _, _ in body[:len(leaf)]] == [word for _, word, _, _ in leaf]
    locations[lane] = body[0][0]
    if lane == "profile":
        profile_root = read_instructions(binary, "mech_compact_closed_v2", "root-profile")
        base = profile_root[0][0]
        profile_leaf = {pc - base: (op, args) for pc, _, op, args in body[:len(leaf)]}
        assert not (profile_leaf.keys() & root.keys()) and min(profile_leaf) >= -4096

rows = [x["time_ns"] for text in raw.read_text().splitlines()
        if (x := json.loads(text))["case"] == case and x["lane"] == "entry"]
assert len(rows) == 48
result = dict(commit=main["baseline" if role=="A" else "candidate"], object=receipt["object_sha256"],
              leaf=len(leaf), addresses={k:hex(v) for k,v in locations.items()}, samples={})
schedule = (("Mech", role, 173), ("Mech", role, 277))
if role=="B":
    schedule = (schedule[0], ("Clang", "C", 173), ("Clang", "C", 277), schedule[1])
for name, site, period in schedule:
    count = max(256, int(1.2e9 / median(x[site] for x in rows)))
    if site != "C":
        data = profile(actor, folder, (root, profile_leaf), count, period)
        assert data["symbols"]["ordered fold"] > 100
    else:
        data = profile_c(folder, reference, clang, count, period)
        assert data["symbols"]["entry"] > 100
    data["total"] = sum(data["symbols"].values())
    print(name, period, data["total"], Counter(data["symbols"]).most_common(4),
          [(r["op"], r["operands"], r["count"]) for r in data["hot"][:5]], flush=True)
    result["samples"][name + "-" + str(period)] = data
    write(out / "results.json", result)
