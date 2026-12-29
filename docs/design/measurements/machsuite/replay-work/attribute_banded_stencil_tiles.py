"""Check executed stencil memory operations and the linked helper bytes."""
from collections import Counter
from pathlib import Path
import re
from subprocess import check_output
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


def disassemble(source, output):
    text = check_output([OBJDUMP, "-d", "--disassemble-symbols=_.Lfn6", source], text=True)
    output.write_text(text)
    asm = decode(text)
    raw = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+", text)
    base = int(raw[0][0], 16)
    ret = max(pc for pc, (op, _) in asm.items() if op.startswith("ret"))
    words = {int(pc, 16) - base: word for pc, word in raw if int(pc, 16) - base <= ret}
    return base, words, asm


def memory_operands(asm, lo, hi):
    reads, writes, stack = 0, 0, 0
    for pc in range(lo, hi + 4, 4):
        op, args = asm[pc]
        if op not in ("ldp", "ldr", "ldur", "stp", "str", "stur"):
            continue
        if "[sp" in args:
            stack += 1
            continue
        width = {"q": 16, "d": 8, "s": 4, "x": 8, "w": 4}.get(args[0])
        assert width is not None, (pc, op, args)
        count = width * (2 if op in ("ldp", "stp") else 1)
        if op.startswith("ld"):
            reads += count
        else:
            writes += count
    return dict(load_bytes=reads, store_bytes=writes, stack_accesses=stack)


def summarize(stem, parent, case, role, timing, old, changed):
    baseline = role == "A"
    folder = (Path(parent + "-qualified", case, "original") if baseline
              else Path(stem + "-probe-objects", case))
    output = Path(stem + "-proof", case)
    output.mkdir(parents=True, exist_ok=True)
    obj = folder / "entry.o"
    meta = read(folder / "entry.metadata.json")
    sha = digest(obj)
    assert sha == meta["object_sha256"]
    _, words, asm = disassemble(obj, output / (role + "-object.asm"))
    spans = loops(asm)
    scan = [(lo, hi, ops) for lo, hi, ops in spans if ops["sqxtn.2s"] >= 4
            and ops["smlal.4s"] == 0 and ops["smlal2.4s"] == 0]
    if baseline or not changed:
        assert sha == old["object_sha256"] and scan
        lo, hi = old["body_range"]
        [(start, stop, ops)] = [part for part in spans if list(part[:2]) == [lo, hi]]
        assert ops["smlal.4s"] == ops["smlal2.4s"] == 24
        assert ops["smull.4s"] == ops["smull2.4s"] == 3
        report = [dict(start=start, end=stop, **memory_operands(asm, start, stop),
                       instructions=sum(ops.values()), operations=dict(ops))]
    else:
        assert not scan
        main = [(lo, hi, ops) for lo, hi, ops in spans
                if ops["smlal.4s"] == ops["smlal2.4s"] == 16
                and ops["smull.4s"] == ops["smull2.4s"] == 2
                and ops["ext.16b"] >= 4 and ops["sqxtn.2s"] >= 4
                and ops["umaxp.4s"] == 0]
        assert main, [(lo, hi, {k: ops[k] for k in ("smlal.4s", "smlal2.4s", "sqxtn.2s", "ext.16b")})
                      for lo, hi, ops in spans]
        report = []
        for lo, hi, ops in main:
            io = memory_operands(asm, lo, hi)
            assert io["load_bytes"] == 160 and io["store_bytes"] == 128, (case, lo, ops, io)
            report.append(dict(start=lo, end=hi, instructions=sum(ops.values()),
                               operations=dict(ops), **io))
    addresses = {}
    if timing:
        for lane in ("whole", "entry"):
            actor = timing["actors"][lane][case][role]
            binary = Path(actor["path"], actor["binary"])
            assert digest(binary) == actor["binary_sha256"]
            assert digest(binary.parent / "entry.o") == sha
            addr, linked, _ = disassemble(binary, output / (role + "-" + lane + ".asm"))
            assert linked == words
            addresses[lane] = addr
    return dict(sha=sha, addresses=addresses, body=report, leaf_bytes=4 * len(words),
                scan_loops=[dict(start=lo, end=hi, instructions=sum(ops.values()),
                                 **memory_operands(asm, lo, hi)) for lo, hi, ops in scan])


def verify(stem, parent, timed):
    table = read(Path(stem + "-probe-objects/results.json"))
    assert len(table) == 30 and {k for k, v in table.items() if v["changed"]} == {
        "stencil2d/stock", "stencil2d/large",
    }
    existing = read(Path("stencil2d-horizontal-load-opportunity.json"))
    timing = read(Path(stem + "-matched/plan.json")) if timed else None
    results = {}
    for case, old in sorted(existing.items()):
        changed = table[case]["changed"]
        a, b = [summarize(stem, parent, case, role, timing, old, changed) for role in "AB"]
        assert b["sha"] == table[case]["sha256"]
        assert a["body"][0]["load_bytes"] == old["present_issued_vector_load_bytes"]
        source = Path("cases", case, "main.mec").read_text()
        grid = read(Path("cases", case, "typed-inputs.json"))["source-grid"]["shape"][1]
        row_width = int(re.search(r"row := .* / (\d+)u64", source)[1])
        height = int(re.search(r"row < (\d+)u64", source)[1])
        columns = int(re.search(r"col < (\d+)u64", source)[1])
        assert (height + 2) * row_width == grid and columns + 2 == row_width
        tiles = (columns + 7) // 8
        reserve = int(grid * 2 > 8192)
        tripled = (height - reserve) // 3 * 3
        old_bytes = grid * 10 + tiles * (tripled // 3 * 15 + (height - tripled) * 9) * 16
        band_rows = (((32 * 1024) // (row_width * 8) - 2) // 2) & ~1
        assert changed == (height > band_rows)
        bands = (height + band_rows - 1) // band_rows if changed else 0
        new_bytes = (height + 2 * bands) * tiles * 80 if changed else old_bytes
        results[case] = dict(before=a, after=b, grid=grid, height=height, stripes=tiles, bands=bands, band_rows=band_rows,
                             source_and_packed_bytes=[old_bytes, new_bytes])
        print(case, a["body"][0]["instructions"], [h["instructions"] for h in b["body"]],
              old_bytes, "→", new_bytes, "input/packed operand bytes", flush=True)
    write(Path(stem + "-proof/results.json"), results)


if __name__ == "__main__":
    verify(sys.argv[1], sys.argv[2], "--timed" in sys.argv[3:])
