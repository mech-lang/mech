"""Compare exact historical Objects at two predeclared placements, with production and matched-worker controls."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import re
import runpy
import shutil
import subprocess
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent
BOUNDARIES = ("whole", "entry")
PLACEMENTS = {"ordered-128": 128, "ordered-256": 256}
CASES = {
    "gramschmidt": (SCRATCH / "covered-column-output/studies/covered-column-output/plan.json",
                   ("_mech_compact_allocate", "_mech_compact_numeric_5", "_mech_compact_closed_v2")),
    "3mm": (SCRATCH / "dense-packed-column-fringes/studies/packed-left-fringe-fusion/plan.json",
            ("_mech_compact_closed_v2", "_mech_compact_closed_dynamic", "_mech_compact_f64_products")),
}
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}
PREFIX = "_polybench_layout_prefix"
SUFFIX = "_polybench_layout_suffix"
MODULUS = (16, 32, 64, 128, 4096, 16384)

def digest(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def pin(path):
    return {"path": str(path), "sha256": digest(path)}

def pinned(ref):
    path = Path(ref["path"])
    assert digest(path) == ref["sha256"], path
    return path

def read(path):
    return json.loads(Path(path).read_text())

def write(path, value):
    with Path(path).open("x") as out:
        json.dump(value, out, indent=2, allow_nan=False)
        out.write("\n")

def capture(args, cwd=HERE):
    return subprocess.check_output([str(a) for a in args], cwd=cwd, env=ENV, text=True)

def checked_worker(actor):
    exe = Path(actor["argv"][0])
    assert digest(exe) == actor["sha256"]
    return exe

def make_anchor(directory, front, symbols):
    directory.mkdir(parents=True)
    order = directory / "order.txt"
    order.write_text("\n".join((PREFIX, *symbols, SUFFIX, "")))
    source = directory / "anchor.s"
    source.write_text(f""".text
.subsections_via_symbols
.p2align 14
.globl {PREFIX}
.no_dead_strip {PREFIX}
{PREFIX}:
.space {front}
.globl {SUFFIX}
.no_dead_strip {SUFFIX}
{SUFFIX}:
.space {320-front}
""")
    obj = source.with_suffix(".o")
    capture(("clang", "-c", source, "-o", obj))
    return obj, order

def symbol_map(executable):
    raw = capture(("nm", "-n", executable))
    return {name: int(address, 16) for address, name in
            re.findall(r"(?m)^([a-f0-9]+) [A-Za-z] (\S+)$", raw)}

def inspect(executable, symbols, directory):
    entries = symbol_map(executable)
    observed = {name: entries[name] for name in (*symbols, "_main")}
    observed.update({name: entries[name] for name in (PREFIX, SUFFIX) if name in entries})
    disassembly = capture(("xcrun", "llvm-objdump", "-d", executable))
    starts = sorted({value for value in entries.values()})
    bounds = [(observed[name], next(a for a in starts if a > observed[name]), name) for name in symbols]
    branches = {name: [] for name in symbols}
    stack = {name: [] for name in symbols}
    for addr, op, args in re.findall(r"(?m)^\s*([a-f0-9]+):\s+[a-f0-9]{8}\s+(\S+)\s*([^\n]*)", disassembly):
        pc = int(addr, 16)
        for low, high, name in bounds:
            if not low <= pc < high:
                continue
            if op in ("sub", "add", "stp", "ldp", "str", "ldr") and re.search(r"\bsp\b", args):
                stack[name].append((pc-low, op, args.strip()))
            if op in ("b", "cbz", "cbnz", "tbz", "tbnz") or op.startswith("b."):
                target = re.search(r"\b0x([a-f0-9]+)", args)
                if target and low <= (dest := int(target[1], 16)) < pc:
                    branches[name].append({
                        "address": hex(pc), "head": hex(dest), "function_offset": pc-low,
                        "head_offset": dest-low, "opcode": op,
                        "address_residues": {n: pc % n for n in MODULUS},
                        "head_residues": {n: dest % n for n in MODULUS},
                    })
    sections = capture(("xcrun", "llvm-objdump", "--macho", "--section-headers", executable))
    (directory / "sections.txt").write_text(sections)
    const = capture(("otool", "-s", "__TEXT", "__const", executable))
    constant_lines = [line.split(None, 1)[1] for line in const.splitlines()
                      if re.match(r"^[0-9a-f]{16}\s", line)]
    metadata = {"symbols": observed,
                "symbol_residues": {name: {n: addr % n for n in MODULUS} for name,addr in observed.items()},
                "backward_branches": branches, "stack_instructions": stack,
                "constant_section_sha256": hashlib.sha256("\n".join(constant_lines).encode()).hexdigest()}
    write(directory / "placements.json", metadata)
    return metadata

def relink(actor, boundary, folder, anchor, order):
    baseline = checked_worker(actor)
    source = baseline.parent
    folder.mkdir(parents=True)
    for name in ("entry.o", "packets.rs", "main.rs"):
        shutil.copyfile(source / name, folder / name)
    shutil.copytree(source / "compact_runtime", folder / "compact_runtime")
    if boundary == "whole":
        shutil.copyfile(source / "automatic.rs", folder / "automatic.rs")
    imports = capture(("nm", "-u", folder / "entry.o"))
    feature = ["--cfg", 'feature="compact-native-paired-outputs"'] if re.search(
        r"\b_mech_compact_allocate_f64_output_pair\b", imports
    ) else []
    config = ["--cfg", "automatic_storage"] if boundary == "whole" else []
    cmd = ["rustc", *feature, "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
           "-C", "link-arg=entry.o", "-C", f"link-arg=-Wl,-order_file,{order}", "-C", f"link-arg={anchor}",
           *config, "main.rs", "-o", "worker"]
    with (folder / "link.stderr").open("wb") as log:
        subprocess.run(cmd, cwd=folder, env=ENV, stderr=log, check=True)
    mode = (["whole"] if boundary == "whole" else []) + ["check"]
    executable = folder / "worker"
    expect = capture((baseline, *mode), cwd=source)
    actual = capture((executable, *mode), cwd=folder)
    assert expect == actual, (boundary, folder)
    (folder / "check.stdout").write_text(actual)
    assert digest(source / "entry.o") == digest(folder / "entry.o")
    return {**actor, "argv": [str(executable), *actor["argv"][1:]], "sha256": digest(executable)}

def compare_placement(first, second, symbols):
    a, b = first["symbols"], second["symbols"]
    shift = PLACEMENTS["ordered-256"] - PLACEMENTS["ordered-128"]
    assert all(b[name] - a[name] == shift for name in (*symbols, SUFFIX)), (a, b)
    assert b[PREFIX] == a[PREFIX] and b["_main"] == a["_main"], (a, b)
    assert first["constant_section_sha256"] == second["constant_section_sha256"]
    assert first["stack_instructions"] == second["stack_instructions"]
    for name in symbols:
        to_offsets = lambda rows: [(x["function_offset"], x["head_offset"], x["opcode"]) for x in rows]
        assert to_offsets(first["backward_branches"][name]) == to_offsets(second["backward_branches"][name])

def setup_case(case, prior_path, symbols):
    original = read(prior_path)
    sources = {key: pinned(ref) for key,ref in original["sources"].items()}
    protocol = runpy.run_path(str(sources["statistics"]))
    output = HERE / case
    output.mkdir()
    actors = {"production": {lane: original["actors"][lane][case] for lane in BOUNDARIES}}
    placements = {}
    fixed_objects = {}
    for lane in BOUNDARIES:
        fixed_objects[lane] = {}
        for role, actor in actors["production"][lane].items():
            executable = checked_worker(actor)
            if role == "C":
                continue
            fixed_objects[lane][role] = pin(executable.parent / "entry.o")
            directory = output / "production" / lane / role
            directory.mkdir(parents=True)
            inspect(executable, symbols, directory)
    for label, front in PLACEMENTS.items():
        anchor, order = make_anchor(output / label / "linker", front, symbols)
        actors[label] = {}
        placements[label] = {}
        for lane in BOUNDARIES:
            prior = actors["production"][lane]
            actors[label][lane] = {"C": prior["C"]}
            placements[label][lane] = {}
            for role in "AB":
                folder = output / label / lane / role
                actors[label][lane][role] = relink(prior[role], lane, folder, anchor, order)
                placements[label][lane][role] = inspect(folder / "worker", symbols, folder)
                assert digest(folder / "entry.o") == fixed_objects[lane][role]["sha256"]
    for lane in BOUNDARIES:
        for role in "AB":
            compare_placement(placements["ordered-128"][lane][role],
                              placements["ordered-256"][lane][role], symbols)
        for label in PLACEMENTS:
            at = placements[label][lane]
            assert all(at["A"]["symbols"][name] == at["B"]["symbols"][name] for name in symbols)
    for label, roles in (
        ("identical-production", ("production", "B", "production", "B")),
        ("baseline-shift", ("ordered-128", "A", "ordered-256", "A")),
        ("candidate-shift", ("ordered-128", "B", "ordered-256", "B")),
    ):
        left_layout, left, right_layout, right = roles
        actors[label] = {lane: {
            "A": actors[left_layout][lane][left], "B": actors[right_layout][lane][right],
            "C": actors["production"][lane]["C"],
        } for lane in BOUNDARIES}
    plans = []
    for label, sweep in actors.items():
        dest = output / label
        dest.mkdir(exist_ok=True)
        stages = {}
        for repetition in ("first", "second"):
            for lane in BOUNDARIES:
                key = repetition + "-" + lane
                experiment = f"anchored-placement/{case}/{label}"
                stages[key] = {"scope": [case], "population": [case], "group": "optimization", "lane": lane,
                               "seed": protocol["seed"](experiment, key),
                               "schedule": protocol["schedule"](experiment, key, [case])}
        out = dest / "plan.json"
        write(out, {"kind": "layout-diagnostic", "sources": original["sources"], "historical_plan": pin(prior_path),
                    "fixed_objects": fixed_objects, "actors": {k: {case: v} for k,v in sweep.items()},
                    "stages": stages, "placement": label, "case": case, "calls_timed_before_plan": 0})
        plans.append(pin(out))
    return plans

def run(freeze):
    pinned(freeze["driver"])
    for ref in freeze["plans"]:
        path = pinned(ref)
        plan = read(path)
        sources = {k: pinned(v) for k,v in plan["sources"].items()}
        runner = runpy.run_path(str(sources["runner"]))["measure_stage"]
        for stage in plan["stages"]:
            runner(SimpleNamespace(out=path.parent, stage=stage, action="run",
                                   plan_sha256=ref["sha256"], save_process_output=True), plan, sources)

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("mode", choices=["prepare", "run"])
args = p.parse_args()
if args.mode == "prepare":
    plans = [plan for case, (prior, symbols) in CASES.items() for plan in setup_case(case, prior, symbols)]
    write(HERE / "freeze.json", {"driver": pin(Path(__file__).resolve()), "plans": plans,
                                 "declared_placements": PLACEMENTS, "time_before_freeze": 0})
else:
    run(read(HERE / "freeze.json"))
