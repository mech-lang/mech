"""Bind the dominant update-loop samples to the published timed object."""
from collections import Counter
from pathlib import Path
import subprocess
import sys

from attribute_window import decode, loops
from audit_shared_right_lane_products import machine_words
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

def disassemble(binary, symbol):
    return subprocess.check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=" + symbol, binary], text=True
    )

def verify(stem, role="B"):
    profile = Path(stem + "-backprop-warm")
    plan = read(Path(stem + "-matched/plan.json"))
    samples = read(profile / "results.json")
    receipts = {}
    for size in ("small", "stock"):
        key = "backprop/" + size
        folder = profile / size / role
        before = plan["actors"]["entry"][key][role]
        root, _ = machine_words(disassemble(folder / "mech-entry", "_mech_compact_closed_v2"))
        assert root == before["entry_address"]
        symbol = "_.Lfn12"
        capture = disassemble(folder / "mech-entry", symbol)
        (folder / "fused-update.asm").write_text(capture)
        leaf, body = machine_words(capture)
        code = decode(capture)
        regions = [(lo, high, work) for lo, high, work in loops(code)
                   if high - lo <= 512 and work["fmul.2d"] >= 2]
        assert regions
        inputs = [folder / "entry.o"]
        for lane in ("entry", "whole"):
            actor = plan["actors"][lane][key][role]
            binary = Path(actor["path"], actor["binary"])
            assert digest(binary) == actor["binary_sha256"]
            assert digest(binary.with_name("entry.o")) == digest(folder / "entry.o")
            inputs.append(binary)
        for file in inputs:
            _, words = machine_words(disassemble(file, symbol))
            for low, high, _ in regions:
                assert [words[pc] for pc in range(low, high + 4, 4)] == [
                    body[pc] for pc in range(low, high + 4, 4)]
        runs = {}
        for period in (173, 277):
            source = folder / f"samples-{period}.txt"
            records = [line.split(" ", 4) for line in source.read_text().splitlines() if line.startswith("1 ")]
            leaf_pcs = Counter()
            total = sum(int(n) for _, n, _, _, _ in records)
            base = leaf - root
            for _, n, pc, _, tag in records:
                if tag == ".Lfn12":
                    leaf_pcs[int(pc) - base] += int(n)
            assert sum(leaf_pcs.values()) == samples[f"{size}/{role}/{period}"]["symbols"][".Lfn12"]
            assert all(pc in code for pc in leaf_pcs)
            work = [
                dict(first=lo, last=hi, instructions=sum(ops.values()), ops=ops,
                     samples=sum(leaf_pcs[pc] for pc in range(lo, hi + 4, 4)))
                for lo, hi, ops in regions
            ]
            work.sort(key=lambda loop: loop["samples"], reverse=True)
            runs[period] = dict(total=total, leaf=sum(leaf_pcs.values()), loops=work,
                                log_sha256=digest(source),
                                pcs=leaf_pcs)
            print(role, size, period, "leaf", round(runs[period]["leaf"]/total*100, 1),
                  "hottest", [(hex(row["first"]), row["instructions"], round(row["samples"]/total*100,1))
                              for row in work[:3]], flush=True)
        receipts[key] = dict(object=digest(folder / "entry.o"),
                             linked_files={str(file): digest(file) for file in inputs}, runs=runs)
    write(profile / ("fused-update-proof.json" if role == "B" else "fused-update-before.json"), receipts)

if __name__ == "__main__":
    verify(*sys.argv[1:])
