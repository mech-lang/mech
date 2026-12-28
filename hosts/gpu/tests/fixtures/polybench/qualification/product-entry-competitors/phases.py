"""Instrument both arithmetic bodies in a single fixed linked layout per lane."""
from argparse import ArgumentParser
import json
import math
from random import Random
import re
import shutil
from statistics import median
import struct
from types import SimpleNamespace

from study import (
    ROOT, ENTRY, LANES, ROLES, SYMBOL, addresses, body_for, capture, digest, disassemble,
    got_worker, install_body, pin, read, section, sha, verify, write,
)

PHASES = ("admission", "allocation", "arithmetic_setup", "arithmetic", "publication")
MARKERS = ("entry", "allocation_entry", "allocation_exit", "arithmetic_entry", "arithmetic_exit", "exit")
RETAB = 0xd65f0fff
NOP = 0xd503201f
ROLES_BY_PROCESS = ("C", "old", "current", "old_marked", "current_marked")


def instructions_at_entry(case, obj):
    code = disassemble(obj, ENTRY)
    origin = addresses(obj)[ENTRY]
    relocations = capture("xcrun", "llvm-objdump", "-r", obj).stdout.decode()
    calls = [int(pc, 16) for pc, target in re.findall(r"(?m)^([a-f0-9]+) ARM64_RELOC_BRANCH26\s+(\S+)", relocations)
             if target == SYMBOL[case] and int(pc, 16) in code]
    call, = calls
    allocation, = [pc for pc, (_, op, _) in code.items() if op == "blr"]
    assert code[origin][1] == "pacibsp" and code[origin + 4][1] == "stp"
    assert code[allocation - 4][1] == "mov" and code[allocation + 4][1] == "cbnz"
    assert code[allocation + 8][1] == "ldur"
    assert code[call - 4][1] == "mov"
    final = min(pc for pc, (word, _, _) in code.items() if pc > call and word == RETAB)
    sites = (origin + 4, allocation - 4, allocation + 8, call - 4, final)
    return {key: (pc - origin, code[pc][0]) for key, pc in zip(
        (name for name in MARKERS if name != "arithmetic_exit"), sites)}


def arithmetic_return(case, obj, body):
    ops = disassemble(obj, SYMBOL[case])
    base = addresses(obj)[SYMBOL[case]]
    offset, = [pc - base for pc, (word, _, _) in ops.items()
               if base <= pc < base + len(body) and word == RETAB]
    return offset, RETAB


def make_stubs(folder, sites):
    lines = [".text", ".p2align 2"]
    for i, name in enumerate(MARKERS):
        label = "_pb_tag_" + name
        word = sites[name][1]
        lines.extend((
            f".globl {label}", f".no_dead_strip {label}", f"{label}:",
            "sub sp, sp, #160", "stp x16, x17, [sp]", "isb", "mrs x17, cntvct_el0",
            "adrp x16, _pb_ticks@PAGE", "add x16, x16, _pb_ticks@PAGEOFF",
            f"str x17, [x16, #{i * 8}]", "ldp x16, x17, [sp]", "add sp, sp, #160",
            f".long 0x{word:08x}",
            f".globl {label}_resume", f"{label}_resume:", "nop",
        ))
    (folder / "markers.S").write_text("\n".join(lines) + "\n")
    (folder / "ticks.c").write_text(
        "#include <inttypes.h>\n"
        "#include <stdio.h>\n"
        "uint64_t pb_ticks[6];\n"
        "__attribute__((destructor)) static void emit_ticks(void) {\n"
        "    uint64_t hz;\n"
        '    __asm__ volatile("mrs %0, cntfrq_el0" : "=r"(hz));\n'
        '    fprintf(stderr, "ticks %" PRIu64, hz);\n'
        '    for (unsigned i = 0; i < 6; ++i) fprintf(stderr, " %" PRIu64, pb_ticks[i]);\n'
        "    fputc(10, stderr);\n"
        "}\n"
    )
    capture("clang", "-c", "markers.S", "-o", "markers.o", cwd=folder)
    capture("clang", "-O2", "-c", "ticks.c", "-o", "ticks.o", cwd=folder)


def branch(source, dest):
    delta = dest - source
    assert delta % 4 == 0 and -(1 << 27) <= delta < 1 << 27
    return 0x14000000 | (delta // 4 & 0x3ffffff)


def call_target(word, at):
    assert word >> 26 == 0b100101
    delta = word & 0x3ffffff
    delta -= (delta & (1 << 25)) << 1
    return at + 4 * delta


def marked(exe, target, case, sites):
    symbols = addresses(exe)
    entry_address = symbols[ENTRY]
    arithmetic_address = symbols[SYMBOL[case]]
    raw = exe.read_bytes()
    start, file_offset, code = section(raw)
    patched = bytearray(raw)
    touched = []
    results = {}
    for name, (relative, word) in sites.items():
        label = "_pb_tag_" + name
        pc = (arithmetic_address if name == "arithmetic_exit" else entry_address) + relative
        if name == "arithmetic_entry":
            call = pc + 4
            insn, = struct.unpack_from("<I", code, call - start)
            assert call_target(insn, call) == arithmetic_address
        stub = symbols[label]
        assert struct.unpack_from("<I", code, pc - start)[0] == word, (case, exe, name, hex(pc))
        assert struct.unpack_from("<I", code, symbols[label + "_resume"] - 4 - start)[0] == word
        patches = [(pc, branch(pc, stub))]
        if word != RETAB:
            resume = symbols[label + "_resume"]
            assert struct.unpack_from("<I", code, resume - start)[0] == NOP
            patches.append((resume, branch(resume, pc + 4)))
        for addr, instruction in patches:
            at = file_offset + addr - start
            struct.pack_into("<I", patched, at, instruction)
            touched.append(addr - start)
        results[name] = {"pc": pc, "original_word": hex(word), "trampoline": stub}
    target.write_bytes(patched)
    target.chmod(0o755)
    capture("codesign", "--force", "--sign", "-", target)
    capture("codesign", "--verify", target)
    marked_start, _, marked_code = section(target.read_bytes())
    assert marked_start == start
    restored = bytearray(marked_code)
    for offset in touched:
        restored[offset:offset + 4] = code[offset:offset + 4]
    assert restored == code
    return results


def get_ticks(stderr):
    ticks, = [row for row in stderr.splitlines() if row.startswith(b"ticks ")]
    frequency, *points = (int(word) for word in ticks.split()[1:])
    assert len(points) == len(MARKERS) and frequency >= 1_000_000
    assert points[0] > 0 and all(b >= a for a, b in zip(points, points[1:])), ticks
    return {part: (b - a) * 1e9 / frequency for part, a, b in zip(PHASES, points, points[1:])}


def prepare_lane(case, record, lane):
    folder = ROOT / "phases" / case / lane
    folder.mkdir(parents=True)
    larger = record["larger_seat"]
    subject = record["subjects"][larger][lane]
    obj = verify(subject["object"])
    site_info = instructions_at_entry(case, obj)
    original = body_for(case, record, larger)
    make_stubs(folder, {**site_info, "arithmetic_exit": arithmetic_return(case, obj, original)})
    for name, ref in subject["host_files"].items():
        shutil.copyfile(verify(ref), folder / name)
    shutil.copyfile(obj, folder / "entry.o")
    shutil.copytree(subject["host_runtime"], folder / "compact_runtime")
    link = subject["link"]
    assert link[-3:] == ["main.rs", "-o", "worker"], link
    marker_args = ["-C", "link-arg=markers.o", "-C", "link-arg=ticks.o"]
    capture(*link[:-3], *marker_args, *link[-3:], cwd=folder)
    base = folder / "worker"
    base.rename(folder / larger)
    base = folder / larger

    actors = {"C": record["strict_C"][lane]}
    sites = {}
    replay = ("whole", "check") if lane == "whole" else ("check",)
    expected = None
    unmarked = {}
    for role in ROLES:
        natural = record["subjects"][role][lane]["actor"]
        production = capture(got_worker(natural), *replay).stdout
        if expected is None:
            expected = production
        assert production == expected
        body = body_for(case, record, role)
        exe = folder / role
        if role != larger:
            install_body(base, exe, SYMBOL[case], original, body)
        points = {**site_info, "arithmetic_exit": arithmetic_return(case, verify(record["arithmetic"][role]["object"]), body)}
        probe = folder / (role + "_marked")
        sites[role] = marked(exe, probe, case, points)
        for name, path in ((role, exe), (role + "_marked", probe)):
            act = capture(path, *replay, cwd=folder)
            assert act.stdout == expected and b"sample " not in act.stdout, (case, lane, name)
            if path == probe:
                get_ticks(act.stderr)
            else:
                assert b"ticks " in act.stderr and act.stderr.split(b"ticks ", 1)[1].strip().split()[1:] == [b"0"] * 6
            actors[name] = {**natural, "argv": [str(path), *natural["argv"][1:]], "sha256": sha(path)}
        unmarked[role] = addresses(exe)[SYMBOL[case]]
    assert len(set(unmarked.values())) == 1
    return {"actors": actors, "sites": sites, "production": {
                role: record["subjects"][role][lane]["actor"] for role in ROLES},
            "arithmetic_address": unmarked[larger], "untimed_transcript_sha256": digest(expected),
            "linked_worker_layout": "One initial link per case and boundary; both unmarked bodies use the same symbol address."}


def schedule(case, lane, blocks):
    assert blocks > 0 and blocks % 10 == 0
    rng = Random("same-address product phases " + case + " " + lane)
    cycle = list(ROLES_BY_PROCESS)
    forward = [cycle[i:] + cycle[:i] for i in range(len(cycle))]
    reverse = [order[::-1] for order in forward]
    order = []
    for epoch in range(blocks // 10):
        balanced = (forward + reverse).copy()
        rng.shuffle(balanced)
        order.extend(balanced)
    return order


def prepare(blocks):
    audit = read(ROOT / "verified-actors.json")
    data = {"audit": pin(ROOT / "verified-actors.json"), "script": pin(__file__),
            "helpers": pin(ROOT / "study.py"), "cases": {}}
    for case, record in audit["cases"].items():
        data["cases"][case] = {}
        for lane in LANES:
            work = prepare_lane(case, record, lane)
            work["schedule"] = schedule(case, lane, blocks)
            data["cases"][case][lane] = work
            print(case, lane, "phase actors qualified", flush=True)
    write(ROOT / "phase-plan.json", data)


def observe(config, record, validate, values, lane, case, folder):
    expected = (record["subjects"]["current"][lane]["actor"]["expected"], record["strict_C"][lane]["expected"])
    for actor in config["actors"].values():
        got_worker(actor)
    with (folder / "observations.jsonl").open("x") as ledger:
        for i, order in enumerate(config["schedule"]):
            results = {}
            for role in order:
                actor = config["actors"][role]
                proc = capture(*actor["argv"], cwd=folder)
                if role == "C" and lane == "entry":
                    raw = json.loads(proc.stdout.splitlines()[-1])
                    elapsed, = raw["samples_seconds"]
                    assert len(raw["values"]) == len(values[case])
                    assert all(math.isclose(a, b, abs_tol=1e-9, rel_tol=1e-10)
                               for a, b in zip(raw["values"], values[case]))
                else:
                    calls = validate(proc.stdout.decode(), len(values[case]), True)
                    receipt = expected[role == "C"]
                    assert all({k: row[k] for k in receipt} == receipt for row in calls.values())
                    elapsed = calls["actual"]["seconds"]
                assert elapsed > 0 and math.isfinite(elapsed)
                results[role] = {"total": elapsed * 1e9, "worker_sha256": actor["sha256"],
                                 "stdout_sha256": digest(proc.stdout)}
                if role.endswith("_marked"):
                    results[role].update(get_ticks(proc.stderr))
                if role != "C":
                    # Preserve stdout exactly, including the apparatus' own elapsed sample.
                    (folder / f"{i:02d}-{role}.stdout").write_bytes(proc.stdout)
                    (folder / f"{i:02d}-{role}.stderr").write_bytes(proc.stderr)
            print(json.dumps({"block": i, "roles": order, "phases_ns": results}), file=ledger, flush=True)


def summarize(path, config):
    data = [json.loads(row)["phases_ns"] for row in path.read_text().splitlines()]
    assert len(data) == len(config["schedule"])
    rng = Random("paired epoch bootstrap " + str(path.parent.relative_to(ROOT)))

    metrics = [("ordinary", "total", "current", "old")] + [
        (name, name, "current_marked", "old_marked") for name in PHASES]
    metrics += [
        (role + "_probe", "total", role, role + "_marked") for role in ROLES]
    center = {}
    speed = {name: [] for name, *_ in metrics}
    differences = {name: [] for name, *_ in metrics}

    def calc(rows, key, a, b):
        left = median(row[a][key] for row in rows)
        right = median(row[b][key] for row in rows)
        c = median(row["C"]["total"] for row in rows)
        return (left, right, c)

    for name, key, a, b in metrics:
        left, right, c = calc(data, key, a, b)
        center[name] = {"current_ns": left, "archived_ns": right, "strict_C_boundary_ns": c,
                        "current_over_C": left / c, "archived_over_C": right / c,
                        "saved_ns": left - right,
                        "speedup_percent": 100 * (left / right - 1) if right else None}
    for _ in range(6000):
        drawn = [data[start + rng.randrange(10)] for start in range(0, len(data), 10) for _ in range(10)]
        for name, key, a, b in metrics:
            left, right, _ = calc(drawn, key, a, b)
            differences[name].append(left - right)
            if right:
                speed[name].append(100 * (left / right - 1))
    for name in center:
        center[name]["saved_interval95_ns"] = [sorted(differences[name])[i] for i in (149, 5849)]
        if len(speed[name]) == 6000:
            center[name]["speedup_interval95_percent"] = [sorted(speed[name])[i] for i in (149, 5849)]
    return {"medians": center, "blocks": len(data), "observations": pin(path),
            "probe_note": "Diagnostic marked medians are rounded by the architectural clock and are not additive."}


def run(case_filter, lane_filter, verify_only):
    import runpy

    plan = read(ROOT / "phase-plan.json")
    verify(plan["helpers"])
    verify(plan["script"])
    audit = read(verify(plan["audit"]))
    validate = runpy.run_path(str(verify(audit["sources"]["validation"])))["validation"]
    values = {row["name"]: row["expected"] for row in read(verify(audit["sources"]["cases"]))["cases"]}
    for case, lanes in plan["cases"].items():
        if case_filter not in ("all", case):
            continue
        for lane, config in lanes.items():
            if lane_filter not in ("all", lane):
                continue
            folder = ROOT / "phases" / case / lane
            if not verify_only:
                observe(config, audit["cases"][case], validate, values, lane, case, folder)
            result = summarize(folder / "observations.jsonl", config)
            if verify_only:
                assert read(folder / "result.json") == result
            else:
                write(folder / "result.json", result)
            print(case, lane, {name: (round(m["current_over_C"], 3), round(m["archived_over_C"], 3))
                               for name, m in result["medians"].items()}, flush=True)


if __name__ == "__main__":
    options = ArgumentParser(description=__doc__)
    options.add_argument("command", choices=("prepare", "run", "verify"))
    options.add_argument("--blocks", type=int, default=60)
    options.add_argument("--case", choices=("2mm", "3mm", "all"), default="all")
    options.add_argument("--lane", choices=(*LANES, "all"), default="all")
    args = options.parse_args()
    if args.command == "prepare":
        prepare(args.blocks)
    else:
        run(args.case, args.lane, args.command == "verify")
