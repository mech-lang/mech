"""Audit the actual timed program Objects and paired sample schedule."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
from pathlib import Path
import re
import subprocess
from struct import unpack_from

from attribute_window import decode
from audit_shared_right_lane_products import machine_words, observations, verify_ratios
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

SIZES = ("small", "stock", "large")
LANES = ("whole", "entry")
ROOT_SYMBOL = "_mech_compact_closed_v2"
DOT_SYMBOL = "_mech_compact_column_product"


@lru_cache(maxsize=128)
def macho_text(path):
    buf = path.read_bytes()
    magic, cpu, _, _, commands, command_bytes = unpack_from("<6I", buf)
    assert (magic, cpu) == (0xFEEDFACF, 0x0100000C)
    start = 32
    for _ in range(commands):
        command, size = unpack_from("<II", buf, start)
        if command == 0x19:
            sections, = unpack_from("<I", buf, start + 64)
            assert size == 72 + sections * 80
            for at in range(start + 72, start + size, 80):
                section, segment, addr, length, offset = unpack_from("<16s16sQQI", buf, at)
                if section.rstrip(b"\x00") == b"__text" and segment.rstrip(b"\x00") == b"__TEXT":
                    assert 32 + command_bytes <= offset and offset + length <= len(buf)
                    return addr, buf[offset:offset + length]
        start += size
    raise ValueError(f"missing __TEXT,__text in {path}")


def by_address(path, address, length):
    start, text = macho_text(path)
    off = address - start
    assert 0 <= off and off + length <= len(text), (path, hex(address), length)
    return text[off:off+length]


def disassemble(path, symbol):
    return subprocess.check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=" + symbol, path],
        text=True, stderr=subprocess.PIPE,
    )


@lru_cache(maxsize=None)
def read_object(path, symbol):
    asm = disassemble(path, symbol)
    base, words = machine_words(asm)
    relocations = subprocess.check_output([OBJDUMP, "-r", path], text=True)
    text = relocations.split("RELOCATION RECORDS FOR [__text]:", 1)[1].split("\n\n", 1)[0]
    changes = {
        int(pc, 16) - base: (kind, target)
        for pc, kind, target in re.findall(r"(?m)^([0-9a-f]+)\s+(ARM64_RELOC_\w+)\s+(\S+)", text)
    }
    return dict(address=base, words=words, changes=changes, operations=decode(asm))


def compatible(kind, previous, linked):
    op, args = previous
    linked_op, linked_args = linked
    register = args.split(",")[0]
    if kind.endswith("BRANCH26"):
        return op == linked_op and op in ("b", "bl")
    if kind.endswith("PAGE21"):
        return op == linked_op == "adrp" and register == linked_args.split(",")[0]
    if kind.endswith("PAGEOFF12"):
        return op in ("ldr", "add") and linked_op in ("ldr", "add") and register == linked_args.split(",")[0]
    return False


def audit_words(binary, obj, symbol, byte_count=None):
    source = read_object(obj, symbol)
    asm = disassemble(binary, symbol)
    base, _ = machine_words(asm)
    linked_ops = decode(asm)
    # The linker may alter inter-function padding, but not any function word.
    count = byte_count if byte_count is not None else max(
        pc for pc, (op, _) in source["operations"].items() if op.startswith("ret")) + 4
    assert count > 0 and count % 4 == 0
    changed = 0
    before = by_address(obj, source["address"], count)
    after = by_address(binary, base, count)
    for pc in range(0, count, 4):
        if before[pc:pc+4] != after[pc:pc+4]:
            kind = source["changes"].get(pc)
            assert kind and compatible(kind[0], source["operations"][pc], linked_ops[pc]), (obj, symbol, hex(pc), kind)
            changed += 1
    return dict(address=base, words=count // 4, relocated_words=changed)


def actor_receipts(actors, objects, case, with_dot):
    result = {}
    for role, actor in actors.items():
        binary = Path(actor["path"], actor["binary"])
        assert digest(binary) == actor["binary_sha256"]
        if role == "C":
            continue
        obj = binary.with_name("entry.o")
        assert digest(obj) == objects[role][case]["original"]["object_sha256"]
        root = audit_words(binary, obj, ROOT_SYMBOL, objects[role][case]["original"]["code_bytes"])
        assert root["address"] == actor.get("entry_address", root["address"])
        item = dict(root=root, object_sha256=digest(obj), binary_sha256=actor["binary_sha256"])
        if with_dot:
            item["dot"] = audit_words(binary, obj, DOT_SYMBOL)
        result[role] = item
    assert result["A"]["root"]["address"] == result["B"]["root"]["address"]
    return result


def audit(stem, previous):
    primary = Path(stem + "-matched")
    plan = read(primary / "plan.json")
    data = read(primary / "results.json")
    assert data["plan_sha256"] == digest(primary / "plan.json")
    assert data["observation_sha256"] == digest(primary / "observations.jsonl")
    records = {"primary": {}, "alternate": {}}
    objects = {
        role: read(Path(prefix + "-qualified/qualification.json"))
        for role, prefix in (("A", previous), ("B", stem))
    }
    jobs = []
    seen = 0
    for (lane, case), series in observations(primary, plan).items():
        verify_ratios(series, data[lane]["cases"][case])
        actors = plan["actors"][lane][case]
        assert len(series) == 48
        seen += len(series)
        jobs.append(("primary", f"{case}/{lane}", actors, case))
    expected_matches = {
        (lane, case) for lane in LANES for case, lanes in plan["actors"][lane].items()
        if lanes["A"]["binary_sha256"] != lanes["B"]["binary_sha256"]
    }
    assert seen == 2880 and {tuple(pair) for pair in plan["matched_entry_placements"]} == expected_matches
    for size in SIZES:
        case = "backprop/" + size
        path = Path(stem + "-placement-" + size)
        schedule = read(path / "plan.json")
        result = read(path / "results.json")
        assert schedule["diagnostic_of_sha256"] == digest(primary / "results.json")
        assert result["plan_sha256"] == digest(path / "plan.json")
        assert result["observations_sha256"] == digest(path / "observations.jsonl")
        for (lane, offset), series in observations(path, schedule, placement=True).items():
            offset_name = f"{offset:04x}"
            actors = schedule["actors"][f"{lane}/{offset_name}"]
            assert actors["A"]["entry_address"] % 0x4000 == offset
            assert actors["C"] == plan["actors"][lane][case]["C"]
            verify_ratios(series, result[lane]["placement"][offset_name])
            jobs.append(("alternate", f"{case}/{lane}/{offset_name}", actors, case))
            seen += len(series)

    def check(job):
        key, label, actors, case = job
        result = actor_receipts(actors, objects, case, case.startswith("backprop/"))
        return key, label, result

    with ThreadPoolExecutor(max_workers=3) as pool:
        for subset, label, result in pool.map(check, jobs):
            records[subset][label] = result
    assert len(records["alternate"]) == 12 and seen == 3456
    proof = Path(stem + "-proof")
    proof.mkdir(exist_ok=True)
    write(proof / "timed.json", records)
    dots = [arms for group in records.values() for arms in group.values() if "dot" in arms["A"]]
    matches = sum(arms["A"]["dot"]["address"] == arms["B"]["dot"]["address"] for arms in dots)
    print(f"{seen} measured triplets and {len(jobs)} linked root pairs verified. "
          f"Backprop dot placement matched {matches}/{len(dots)}.")

if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("previous")
    args = parser.parse_args()
    audit(args.stem, args.previous)
