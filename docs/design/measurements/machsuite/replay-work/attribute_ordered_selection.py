"""Locate the joined selection in the exact sampled MachSuite objects."""
from argparse import ArgumentParser
from pathlib import Path

from attribute_score_row import instructions
from recover_workers import digest, read, write


def loop(origin, code):
    loops = []
    for end, (operation, operands) in code.items():
        if operation != "b":
            continue
        start = int(operands.split()[0], 16) - origin
        if not 0 < end - start < 128:
            continue
        body = [code[pc] for pc in range(start, end + 4, 4)]
        ops = [mnemonic for mnemonic, _ in body]
        inputs = [a for op, a in body if op == "ldr" and "lsl #3" in a]
        if len(inputs) == 2 and ops.count("csel") == 3 and ops.count("str") == 1:
            loops.append((start, end, body))
    [match] = loops
    return match


def summarize(qualified, profile, out):
    all_samples = read(profile / "results.json")
    work = {}
    for size, cases in all_samples.items():
        folder = profile / size
        obj = qualified / "merge" / size / "original" / "entry.o"
        metadata = read(obj.with_name("entry.metadata.json"))
        run, = metadata["ordered_selection_runs"]
        assert digest(obj) == digest(folder / "entry.o") == metadata["object_sha256"]
        start, end, body = loop(*instructions(folder / "mech-entry.asm"))
        samples = {}
        for period in (173, 277):
            rows = (folder / f"mech-{period}.samples").read_text().splitlines()
            hits = 0
            for row in rows:
                stage, count, offset, _, _ = row.split(" ", 4)
                if stage == "1" and start <= int(offset) <= end:
                    hits += int(count)
            assert hits > 0
            observed = cases[f"mech-{period}"]
            samples[period] = dict(selection=hits, execution=sum(observed["symbols"].values()),
                                   entry_stack=observed["stack_samples"])
        work[size] = dict(object_sha256=digest(obj), run=run, steady_range=[start,end],
                          steady_instructions=len(body), steady_stack_accesses=sum("[sp" in a for _, a in body),
                          samples=samples)
    write(out, work)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("qualified", "profile", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    summarize(args.qualified, args.profile, args.out)
