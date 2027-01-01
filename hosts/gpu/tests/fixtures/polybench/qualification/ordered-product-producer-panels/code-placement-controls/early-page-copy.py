"""Compare one exact product body at the first code slot and its ordinary slot."""
from pathlib import Path
from random import Random
import re
import runpy
from statistics import median
import struct

from common import HERE, json, read, sha, subprocess, write

output = HERE / "early-page-copy"
tool = runpy.run_path(HERE / "crossover.py")
count = runpy.run_path(HERE / "count-native.py")
ordinary_body = "_mech_compact_f64_products_register_rows"
fallback_body = "_mech_compact_f64_products"
page = int(subprocess.check_output(["getconf", "PAGESIZE"]))
meta = read(HERE / "qualified/entry/2mm/original/entry.metadata.json")["automatic_matrix_storage"]
entry = meta["ordinary_entry"]
parts = tool["bodies"]()
body = parts["B"]


def signed_branch_offset(instruction):
    offset = instruction & 0x3ffffff
    if offset >= 1 << 25:
        offset -= 1 << 26
    return 4 * offset


def duplicate(lane):
    stage = output / lane
    stage.mkdir(parents=True)
    base = read(HERE / "same-address" / lane / "actors.json")["production"]
    assert all(sha(actor["argv"][0]) == actor["sha256"] for actor in base.values())
    production = Path(base["B"]["argv"][0])
    raw = production.read_bytes()
    linked_symbols = subprocess.check_output(["nm", "-n", production], text=True)
    symbols = {name: int(addr, 16) for addr, name in re.findall(
        r"(?m)^([0-9a-f]+) [tT] (\S+)$", linked_symbols
    )}
    location = symbols[ordinary_body]
    end = symbols[fallback_body] + len(parts["A"])
    # Compare the first available 1 KiB boundary in the early part of this
    # page with the naturally linked body in its second half. Freeze both
    # addresses before taking timings.
    early = (end + 1023) & ~1023
    assert early // page == location // page
    assert early % page < page // 4 and location % page >= page // 2
    assert early + len(body) <= location
    assert location // page == (location + len(body) - 1) // page
    assert not any(early <= address < early + len(body) for address in symbols.values())
    file_offset = count["fileoffset"]
    gap = file_offset(raw, early)
    slot = file_offset(raw, location)
    assert raw[slot:slot + len(body)] == body
    assert {word for (word,) in struct.iter_unpack("<I", raw[gap:gap + len(body)])} <= {
        0, 0xd503201f, 0xd4200000,
    }
    start = symbols["_" + entry["symbol"]]
    calls = []
    for pc in range(start, start + entry["code_bytes"], 4):
        (operation,) = struct.unpack_from("<I", raw, file_offset(raw, pc))
        if operation >> 26 == 0b100101 and pc + signed_branch_offset(operation) == location:
            calls.append(pc)
    (call,) = calls
    call_at = file_offset(raw, call)
    args = {key: row["argv"] for key, row in base.items()}
    records = {}
    both = bytearray(raw)
    both[gap:gap + len(body)] = body
    saved_text = []
    for label, destination in (("same_slot", location), ("early_slot", early)):
        image = bytearray(both)
        delta = destination - call
        assert delta % 4 == 0 and -(1 << 27) <= delta < 1 << 27
        word = 0x94000000 | (delta // 4 & 0x3ffffff)
        struct.pack_into("<I", image, call_at, word)
        worker = stage / label
        worker.write_bytes(image)
        worker.chmod(0o755)
        subprocess.run(["codesign", "--force", "--sign", "-", worker], check=True, capture_output=True)
        subprocess.run(["codesign", "--verify", worker], check=True, capture_output=True)
        section_addr, machine = tool["text_section"](worker.read_bytes())
        for address in (early, location):
            assert machine[address - section_addr: address - section_addr + len(body)] == body
        saved_text.append((section_addr, machine))
        records[label] = {
            "sha256": sha(worker),
            "target": hex(destination),
            "page_offset": destination % page,
        }
        args[label] = [str(worker), *base["B"]["argv"][1:]]
    (address, old), (new_address, new) = saved_text
    assert address == new_address and address <= call < address + len(old)
    i = call - address
    assert old[:i] == new[:i] and old[i + 4:] == new[i + 4:]
    slots = {
        "production": base,
        "copies": records,
        "branch": hex(call),
        "page_bytes": page,
        "body_bytes": len(body),
        "body_sha256": tool["hashlib"].sha256(body).hexdigest(),
        "only_text_difference": "one branch to a byte-identical body",
    }
    write(stage / "actors.json", slots)
    return stage, args


def measure(lane, stage, args):
    rng = Random(f"first code slot 2mm {lane}")
    roles = list(args)
    orders = []
    for epoch in range(6):
        batch = [roles[i:] + roles[:i] for i in range(len(roles))]
        if epoch % 2:
            batch = [row[::-1] for row in batch]
        rng.shuffle(batch)
        orders.extend(batch)
    write(stage / "schedule.json", orders)
    references = {}
    samples = []
    with (stage / "observations.jsonl").open("w") as out:
        for block, order in enumerate(orders):
            observed = {}
            for role in order:
                elapsed, result = tool["sample"](args[role], lane == "entry" and role == "C")
                group = "strict C" if role == "C" else "Mech"
                assert references.setdefault(group, result) == result
                observed[role] = elapsed
            samples.append(observed)
            out.write(json.dumps({"block": block, "order": order, "seconds": observed}) + "\n")
    def speed(rows, left, right):
        return median(row[left] for row in rows) / median(row[right] for row in rows)
    def summarize(left, right):
        draws = []
        block_size = len(roles)
        for _ in range(20000):
            selected = [samples[i + rng.randrange(block_size)]
                        for i in range(0, len(samples), block_size) for _ in roles]
            draws.append(100 * (speed(selected, left, right) - 1))
        draws.sort()
        return {
            "previous_ratio": speed(samples, left, "C"),
            "new_ratio": speed(samples, right, "C"),
            "speedup_percent": 100 * (speed(samples, left, right) - 1),
            "interval95_percent": [draws[499], draws[19499]],
        }
    scores = {left + "-" + right: summarize(left, right) for left, right in (
        ("B", "same_slot"), ("same_slot", "early_slot"), ("A", "early_slot"),
    )}
    write(stage / "result.json", scores)
    print(lane, json.dumps(scores), flush=True)


if __name__ == "__main__":
    prepared = {boundary: duplicate(boundary) for boundary in ("entry", "whole")}
    for lane, (stage, args) in prepared.items():
        measure(lane, stage, args)
