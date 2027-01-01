"""Relink exact ordered arithmetic at both candidate function addresses."""
import os
from random import Random
import re
import shutil
from statistics import median
import struct
from common import *

OUT = HERE / "same-address"
RECORDS = {"B": HERE / "studies/ordered-column-register-product-chain/plan.json"}
ROOTS = {"A": BASE.parent.parent, "B": HERE / "qualified"}
SYMBOL = {"A":"_mech_compact_f64_products", "B":"_mech_compact_f64_products_register_rows"}
PRODUCT = {"A":"arithmetic", "B":"register_product_chain"}
ENV = {k: v for k, v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}


def text_section(image):
    position = 32
    for _ in range(struct.unpack_from("<I", image, 16)[0]):
        kind, size = struct.unpack_from("<II", image, position)
        if kind == 0x19:
            count, = struct.unpack_from("<I", image, position + 64)
            for index in range(count):
                at = position + 72 + 80 * index
                section, segment, address, length, offset = struct.unpack_from("<16s16sQQI", image, at)
                if (section.rstrip(b"\0"), segment.rstrip(b"\0")) == (b"__text", b"__TEXT"):
                    return address, image[offset:offset+length]
        position += size
    raise ValueError("missing Mach-O code section")


def symbol(path, role):
    symbols = subprocess.check_output(["nm", "-n", path], text=True)
    return int(re.search(rf"(?m)^([a-f0-9]+) [tT] {SYMBOL[role]}$", symbols)[1], 16)


def extract(path, size, role):
    start, code = text_section(Path(path).read_bytes())
    location = symbol(path, role) - start
    data = code[location:location+size]
    assert len(data) == size
    return data


def bodies():
    results = {}
    for key, root in ROOTS.items():
        folder = root / "entry/2mm/original"
        path = folder / "entry.o"
        meta = read(folder / "entry.metadata.json")["automatic_matrix_storage"][PRODUCT[key]]
        if key == "B":
            meta = meta["arithmetic"]
        assert "_" + meta["symbol"] == SYMBOL[key]
        asm = subprocess.check_output(
            ["xcrun", "llvm-objdump", "-d", "-r", "--disassemble-symbols=" + SYMBOL[key], path], text=True,
        )
        location = symbol(path, key)
        end = location + meta["code_bytes"]
        for offset in re.findall(r"(?m)^\s*([a-f0-9]+):\s+ARM64_RELOC", asm):
            assert not location <= int(offset, 16) < end
        for address, op in re.findall(r"(?m)^\s*([a-f0-9]+):\s+[a-f0-9]{8}\s+(\S+)", asm):
            if location <= int(address, 16) < end:
                assert op.lower() not in ("adr", "adrp", "bl", "blr")
        results[key] = extract(path, meta["code_bytes"], key)
    return results


def bindings():
    return {key: read(path)["actors"] for key, path in RECORDS.items()}


def copy_layout(name, lane, actor, bodies, aliases):
    proxy = Path(actor["argv"][0])
    assert sha(proxy) == actor["sha256"]
    folder = OUT / lane / name
    folder.mkdir(parents=True)
    for file in ("main.rs", "packets.rs", "automatic.rs"):
        if (proxy.parent / file).exists():
            shutil.copyfile(proxy.parent / file, folder / file)
    shutil.copytree(proxy.parent / "compact_runtime", folder / "compact_runtime")
    original = (proxy.parent / "entry.o").read_bytes()
    seat = bodies[name]
    assert original.count(seat) == 1
    if lane == "whole":
        link = read(proxy.parent / "qualification.json")["link"]
    else:
        link = read(ROOTS[name] / "entry/qualification.json")["cases"]["2mm"]["original"]["link"]
    assert link[-2:] == ["-o", "worker"]
    code_base, code = text_section(proxy.read_bytes())
    symbol_addr = symbol(proxy, name)
    offset = symbol_addr - code_base
    assert code[offset:offset+len(seat)] == seat
    results = {}
    receipts = {}
    for alias, body_name in aliases.items():
        target = bodies[body_name]
        padding = len(seat) - len(target)
        assert padding >= 0 and padding % 4 == 0
        entry = folder / "entry.o"
        material = target + seat[len(target):]
        entry.write_bytes(original.replace(seat, material, 1))
        subprocess.run(link, cwd=folder, env=ENV, check=True, capture_output=True)
        worker = folder / alias
        (folder / "worker").rename(worker)
        assert symbol(worker, name) == symbol_addr, (name, lane, alias)
        linked_code_base, linked_code = text_section(worker.read_bytes())
        assert linked_code_base == code_base
        # All other executable text, including caller and runtime, is identical.
        assert linked_code == code[:offset] + material + code[offset+len(seat):], (name, lane, alias)
        subprocess.run(["codesign", "--verify", worker], check=True, capture_output=True)
        receipts[alias] = {"seat": name, "body": body_name, "address": hex(symbol_addr),
                           "worker_sha256": sha(worker), "object_sha256": sha(entry)}
        results[alias] = [worker, *actor["argv"][1:]]
    return results, receipts


def sample(args, strict_entry):
    call = subprocess.run(args, env=ENV, capture_output=True, text=True, check=True)
    if strict_entry:
        row = json.loads(call.stdout)
        value, = row["samples_seconds"]
        return value, row["values"]
    lines = call.stdout.splitlines()
    assert "call warm 0 0" in lines and "call actual 0 0" in lines
    time, = [float(line.split()[1]) for line in lines if line.startswith("sample ")]
    return time, [row for row in lines if not row.startswith("sample ")]


def measure(lane, bodies, plans):
    paths = read(OUT / lane / "paths.json")
    receipts = read(OUT / lane / "actors.json")
    assert all(sha(paths[role][0]) == item["sha256"] for role, item in receipts["production"].items())
    assert all(sha(paths[role][0]) == item["worker_sha256"] for role, item in receipts["relinked"].items())
    rng = Random("ordered-column-register-product-chain-identical-outer-code-" + lane)
    roles = list(paths)
    orders = [roles[i:]+roles[:i] for i in range(len(roles))]
    orders = (orders + [o[::-1] for o in orders]) * 3
    rng.shuffle(orders)
    reference = {}
    rows = []
    with (OUT / lane / "raw.jsonl").open("w") as report:
        for block, order in enumerate(orders):
            row = {}
            for role in order:
                elapsed, output = sample(paths[role], lane == "entry" and role == "C")
                group = "Strict C" if role == "C" else "Mech"
                assert output == reference.setdefault(group, output), (lane, role)
                row[role] = elapsed
            print(json.dumps({"block": block, "roles": order, "seconds": row}), file=report, flush=True)
            rows.append(row)

    def ratio(records, a, b):
        return median(r[a] for r in records) / median(r[b] for r in records)

    results = {}
    for a, b in (("A", "B"), ("A", "identical_A"), ("A", "linked_A"), ("B", "linked_B"), ("linked_A", "linked_B")):
        draws = sorted(100*(ratio(rng.choices(rows, k=len(rows)),a,b)-1) for _ in range(12000))
        results[f"{a}-{b}"] = {"previous_ratio": ratio(rows, a, "C"), "current_ratio": ratio(rows,b,"C"),
                              "speedup_percent": 100*(ratio(rows,a,b)-1),
                              "interval95_percent": [draws[299],draws[11699]]}
        rec = results[f"{a}-{b}"]
        print(lane, a, b, f"{rec['previous_ratio']:.3f}× → {rec['current_ratio']:.3f}×",
              f"{rec['speedup_percent']:+.2f}%", [round(point,2) for point in rec["interval95_percent"]], flush=True)
    write(OUT / lane / "result.json", results)



def prepare(lane, bodies, plans):
    inputs = {role: plans["B"][lane]["2mm"][role] for role in "ABC"}
    paths = {role: rec["argv"] for role, rec in inputs.items()}
    assert all(sha(Path(args[0])) == inputs[role]["sha256"] for role, args in paths.items())
    seat = max("AB", key=lambda role: len(bodies[role]))
    linked, receipts = copy_layout(seat, lane, inputs[seat], bodies, {"linked_A": "A", "linked_B": "B"})
    paths.update(linked)
    paths["identical_A"] = paths["A"]
    write(OUT / lane / "actors.json", {"production": inputs, "relinked": receipts, "identical_A": inputs["A"]})
    write(OUT / lane / "paths.json", {label:list(map(str, args)) for label,args in paths.items()})
    for role in ("A","B","linked_A","linked_B"):
        record = sample(paths[role], False)[1]
        if role == "A":
            output = record
        else:
            assert output == record, (lane, role)


if __name__ == "__main__":
    if sys.argv[1] == "prepare":
        OUT.mkdir()
        code = bodies()
        write(OUT / "bodies.json", {name: {"sha256": hashlib.sha256(body).hexdigest(), "bytes": len(body)}
                                    for name, body in code.items()})
        actors = bindings()
        for boundary in ("whole", "entry"):
            prepare(boundary, code, actors)
    else:
        assert sys.argv[1] == "time"
        for boundary in ("whole", "entry"):
            measure(boundary, None, None)
