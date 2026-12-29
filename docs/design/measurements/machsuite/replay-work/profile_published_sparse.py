"""Profile the published sparse row worker and audit every reached numeric word."""
from argparse import ArgumentParser
from collections import Counter
from pathlib import Path
from statistics import median
import json
import re
import subprocess

from profile_backprop_regression import profile
import profile_sparse_rows as sparse
from profile_radix_hot_paths import OBJDUMP
from recover_workers import CLANG, digest, read, write

parser = ArgumentParser(description=__doc__)
parser.add_argument("compiler")
parser.add_argument("comparison", type=Path)
parser.add_argument("out", type=Path)
parser.add_argument("--role", choices=("A", "B"), default="A")
parser.add_argument("--size", choices=("small", "stock", "large"), action="append")
parser.add_argument("--mech-only", action="store_true")
parser.add_argument("--kernel", choices=("ellpack", "spmv"), default="ellpack")
args = parser.parse_args()
args.out.mkdir()
sampler = sparse.SAMPLER.read_text()
before = "h->pc>=begin&&h->pc<begin+width"
assert sampler.count(before) == 1
sparse.SAMPLER = args.out / "adjusted-sampler.c"
sparse.SAMPLER.write_text(sampler.replace(before, "h->pc>=begin-4096&&h->pc<begin+width")
    .replace("(intptr_t)(h->pc-begin)", "(intptr_t)h->pc-(intptr_t)begin"))
plan = read(args.comparison / "plan.json")
main = read(args.comparison / "results.json")
raw = args.comparison / "observations.jsonl"
assert digest(raw) == main["observation_sha256"]
commit = main["baseline" if args.role == "A" else "candidate"]
assert Path(args.compiler + "-compiler", "commit").read_text().strip() == commit
observations = [json.loads(row) for row in raw.read_text().splitlines()]

def instructions(binary, symbol, save):
    body = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=_" + symbol, binary], text=True)
    save.write_text(body)
    rows = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+(\S+)[ \t]*([^\n]*)", body)
    assert rows
    return [(int(pc, 16), word, op, operands.strip()) for pc, word, op, operands in rows]

cases = {}
for size in args.size or ("small", "stock", "large"):
    case = args.kernel + "/" + size
    actors = plan["actors"]["entry"]
    sample_roles = {k: {**v, "B": v[args.role]} for k,v in actors.items()}
    actor = actors[case][args.role]
    _, folder, reference, receipt, root, clang = sparse.build(
        Path(args.compiler + "-qualified"), sample_roles, args.out, args.kernel, size)
    symbols = subprocess.check_output([Path(CLANG).with_name("llvm-nm"), "-n", folder / "entry.o"], text=True)
    [symbol] = re.findall(r"(?m)^[a-f0-9]+ [tT] _(\.Lfn\d+)$", symbols)
    leaf = instructions(folder / "entry.o", symbol, folder / "leaf-object.asm")
    object_root = instructions(folder / "entry.o", "mech_compact_closed_v2", folder / "root-object.asm")
    raw_relocations = subprocess.check_output([OBJDUMP, "-r", folder / "entry.o"], text=True)
    (folder / "object-relocations.txt").write_text(raw_relocations)
    relocations = {int(offset, 16): (kind, target) for offset, kind, target in
        re.findall(r"(?m)^([0-9a-f]+)[ \t]+(ARM64_RELOC_\S+)[ \t]+(\S+)", raw_relocations)}
    layout = {}
    for lane in ("entry", "whole", "profile"):
        if lane == "profile":
            binary = folder / "mech-entry"
        else:
            timed = plan["actors"][lane][case][args.role]
            binary = Path(timed["path"], timed["binary"])
            assert digest(binary) == timed["binary_sha256"]
            assert digest(binary.parent / "entry.o") == receipt["object_sha256"]
        body = instructions(binary, symbol, folder / ("leaf-" + lane + ".asm"))[:len(leaf)]
        assert [word for _, word, _, _ in body] == [word for _, word, _, _ in leaf]
        roots = instructions(binary, "mech_compact_closed_v2", folder / ("root-" + lane + ".asm"))[:len(object_root)]
        relocated = []
        for (pc, word, op, operands), (obj_pc, expected, target_op, _) in zip(roots, object_root, strict=True):
            if word == expected:
                continue
            assert obj_pc in relocations, (size, lane, pc, word, expected)
            kind, target = relocations[obj_pc]
            if kind == "ARM64_RELOC_BRANCH26":
                assert op == target_op == "bl" and target == "_" + symbol
                assert int(operands.split()[0], 16) == body[0][0]
            elif kind == "ARM64_RELOC_GOT_LOAD_PAGE21":
                assert op == target_op == "adrp" and (int(word, 16) ^ int(expected, 16)) & 31 == 0
            else:
                assert kind == "ARM64_RELOC_GOT_LOAD_PAGEOFF12" and op in ("add", "ldr")
                assert (int(word, 16) ^ int(expected, 16)) & 1023 == 0
            relocated.append((hex(pc - roots[0][0]), kind, target, operands))
        layout[lane] = dict(root=hex(roots[0][0]), leaf=hex(body[0][0]), relocations=relocated)
        if lane == "profile":
            root = {pc - roots[0][0]: (op, operands) for pc, _, op, operands in roots}
            profile_leaf = {pc - roots[0][0]: (op, operands) for pc, _, op, operands in body}
            assert not (profile_leaf.keys() & root.keys()) and min(profile_leaf) >= -4096
    rows = [r["time_ns"] for r in observations if r["case"] == case and r["lane"] == "entry"]
    assert len(rows) == 48
    assert actor["output_sha256"] == receipt["qualified"]["entry"]["output_sha256"]
    record = dict(object=receipt["object_sha256"], allocation_telemetry=receipt["qualified"]["entry"]["storage"],
                  leaf_instructions=len(leaf), layout=layout, samples={})
    cases[case] = record
    jobs = [(args.role, "Mech", 173), ("C", "Clang", 173),
            ("C", "Clang", 277), (args.role, "Mech", 277)]
    for role, name, period in jobs:
        if args.mech_only and role == "C":
            continue
        count = max(256, int(1.2e9 / median(x[role] for x in rows)))
        if role == args.role:
            data = profile(actor, folder, (root, profile_leaf), count, period)
            assert data["symbols"]["ordered fold"] > 100
        else:
            data = sparse.profile_c(folder, reference, clang, count, period)
            assert data["symbols"]["entry"] > 100
        data["total"] = sum(data["symbols"].values())
        print(size, name, period, data["total"], Counter(data["symbols"]).most_common(7),
              [(r["op"], r["operands"], r["count"]) for r in data["hot"][:4]], flush=True)
        record["samples"][name + "-" + str(period)] = data
        write(args.out / "results.json", dict(commit=commit, cases=cases))
