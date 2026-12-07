"""Count coefficient loads that feed the indexed SIMD multiplications."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

trial = Path(__file__).resolve().parent
old = Path("/private/tmp/mech-polybench-unrolled-consumer-tiles")
symbol = "_mech_compact_borrowed_f64_packet_v1"
ports = json.loads((trial / "all-entry/2mm/original/inputs.json").read_bytes())
rows, producer_terms = ports["A"]["shape"]
shared, columns = ports["C"]["shape"]
assert rows % 4 == 0


def inspect(label, lane, worker, row_pairs):
    asm = subprocess.check_output(
        ["xcrun", "llvm-objdump", "-d", "--disassemble-symbols=" + symbol, worker], text=True,
    )
    (trial / f"{label}-{lane}.s").write_text(asm)
    instructions = [(int(pc, 16), op, args.strip()) for pc, op, args in re.findall(
        r"(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(\S+)([^\n]*)$", asm
    )]
    loops = []
    for end, latch, args in instructions:
        if latch not in {"cbnz", "b.lo", "b.ne", "b.lt", "b.hi"}:
            continue
        target = re.search(r"0x([0-9a-f]+)\b", args)
        if not target or int(target[1], 16) >= end:
            continue
        start = int(target[1], 16)
        body = [(at, op, operands) for at, op, operands in instructions if start <= at <= end]
        counts = Counter(op for _, op, _ in body)
        tiles = [tile for tile in (4, 8) if columns % tile == 0
                 and counts["fmul.2d"] == row_pairs * tile * (shared + 1)]
        if tiles:
            loops.append((len(body), tiles[0], body))
    count, tile, body = min(loops)
    weights = {}
    uses = Counter()
    for at, op, args in body:
        if op == "ldp":
            match = re.match(r"q(\d+), q(\d+), \[", args)
            if match:
                for reg in match.groups():
                    weights[reg] = at
        if op == "fmul.2d":
            indexed = re.search(r"v(\d+)(?:\.d)?\[[01]\]$", args)
            if indexed:
                uses[weights[indexed[1]]] += 1
    assert sum(uses.values()) == shared * tile * row_pairs
    assert len(uses) == shared * tile // 4
    assert set(uses.values()) == {4 * row_pairs}
    # Stack-relative reads are the producer's admitted scratch. Verify their
    # offsets cover that exact bank and there are no consumer spills.
    stack_loads = [
        (op, int(offset or "0"))
        for _, op, args in body
        if (match := re.search(r"\[sp(?:, #(-?\d+))?\]", args))
        for offset in [match[1]]
    ]
    assert all(op in {"ldr", "ldur"} for op, _ in stack_loads)
    if stack_loads:
        offsets = sorted(offset for _, offset in stack_loads)
        assert len(offsets) == shared * row_pairs
        assert offsets == list(range(offsets[0], offsets[0] + shared * row_pairs * 16, 16))
    executions = rows // (2 * row_pairs) * (columns // tile)
    return {
        "worker_sha256": hashlib.sha256(worker.read_bytes()).hexdigest(),
        "rows_per_band": row_pairs * 2,
        "shared_coefficients_per_load": 4,
        "uses_per_coefficient": row_pairs,
        "consumer_columns_per_tile": tile,
        "total_instructions_per_tile": count,
        "tile_executions": executions,
        "coefficient_loads_per_tile": len(uses),
        "coefficient_loads_per_call": len(uses) * executions,
        "ordered_products_per_call": sum(uses.values()) * executions,
        "loop_address": [hex(body[0][0]), hex(body[-1][0])],
        "op_counts": dict(Counter(op for _, op, _ in body)),
    }


report = {}
for lane, relative in {
    "entry": "all-entry/2mm/original/worker",
    "whole": "all-arm/whole/arm/2mm/original/worker",
}.items():
    report[lane] = {
        "baseline": inspect("baseline", lane, old / relative, 1),
        "candidate": inspect("candidate", lane, trial / relative, 2),
    }
    a, b = report[lane].values()
    assert a["coefficient_loads_per_call"] == 2 * b["coefficient_loads_per_call"]
    assert a["ordered_products_per_call"] == b["ordered_products_per_call"]
(trial / "reached-work.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report, indent=2))
