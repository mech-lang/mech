"""Locate and sample the admitted contiguous floating fold."""
from argparse import ArgumentParser
from pathlib import Path

from attribute_score_row import instructions
from recover_workers import digest, read, write


def loop(origin, code):
    candidates = []
    for end, (op, argument) in code.items():
        if op not in {"b", "b.lo", "b.ls", "b.ne"}:
            continue
        start = int(argument.split()[0], 16) - origin
        if not 0 < end - start < 220:
            continue
        body = [code[addr] for addr in range(start, end + 4, 4)]
        if ([op for op, _ in body].count("fdiv") == 1
            and sum(op == "ldr" and "[sp" not in a for op,a in body) == 3
            and all("[sp" not in a for _, a in body)):
            candidates.append((start,end,body))
    [selected] = candidates
    return selected


def summarize(qualified, profile, out):
    samples = read(profile / "results.json")
    results = {}
    for size, details in samples.items():
        folder = profile / size
        obj = qualified / "md-grid" / size / "original" / "entry.o"
        metadata = read(obj.with_name("entry.metadata.json"))
        assert digest(obj) == digest(folder / "entry.o") == details["object_sha256"]
        run, = metadata["ordered_float_range_folds"]
        start, end, body = loop(*instructions(folder / "mech-entry.asm"))
        counts = {}
        for period in (173,277):
            hits = 0
            for line in (folder / f"samples-{period}.txt").read_text().splitlines():
                if line.startswith("1 "):
                    _, count, offset, _, _ = line.split(" ",4)
                    if start <= int(offset) <= end:
                        hits += int(count)
            assert hits > 0
            row = details["samples"][f"mech-{period}"]
            counts[period] = dict(fold=hits, entry_stack=row["stack_samples"],
                                  execution=sum(row["symbols"].values()))
        results[size] = dict(object_sha256=details["object_sha256"], run=run,
                             steady_range=[start,end], steady_instructions=len(body), samples=counts)
    write(out, results)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("qualified","profile","out"):
        cli.add_argument(name,type=Path)
    args = cli.parse_args()
    summarize(args.qualified,args.profile,args.out)
