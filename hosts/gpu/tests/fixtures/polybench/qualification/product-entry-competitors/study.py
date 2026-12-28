"""Fresh production and same-address comparisons of both archived product schedules."""
from argparse import ArgumentParser
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import struct
import subprocess
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
SCRATCH = ROOT.parent
LATEST = SCRATCH / "projection-normalization-suite/assembled/plan.json"
PRIOR = {
    "2mm": (SCRATCH / "rolling-full-product-row-pairs/studies/rolling-full-product-row-pairs/plan.json", "B"),
    "3mm": (SCRATCH / "full-width-product-rows/publication/component-full-width-right-product-confirmations/recheck/plan.json", "A"),
}
EDGES = {
    "2mm": {"old": "rolling-full-product-row-pairs/edge-B", "current": "materialized-rolling-product-broadcasts/edge-B"},
    "3mm": {"old": "packed-right-producer/edge-baseline", "current": "full-width-product-rows/edge-B"},
}
LANES = ("whole", "entry")
ROLES = ("old", "current")
ENTRY = "_mech_compact_closed_v2"
SYMBOL = {"2mm": "_mech_compact_f64_products", "3mm": "_mech_compact_f64_products_packed"}
PLACEMENT_ALIGNMENT = 16384
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def pin(path):
    path = Path(path).resolve()
    return {"path": str(path), "sha256": sha(path)}


def verify(ref):
    path = Path(ref["path"])
    assert sha(path) == ref["sha256"], path
    return path


def read(path):
    return json.loads(Path(path).read_bytes())


def write(path, record):
    with Path(path).open("x") as output:
        print(json.dumps(record, indent=2, allow_nan=False), file=output)


def capture(*cmd, cwd=ROOT, data=None):
    return subprocess.run(cmd, cwd=cwd, env=ENV, input=data, capture_output=True, check=True)


def section(image):
    """Return the __text virtual address, file offset and bytes from a 64-bit Mach-O."""
    assert image[:4] == bytes.fromhex("cffaedfe")
    position = 32
    for _ in range(struct.unpack_from("<I", image, 16)[0]):
        kind, length = struct.unpack_from("<II", image, position)
        if kind == 0x19:
            count, = struct.unpack_from("<I", image, position + 64)
            for i in range(count):
                at = position + 72 + 80 * i
                name, segment, start, size, offset = struct.unpack_from("<16s16sQQI", image, at)
                if name.rstrip(b"\0") == b"__text" and segment.rstrip(b"\0") == b"__TEXT":
                    return start, offset, image[offset:offset + size]
        position += length
    raise ValueError("Missing Mach-O executable text")


def addresses(path):
    output = capture("nm", "-n", path).stdout.decode()
    return {name: int(at, 16) for at, name in re.findall(r"(?m)^([a-f0-9]+) [a-zA-Z] (\S+)$", output)}


def disassemble(path, symbol):
    raw = capture("xcrun", "llvm-objdump", "-d", "--disassemble-symbols=" + symbol, path).stdout.decode()
    return {int(pc, 16): (int(word, 16), op, args.strip()) for pc, word, op, args in
            re.findall(r"(?m)^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s+(\S+)([^\n]*)", raw)}


def contents(path, symbol, count):
    start, _, code = section(Path(path).read_bytes())
    offset = addresses(path)[symbol] - start
    data = code[offset:offset + count]
    assert 0 <= offset and len(data) == count, (path, symbol, count)
    return data


def check_self_contained(path, symbol, body):
    """Prove all in-body relative references remain valid after moving the entire body."""
    begin = addresses(path)[symbol]
    end = begin + len(body)
    relocations = capture("xcrun", "llvm-objdump", "-r", path).stdout.decode()
    sites = (int(pc, 16) for pc in re.findall(r"(?m)^([a-f0-9]+)\s+ARM64_RELOC_", relocations))
    assert not any(begin <= pc < end for pc in sites), path
    ops = disassemble(path, symbol)
    targets = []
    indirect = set()
    for pc, (word, op, args) in ops.items():
        if not begin <= pc < end:
            continue
        assert op not in ("adrp", "bl", "blr"), (path, hex(pc), op)
        if op == "adr":
            # Cranelift encodes its width alternatives as signed relative jump tables.
            offset = (word >> 29 & 3) | ((word >> 5 & 0x7ffff) << 2)
            offset -= (offset & (1 << 20)) << 1
            table = pc + offset
            register = args.split(",")[0]
            assert ops[pc + 4][1:] == ("ldrsw", f"x21, [{register}, w21, uxtw #2]"), (path, hex(pc))
            assert ops[pc + 8][1:] == ("add", f"{register}, {register}, x21"), (path, hex(pc))
            assert ops[pc + 12][1:] == ("br", register), (path, hex(pc))
            assert table == pc + 16 and table + 28 <= end
            for entry in range(7):
                delta, = struct.unpack_from("<i", body, table - begin + 4 * entry)
                assert begin <= table + delta < end and delta % 4 == 0
                targets.append(table + delta)
            indirect.add(pc + 12)
        if op == "b" or op.startswith("b.") or op in ("cbz", "cbnz", "tbz", "tbnz"):
            target = re.search(r"(?:^|, )0x([a-f0-9]+)", args)
            assert target and begin <= int(target[1], 16) < end, (path, hex(pc), args)
            targets.append(int(target[1], 16))
        if op == "ldr":
            assert "[" in args, (path, hex(pc), args)
    assert {pc for pc, (_, op, _) in ops.items() if begin <= pc < end and op == "br"} == indirect
    return {"relative_targets": len(targets), "width_jump_tables": len(indirect),
            "relocations": 0, "body_sha256": digest(body), "code_bytes": len(body)}


def source_for(case, role, lane, actor):
    worker = Path(actor["argv"][0])
    assert sha(worker) == actor["sha256"], worker
    folder = worker.parent
    if lane == "entry":
        qualified = folder.parent.parent / "qualification.json"
        rec = read(qualified)["cases"][case]["original"]
        calls = rec["calls"]
        assert sha(folder / "call.stdout") == rec["stdout_sha256"]
    else:
        qualified = folder / "qualification.json"
        rec = read(qualified)
        calls = rec["checks"]
        assert rec["calls_timed"] == 0
    assert rec["worker_sha256"] == actor["sha256"]
    assert all({k: row[k] for k in actor["expected"]} == actor["expected"] for row in calls.values())
    obj = pin(folder / "entry.o")
    assert obj["sha256"] == rec["object_sha256"]
    files = {n: pin(folder / n) for n in ("main.rs", "packets.rs")}
    if lane == "whole":
        files["automatic.rs"] = pin(folder / "automatic.rs")
    return {"actor": actor, "object": obj, "qualification": pin(qualified),
            "host_files": files, "host_runtime": str(folder / "compact_runtime"), "link": rec["link"],
            "calls": calls}


def audit_edges(case, role, object_id):
    home = SCRATCH / EDGES[case][role]
    qualification = home / "qualification.json"
    selected = read(qualification)[case]
    forms = {}
    for form, rec in selected.items():
        folder = home / case / form
        assert rec["object_sha256"] == object_id["sha256"] == sha(folder / "entry.o")
        inputs = pin(folder / "call.stdin")
        checks = {name: pin(folder / (name + ".stdout")) for name in rec["checks"]}
        assert all(checks[name]["sha256"] == info["stdout_sha256"] for name, info in rec["checks"].items())
        forms[form] = {"inputs": inputs, "checks": checks, "receipt": rec}
    return {"qualification": pin(qualification), "forms": forms}


def manifest():
    latest = read(LATEST)
    result = {"latest_plan": pin(LATEST), "sources": latest["sources"], "cases": {}}
    for case, (prior_path, prior_role) in PRIOR.items():
        prior = read(prior_path)
        sources = {role: {} for role in ROLES}
        controls = {}
        for lane in LANES:
            archived = prior["actors"][lane][case]
            now = latest["actors"][lane][case]
            assert archived["C"] == now["C"]
            assert sha(now["C"]["argv"][0]) == now["C"]["sha256"]
            controls[lane] = now["C"]
            sources["old"][lane] = source_for(case, "old", lane, archived[prior_role])
            sources["current"][lane] = source_for(case, "current", lane, now["B"])
            assert archived[prior_role]["expected"] == now["B"]["expected"]
            for name in sources["old"][lane]["host_files"]:
                assert sources["old"][lane]["host_files"][name]["sha256"] == sources["current"][lane]["host_files"][name]["sha256"]
        checks = {}
        wrappers = {}
        body_paths = {}
        for role in ROLES:
            obj = verify(sources[role]["entry"]["object"])
            obj_path = obj.parent
            assert sha(obj) == sources[role]["whole"]["object"]["sha256"]
            meta = read(obj_path / "entry.metadata.json")
            q = read(sources[role]["entry"]["qualification"]["path"])
            decoded = q["cases"][case]["decoded"]
            decoded_dir = obj_path.parent / "decoded"
            assert sha(decoded_dir / "entry.o") == decoded["object_sha256"] == sha(obj)
            assert sha(decoded_dir / "worker") == decoded["worker_sha256"]
            assert sha(decoded_dir / "call.stdout") == decoded["stdout_sha256"]
            assert decoded["calls"] == sources[role]["entry"]["calls"]
            assert sha(obj_path / "entry.metadata.json") == q["cases"][case]["original"]["metadata_sha256"]
            numerical = meta["automatic_matrix_storage"]
            arithmetic = numerical["arithmetic"] if case == "2mm" else numerical["packed_intermediate"]["arithmetic"]
            assert "_" + arithmetic["symbol"] == SYMBOL[case]
            body = contents(obj, SYMBOL[case], arithmetic["code_bytes"])
            evidence = check_self_contained(obj, SYMBOL[case], body)
            ordinary = contents(obj, ENTRY, numerical["ordinary_entry"]["code_bytes"])
            wrappers[role] = digest(ordinary)
            for lane in LANES:
                actor = sources[role][lane]["actor"]
                image = Path(actor["argv"][0])
                assert contents(image, SYMBOL[case], len(body)) == body
                sources[role][lane]["original_symbol"] = addresses(image)[SYMBOL[case]]
            body_paths[role] = {**evidence, "object": sources[role]["entry"]["object"], "stack_bytes": arithmetic["stack_bytes"]}
            checks[role] = audit_edges(case, role, sources[role]["entry"]["object"])
        assert wrappers["old"] == wrappers["current"], (case, wrappers)
        if case == "2mm":
            for form in ("original", "decoded"):
                old, new = (checks[k]["forms"][form] for k in ROLES)
                assert old["inputs"]["sha256"] == new["inputs"]["sha256"]
                assert {k: v["sha256"] for k, v in old["checks"].items()} == {k: v["sha256"] for k, v in new["checks"].items()}
        result["cases"][case] = {
            "historical_plan": pin(prior_path), "subjects": sources, "strict_C": controls,
            "arithmetic": body_paths, "ordinary_entry_object_sha256": wrappers,
            "archived_edge_qualification": checks,
            "larger_seat": max(ROLES, key=lambda role: body_paths[role]["code_bytes"]),
            "same_layout_diagnostic": "Only the reached arithmetic body can differ between both linked-image copies.",
        }
    return result


def got_worker(actor):
    path = Path(actor["argv"][0])
    assert sha(path) == actor["sha256"], path
    return path


def body_for(case, certificate, role):
    record = certificate["arithmetic"][role]
    data = contents(verify(record["object"]), SYMBOL[case], record["code_bytes"])
    assert digest(data) == record["body_sha256"]
    return data


def install_body(base, target, symbol, seat, replacement):
    """Patch a private diagnostic copy and preserve every executable byte outside the seat."""
    assert len(seat) >= len(replacement) and len(replacement) % 4 == 0
    raw = base.read_bytes()
    start, text_offset, code = section(raw)
    location = addresses(base)[symbol] - start
    extent = location + len(seat)
    assert code[location:extent] == seat
    new = bytearray(raw)
    at = text_offset + location
    # The smaller routine returns before the padding. No stale instructions are executed.
    new[at:at + len(replacement)] = replacement
    target.write_bytes(new)
    target.chmod(0o755)
    capture("codesign", "--force", "--sign", "-", target)
    capture("codesign", "--verify", target)
    linked_start, _, linked_code = section(target.read_bytes())
    assert linked_start == start and addresses(target)[symbol] == start + location
    assert linked_code == code[:location] + replacement + code[location + len(replacement):]
    return {"address": start + location, "page_offset": (start + location) % PLACEMENT_ALIGNMENT,
            "unchanged_executable_text_outside_body": True, "text_sha256": digest(linked_code)}


def check_call(actor, lane):
    exe = got_worker(actor)
    arg = ("whole", "check") if lane == "whole" else ("check",)
    proc = capture(exe, *arg, cwd=exe.parent)
    assert b"sample " not in proc.stdout
    return proc.stdout


def common_actors(case, certificate, lane, output):
    larger = certificate["larger_seat"]
    base = certificate["subjects"][larger][lane]["actor"]
    base_path = got_worker(base)
    seat = body_for(case, certificate, larger)
    target = "current" if larger == "old" else "old"
    replacement = body_for(case, certificate, target)
    image = output / f"same-layout-{target}"
    receipt = install_body(base_path, image, SYMBOL[case], seat, replacement)
    alternative = {**base, "argv": [str(image), *base["argv"][1:]], "sha256": sha(image)}
    first = check_call(base, lane)
    second = check_call(alternative, lane)
    natural = check_call(certificate["subjects"][target][lane]["actor"], lane)
    assert first == second == natural, (case, lane)
    receipt["liveout_transcript_sha256"] = digest(first)
    receipt["seat_role"] = larger
    receipt["base"] = pin(base_path)
    receipt["alternative"] = pin(image)
    write(output / "placement.json", receipt)
    roles = {larger: base, target: alternative, "C": certificate["strict_C"][lane]}
    return roles


def fixed_plans(audit, repetitions):
    outputs = {}
    schedule_tool = runpy.run_path(str(verify(audit["sources"]["statistics"])))
    for mode in ("ordinary", "same-layout"):
        actors = {lane: {} for lane in LANES}
        plans = {}
        for lane in LANES:
            for case, certificate in audit["cases"].items():
                natural = {role: certificate["subjects"][role][lane]["actor"] for role in ROLES}
                natural["C"] = certificate["strict_C"][lane]
                if mode == "same-layout":
                    output = ROOT / "seats" / case / lane
                    output.mkdir(parents=True)
                    natural = common_actors(case, certificate, lane, output)
                actors[lane][case] = {role: natural[key] for role, key in (("A", "current"), ("B", "old"), ("C", "C"))}
            for suffix in range(1, repetitions + 1):
                stage = f"{lane}-{suffix}"
                study = "product-entry-competitors-" + mode
                members = list(audit["cases"])
                plans[stage] = {"scope": members, "population": members, "group": "optimization", "lane": lane,
                                "schedule": schedule_tool["schedule"](study, stage, members),
                                "seed": schedule_tool["seed"](study, stage)}
        dest = ROOT / mode
        dest.mkdir()
        plan = dest / "plan.json"
        write(plan, {"actors": actors, "stages": plans, "sources": audit["sources"],
                     "role_A": "current", "role_B": "entry-fast archived",
                     "qualification": pin(ROOT / "verified-actors.json"), "timed_before_plan": 0})
        outputs[mode] = pin(plan)
    return outputs


def measure(mode, verify_only):
    record = read(ROOT / "freeze.json")
    verify(record["script"])
    for mode_name, ref in record["plans"].items():
        if mode not in ("all", mode_name):
            continue
        path = verify(ref)
        plan = read(path)
        sources = {key: verify(value) for key, value in plan["sources"].items()}
        runner = runpy.run_path(str(sources["runner"]))["measure_stage"]
        for stage in plan["stages"]:
            args = SimpleNamespace(out=path.parent, stage=stage, action="verify" if verify_only else "run",
                                   plan_sha256=ref["sha256"], save_process_output=True)
            runner(args, plan, sources)
            result = read(path.parent / stage / "result.json")
            for case, stats in result["programs"].items():
                print(mode_name, stage, case, f"{stats['previous_ratio']:.3f}× → {stats['new_ratio']:.3f}×",
                      f"{stats['speedup_percent']:+.2f}%", flush=True)


def main():
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("command", choices=("audit", "prepare", "run", "verify"))
    cli.add_argument("--mode", choices=("ordinary", "same-layout", "all"), default="all")
    cli.add_argument("--repetitions", type=int, default=2)
    args = cli.parse_args()
    audit_path = ROOT / "verified-actors.json"
    if args.command == "audit":
        audit = manifest()
        write(audit_path, audit)
        for case, receipt in audit["cases"].items():
            print(case, {role: (r["code_bytes"], r["object"]["sha256"][:12])
                         for role, r in receipt["arithmetic"].items()}, flush=True)
    elif args.command == "prepare":
        write(ROOT / "freeze.json", {"script": pin(__file__), "plans": fixed_plans(read(audit_path), args.repetitions)})
    else:
        measure(args.mode, args.command == "verify")


if __name__ == "__main__":
    main()
