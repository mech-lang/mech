"""Account for the emitted score-row loop in the sampled qualified object."""

from argparse import ArgumentParser
from pathlib import Path
import re

from recover_workers import digest, read, write


def instructions(path):
    encoded = re.findall(
        r"(?m)^[ \t]*([0-9a-f]+):[ \t]+[0-9a-f]{8}[ \t]+(\S+)[ \t]*(.*)$",
        path.read_text(),
    )
    origin = int(encoded[0][0], 16)
    return origin, {int(pc, 16) - origin: (op, args) for pc, op, args in encoded}


def checked_loop(origin, entry):
    loops = []
    for end, (operation, operands) in entry.items():
        if operation != "b":
            continue
        start = int(operands.split()[0], 16) - origin
        if not 0 < end - start < 256:
            continue
        body = [entry[pc] for pc in range(start, end + 4, 4)]
        ops = [op for op, _ in body]
        if (ops.count("adds") == 3 and ops.count("strb") == 1
                and ops.count("ldrb") == 1 and ops.count("str") == 1):
            loops.append((start, end, body))
    [loop] = loops
    return loop


def summarize(qualified, profile, out):
    all_samples = read(profile / "results.json")
    results = {}
    for size, cases in all_samples.items():
        folder = profile / size
        obj = qualified / "nw" / size / "original" / "entry.o"
        metadata = read(obj.with_name("entry.metadata.json"))
        run, = metadata["score_row_runs"]
        assert digest(obj) == digest(folder / "entry.o") == metadata["object_sha256"]
        origin, entry = instructions(folder / "mech-entry.asm")
        start, end, body = checked_loop(origin, entry)
        samples = {}
        for period in (173, 277):
            observed = cases[f"mech-{period}"]
            hits = []
            for line in (folder / f"mech-{period}.samples").read_text().splitlines():
                stage, count, pc, _, _ = line.split(" ", 4)
                if stage == "1" and start <= int(pc) <= end:
                    hits.append(int(count))
            assert hits
            samples[period] = {
                "mech_execution": sum(observed["symbols"].values()),
                "mech_entry": observed["symbols"]["entry"],
                "mech_init_helper": observed["symbols"][".Lfn6"],
                "mech_entry_stack": observed["stack_samples"],
                "mech_score_row": sum(hits),
                "clang_entry": cases[f"clang-{period}"]["symbols"]["entry"],
            }
        results[size] = {
            "object_sha256": digest(obj),
            "admission": run,
            "steady_loop_offsets": [start, end],
            "steady_instructions": len(body),
            "steady_stack_accesses": sum("[sp" in operands for _, operands in body),
            "update_cells": (run["rows"] - 1) * (run["columns"] - 1),
            "code_bytes": metadata["code_bytes"],
            "stack_bytes": metadata["stack_bytes"],
            "samples": samples,
        }
    write(out, results)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("qualified", "profile", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    summarize(args.qualified, args.profile, args.out)
