"""Verify the published four-row dot loops against the captured stock profile."""
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

compiler, comparison = sys.argv[1:3]
profile = Path("costed-square-leaves-profile")
case = "backprop/stock"
source = Path(compiler + "-qualified", case, "original")
qualified = Path("costed-square-leaves-qualified", case, "original")
sha = digest(source / "entry.o")
assert digest(qualified / "entry.o") == digest(profile / "B/entry.o") == sha
profile_root = (profile / "B/root.asm").read_text()
asm = decode(profile_root)

def instruction_words(text):
    entries = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+", text)
    start = int(entries[0][0], 16)
    return {int(addr, 16) - start: word for addr, word in entries}

def expected_loop(ops):
    return (ops["ldr"] == 5 and ops["fmul.2d"] == ops["fadd.2d"] == 4
            and ops["uzp1.2d"] == ops["uzp2.2d"] == 2 and ops["cbnz"] == 1)

regions = [(head, end) for head, end, opcodes in loops(asm)
           if expected_loop(opcodes) and end - head == 4 * 20]
assert len(regions) >= 2, regions
machine_words = instruction_words(profile_root)
timed = read(Path(comparison, "plan.json"))
verified = {}
for lane in ("whole", "entry"):
    actor = timed["actors"][lane][case]["A"]
    binary = Path(actor["path"], actor["binary"])
    assert digest(binary) == actor["binary_sha256"]
    payload = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=_mech_compact_closed_v2",
                                       binary], text=True)
    actual = instruction_words(payload)
    for begin, end in regions:
        for pc in range(begin, end + 4, 4):
            assert machine_words[pc] == actual[pc], (lane, hex(pc))
    verified[lane] = actor["binary_sha256"]

samples = {}
results = read(profile / "results.json")
for period in (173, 277):
    raw = profile / "B" / f"samples-{period}.txt"
    points = Counter()
    for line in raw.read_text().splitlines():
        if not line.startswith("1 "):
            continue
        _, count, offset, _, _ = line.split(" ", 4)
        points[int(offset)] += int(count)
    total = sum(points.values())
    assert total == sum(results[f"B/{period}"]["symbols"].values())
    sections = []
    for begin, end in regions:
        sites = {pc: points[pc] for pc in range(begin, end + 4, 4)}
        shuffles = sum(count for pc, count in sites.items() if asm[pc][0].startswith("uzp"))
        sections.append(dict(start=hex(begin), end=hex(end), total=sum(sites.values()),
                             shuffle=shuffles))
    sections.sort(key=lambda x: x["total"], reverse=True)
    samples[period] = dict(total=total, sections=sections, sample_log_sha256=digest(raw))
    print(period, total, sections[:4], flush=True)
write(Path(comparison.replace("-matched", "-backprop-four-row-profile.json")),
      dict(object_sha256=sha, verified_timed_workers=verified, samples=samples))
