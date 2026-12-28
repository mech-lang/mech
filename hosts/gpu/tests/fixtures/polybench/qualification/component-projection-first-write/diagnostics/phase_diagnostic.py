"""Measure the pieces of one selected, unchanged Gram–Schmidt native entry."""
from collections import OrderedDict
import json
from pathlib import Path
import random
import re
import shutil
from statistics import median
import struct
import subprocess
import sys

from cache_diagnostic import HERE, PLAN, branch, file_offset, sha, run

REPO = Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
sys.path.insert(0, str(REPO / "scripts"))
qualify = __import__("qualify-polybench-compact-call")

SITES = OrderedDict([
    ("entry", (0x004, 0xA9BF7BFD)),
    ("before_allocation", (0x390, 0xAA0303E1)),
    ("after_allocation", (0x39C, 0xF84303F4)),
    ("after_copies", (0x408, 0xF9792FE2)),
    ("before_phase", (0x464, 0xF97AF3E2)),
    ("after_phase", (0x46C, 0xD2801D22)),
    ("return", (0x97C, 0xA8C17BFD)),
])
SLICES = ("admission", "allocation", "copies", "packet", "projection", "publication")
PINNED_OBJECT = "3678c3e3cfaf9f1b8ef46f19296d62cffac5c172bb14aa4c8dcc81f2c21e60d9"

def call(*args, cwd=HERE):
    return subprocess.check_output(list(map(str, args)), cwd=cwd, text=True)

def matches(original, clone, symbol, expected=None):
    def location(path):
        table = {name: int(addr, 16) for addr,name in re.findall(
            r"(?m)^([0-9a-f]+) [Tt] (\S+)$", call("nm", "-n", path))}
        image = path.read_bytes()
        address = table[symbol]
        from_hex = file_offset(image, address)
        return address, from_hex, image
    old_addr, old_off, old = location(original)
    addr, off, image = location(clone)
    if expected is not None:
        assert image[off:off+expected] == old[old_off:old_off+expected], (symbol, hex(addr), hex(old_addr))
    return {"ordinary": old_addr, "diagnostic": addr,
            "delta": addr-old_addr, "same_low_8_bits": old_addr%256 == addr%256}

def actors_for(ordinary, boundary):
    folder = HERE / f"{boundary}-probe"
    folder.mkdir(exist_ok=True)
    for item in ("main.rs", "automatic.rs", "packets.rs", "entry.o"):
        source = ordinary.parent / item
        if source.exists():
            shutil.copyfile(source, folder / item)
    shutil.copytree(ordinary.parent / "compact_runtime", folder / "compact_runtime", dirs_exist_ok=True)
    assert sha(folder / "entry.o") == PINNED_OBJECT
    rust = folder / ("main.rs" if boundary == "entry" else "automatic.rs")
    text = rust.read_text()
    assert text.count("flush_cache();")==1
    text = text.replace("flush_cache();",
                        'if std::env::var_os("PB_DIAGNOSTIC_NO_SWEEP").is_none() { flush_cache(); }')
    rust.write_text(text)
    asm = [".text", ".p2align 2"]
    for i, (_, original) in enumerate(SITES.values()):
        mark = f"_pb_mark_{i}"
        asm += [f".globl {mark}", f".no_dead_strip {mark}", f"{mark}:",
            "sub sp, sp, #160", "stp x16, x17, [sp]", "isb", "mrs x17, cntvct_el0",
            "adrp x16, _pb_ticks@PAGE", "add x16, x16, _pb_ticks@PAGEOFF",
            f"str x17, [x16, #{i*8}]", "ldp x16, x17, [sp]", "add sp, sp, #160",
            f".long 0x{original:08x}", f".globl {mark}_return", f"{mark}_return:", "nop"]
    (folder / "marks.s").write_text("\n".join(asm) + "\n")
    (folder / "ticks.c").write_text(r'''
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
uint64_t pb_ticks[7];
__attribute__((destructor)) static void print_ticks(void) {
    uint64_t hz;
    __asm__ volatile("mrs %0, cntfrq_el0" : "=r"(hz));
    fprintf(stderr, "ticks %" PRIu64, hz);
    for (unsigned i = 0; i < sizeof(pb_ticks)/sizeof(uint64_t); ++i)
      fprintf(stderr, " %" PRIu64, pb_ticks[i]);
    fputc('\n', stderr);
}
''')
    call("clang", "-c", "marks.s", "-o", "marks.o", cwd=folder)
    call("clang", "-c", "ticks.c", "-o", "ticks.o", cwd=folder)
    cmd = ["rustc", "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
           "-C", "link-arg=entry.o", "-C", "link-arg=marks.o", "-C", "link-arg=ticks.o"]
    if boundary == "whole":
        cmd += ["--cfg", "automatic_storage"]
    linked = folder / "inactive"
    call(*qualify.compact_runtime_link(cmd + ["main.rs", "-o", linked], folder / "entry.o"),
         cwd=folder)
    layout = {sym: matches(ordinary, linked, sym) for sym in (
        "_mech_compact_closed_v2", "_mech_compact_numeric_5", "_mech_compact_allocate_f64_output_group")}
    symbols = {name: int(addr,16) for addr,name in re.findall(
        r"(?m)^([0-9a-f]+) [Tt] (\S+)$", call("nm", "-n", linked))}
    base = symbols["_mech_compact_closed_v2"]
    image = bytearray(linked.read_bytes())
    raw = bytes(image)
    changed = []
    for i, (offset, word) in enumerate(SITES.values()):
        address = base + offset
        old = file_offset(image, address)
        target = symbols[f"_pb_mark_{i}"]
        resumed = symbols[f"_pb_mark_{i}_return"]
        trampoline_end = file_offset(image, resumed)
        assert struct.unpack_from("<I", image, old)[0] == word
        assert struct.unpack_from("<I", image, trampoline_end)[0] == 0xD503201F
        struct.pack_into("<I", image, old, branch(address, target))
        struct.pack_into("<I", image, trampoline_end, branch(resumed, address+4))
        changed += [old,trampoline_end]
    marked = folder / "active"
    marked.write_bytes(image)
    marked.chmod(0o755)
    for offset in changed:
        image[offset:offset+4] = raw[offset:offset+4]
    assert image == raw
    call("codesign", "--force", "--sign", "-", marked)
    call("codesign", "--verify", marked)
    return linked, marked, layout

def measure(worker, arg, sweep, markers, before):
    import os
    env = dict(os.environ)
    if not sweep:
        env["PB_DIAGNOSTIC_NO_SWEEP"] = "1"
    proc = subprocess.run([worker, arg], capture_output=True, check=True, text=True, env=env)
    lines = proc.stdout.splitlines()
    sample, = (float(row.split()[1]) for row in lines if row.startswith("sample "))
    assert [row for row in lines if not row.startswith("sample ")] == before
    data = {"total": sample}
    if markers:
        ticks, = (row.split()[1:] for row in proc.stderr.splitlines() if row.startswith("ticks "))
        hz, *marks = map(int,ticks)
        assert len(marks) == 7 and 0 < marks[0] < marks[-1]
        assert all(x <= y for x, y in zip(marks,marks[1:]))
        data.update(zip(SLICES, ((y-x)/hz for x,y in zip(marks,marks[1:]))))
    return data

def main():
    plan = json.loads(PLAN.read_text())
    result = {}
    for boundary in ("entry", "whole"):
        pins = plan["actors"][boundary]["gramschmidt"]
        ordinary, strict = (Path(pins[k]["argv"][0]) for k in ("B","C"))
        assert sha(ordinary) == pins["B"]["sha256"] and sha(strict) == pins["C"]["sha256"]
        inactive, active, layout = actors_for(ordinary, boundary)
        arg = pins["B"]["argv"][1]
        c_arg = pins["C"]["argv"][1]
        _, before = run([ordinary,arg],"normal")
        _, c_before = run([strict,c_arg],"entry_c" if boundary=="entry" else "normal")
        candidates = {"ordinary": (ordinary,True,False), "inactive": (inactive,True,False),
                      "cold_marked": (active,True,True), "warm_marked": (active,False,True)}
        fingerprints = {role: sha(path) for role, (path, _, _) in candidates.items()}
        rng = random.Random(f"diagnostic-selected-phase-slices-{boundary}")
        roles = list(candidates) + ["strict", "strict_no_sweep"]
        orders = [roles[i:]+roles[:i] for i in range(len(roles))]
        orders = (orders + [order[::-1] for order in orders]) * 3
        rng.shuffle(orders)
        rows = []
        with (HERE / f"{boundary}-phase-observations.jsonl").open("w") as log:
            for i, order in enumerate(orders):
                samples = {}
                for role in order:
                    if role in candidates:
                        worker, sweep, instrument = candidates[role]
                        assert sha(worker) == fingerprints[role]
                        samples[role] = measure(worker,arg,sweep,instrument,before)
                    else:
                        worker = strict if role=="strict" else HERE / f"{boundary}-strict_no_sweep"
                        t, output = run([worker,c_arg],"entry_c" if boundary=="entry" else "normal")
                        assert output == c_before
                        samples[role] = {"total":t}
                rows.append(samples)
                print(json.dumps({"block":i,"order":order,"samples":samples}), file=log, flush=True)
        def point(rows):
            def mid(role, key="total"):
                return median(row[role][key] for row in rows)
            c = mid("strict")
            r = {
              "ordinary_over_strict": mid("ordinary") / c,
              "inactive_over_ordinary": mid("inactive") / mid("ordinary"),
              "active_over_ordinary": mid("cold_marked") / mid("ordinary"),
              "cold_marked_over_strict": mid("cold_marked") / c,
              "warm_marked_over_strict_no_sweep": mid("warm_marked") / mid("strict_no_sweep")
            }
            for segment in SLICES:
                r[f"cold_{segment}_over_strict"] = mid("cold_marked", segment) / c
                r[f"warm_{segment}_over_strict_no_sweep"] = mid("warm_marked", segment) / mid("strict_no_sweep")
                r[f"sweep_addition_{segment}_over_strict"] = (
                    mid("cold_marked", segment) - mid("warm_marked", segment)) / c
            return r
        draws = [point(rng.choices(rows,k=len(rows))) for _ in range(8000)]
        summary = {key: {"x": x, "interval95": [sorted(d[key] for d in draws)[i] for i in (199, 7799)]}
                   for key,x in point(rows).items()}
        result[boundary] = {"stats":summary, "layout":layout, "fingerprints":fingerprints,
                            "strict":{"cold":sha(strict), "warm":sha(HERE / f"{boundary}-strict_no_sweep")},
                            "object_sha256":PINNED_OBJECT}
        print(boundary, json.dumps(result[boundary],indent=2), flush=True)
    (HERE / "phase-results.json").write_text(json.dumps(result,indent=2) + "\n")
if __name__=="__main__":
    main()
