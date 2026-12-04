"""Sample the same three 3mm Objects and bind PCs to their reached product loops."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import re
import runpy
import struct

here = Path(__file__).resolve().parent
root = here.parent
case = "3mm"
tools = runpy.run_path(here / "profile-support.py")
actors = {
    "selected": (root / "shared-bias-column-admission/full/entry",
                 root / "wide-dense-right-product", "baseline", "A"),
    "two-rows": (root / "wide-dense-right-product/qualified/entry",
                 root / "wide-dense-right-product", "packed", "B"),
    "four-rows": (root / "quartet-dense-right-product/qualified/entry",
                  root / "quartet-dense-right-product", "packed", "B"),
}

def prepare(actor):
    paths, trial, role, arm = actors[actor]
    folder = here / actor
    details, refs = tools["build"](folder, case, paths)
    trace = json.loads((trial / "physical-work.json").read_text())[f"{arm}-original"]
    assert refs["mech_object"] == trace["object_sha256"], actor
    math = trace["arithmetic"]
    assert math["symbol"] == "mech_compact_f64_products_packed"
    start = min(details["mech"]["sites"]["packed_arithmetic"])
    linked = tools["bytes_at"](folder / "mech-profile", start, math["code_bytes"])
    assembly = (trial / "reach" / role / "original" / "object.asm").read_text()
    object_address, = re.findall(r"(?m)^([0-9a-f]+) <_mech_compact_f64_products_packed>:$", assembly)
    begin = int(object_address, 16)
    end = begin + math["code_bytes"]
    words = {
        int(at, 16): int(word, 16)
        for at, word in re.findall(r"(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+", assembly)
        if begin <= int(at, 16) < end
    }
    assert linked == b"".join(struct.pack("<I", words[at]) for at in range(begin, end, 4)), actor
    blocks = json.loads((trial / "stage-work.json").read_text())[role]["blocks"]
    return actor, (folder, details, refs, blocks)

with ThreadPoolExecutor(3) as pool:
    state = dict(pool.map(prepare, actors))

report = {actor: {"binding": values[2], "periods": {}} for actor, values in state.items()}
for period, order in ((127, ("selected", "two-rows", "four-rows")),
                      (223, ("four-rows", "two-rows", "selected"))):
    for actor in order:
        folder, details, refs, blocks = state[actor]
        sample = tools["measure"](folder, details, "mech", period)
        start = min(details["mech"]["sites"]["packed_arithmetic"])
        offsets = Counter()
        for line in (folder / f"mech-{period}.txt").read_text().splitlines():
            if line.startswith("logical "):
                continue
            stage, count, pc, _, _ = line.split(" ", 4)
            if stage != "1":
                continue
            point = int(pc) + details["mech"]["prefix"] - start
            found = {block["stage"] for block in blocks.values()
                     if block["loop_head_offset"] <= point < block["block_end_offset"]}
            assert len(found) <= 1, (actor, point)
            if found:
                offsets[found.pop()] += int(count)
        sample["product_loops"] = dict(offsets)
        assert sum(offsets.values()) <= sample["regions"]["packed_arithmetic"]
        report[actor]["periods"][str(period)] = sample
        print(actor, period, sample["samples"], sample["regions"]["packed_arithmetic"], dict(offsets), flush=True)
(here / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
