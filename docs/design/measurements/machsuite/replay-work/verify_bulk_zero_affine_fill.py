"""Verify sparse fills, full outputs, and unchanged allocation denial."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import sys

from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, run, write
from verify_affine_grid import SAMPLE, build, cases as affine_cases


def cross(start, rows, cols, selected_row, selected_column):
    text = SAMPLE.replace("index - 7u64", f"index - {start}u64").replace("17u64", f"{cols}u64")
    text = text.replace("row == 3u64", f"row == {selected_row}u64").replace("col == 5u64", f"col == {selected_column}u64")
    text = text.replace("7u64..=193u64", f"{start}u64..={start+rows*cols-1}u64").replace("false => 7i64", "false => 0i64")
    want = [8-2*c if r == selected_row else r+6 if c == selected_column else 0
            for r in range(rows) for c in range(cols)]
    return text, want


def cases():
    for name, text, want, affine in affine_cases():
        yield name, text, want, affine, False
    for start, rows, cols, r, c in [(7,11,17,3,5),(1,15,12,0,0),(19,20,11,19,10),(3,9,26,6,1)]:
        text, want = cross(start, rows, cols, r, c)
        yield f"zero-{start}-{rows}-{cols}", text, want, True, True
    for nonzero in (4, 5):
        base, _ = cross(1, 16, 8, 3, 1)
        arm = "0i64"
        for r in reversed(range(nonzero)):
            arm = f"(row == {r}u64? | true => 8i64 - x * 2i64 | false => {arm})"
        text = base[:base.index("  value :=")] + f"  value := {arm}.\n\n[grid-value(index) | index <- 1u64..=128u64]\n"
        yield f"density-{nonzero}", text, [8-2*c if r<nonzero else 0 for r in range(16) for c in range(8)], True, nonzero==4
    source,_=cross(4, 11, 17, 3, 5)
    yield "sparse-intermediate-overflow", source.replace("8i64 - x * 2i64", "9223372036854775807i64 + x"), None, False, False


def verify(before, after, out):
    def compare(test):
        name, text, want, affine, bulk, form = test
        folder = out / name / form
        data = []
        objects = []
        for side, compiler in [("before", before), ("after", after)]:
            path = folder / side
            data.append(build(compiler, path, text, form, affine, want))
            listing = run([OBJDUMP, "-d", "-r", "entry.o"], path, "disassemble")
            (path / "entry.asm").write_text(listing)
            assert (bool(re.search(r"ARM64_RELOC_\S+\s+_memset\b", listing))) == (side == "after" and bulk), (name, form, side)
            objects.append(digest(path / "entry.o"))
        assert data[0] == data[1] and (objects[0]!=objects[1]) == bulk, (name, form)
        print(name, form, bulk, "matched complete outputs and denial", flush=True)
        return name+"/"+form, dict(bulk=bulk, output_words=len(want or []), exact_calls=3)

    tasks = [(*row, form) for row in cases() for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=2) as pool:
        write(out / "results.json", dict(pool.map(compare, tasks)))


if __name__ == "__main__":
    verify(*(Path(arg).resolve() for arg in sys.argv[1:]))
