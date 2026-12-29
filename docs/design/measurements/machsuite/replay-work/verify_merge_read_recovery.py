"""Check exact Merge Sort output and checked recovery with real size fixtures."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from recover_workers import write
from verify_range_replay import WORKER, run


def merge_worker():
    start = WORKER.index("    let mut negative =")
    stop = WORKER.index("    overlap.input[offset + 1]", start)
    code = (WORKER[:start] + WORKER[stop:]).replace("allocation_count >= 16", "allocation_count >= 1")
    code = code.replace("[view[0], count, count, 1, count, view[5]]",
                        "[view[0], count, count, count, 1, view[5]]")
    code = code.replace("sort_by_key(|word| *word as u32)", "sort_by_key(|word| *word as i64)")
    code = code.replace("overlap.input[offset + 4] = count / 2", "overlap.input[offset + 3] = count / 2")
    code = code.replace("[i32::MIN, 17, -17, i32::MAX, -1, 0, 0, -1, 17]",
                        "[i64::MIN, 17, -17, i64::MAX, -1, 0, 0, -1, 17]")
    return code


def verify(before, after, out):
    code = merge_worker()

    def case(task):
        size, form = task
        a = run(before, size, form, "before", out, "merge", code)
        b = run(after, size, form, "after", out, "merge", code)
        assert a == b, (size, form)
        print(size, form, len(b), "matching outcomes", flush=True)
        return "/".join(task), b

    with ThreadPoolExecutor(max_workers=3) as pool:
        tasks = [(size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")]
        write(out / "results.json", dict(pool.map(case, tasks)))


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for field in ("baseline", "candidate", "out"):
        cli.add_argument(field, type=Path)
    args = cli.parse_args()
    verify(args.baseline.resolve(), args.candidate.resolve(), args.out.resolve())
