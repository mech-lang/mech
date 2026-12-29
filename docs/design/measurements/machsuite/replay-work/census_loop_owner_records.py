"""Attribute ordinary allocations to the reached calls in a frozen linked Mech object."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import re
import shutil
import subprocess
import sys

from recover_workers import CLANG, FROZEN, digest, expected, outputs, read, run, write

[previous] = sys.argv[1:]
base = Path(previous + "-owner-allocation-proof")
source_root = Path(previous + "-qualified")
wrapper = r'''
#include <inttypes.h>
#include <stdio.h>
#include <mach-o/dyld.h>
typedef struct { uint64_t data, owner_or_status; } backing;
backing observed_original_backing(void *, uint64_t, uint64_t, uint64_t, uint64_t);
__attribute__((noinline)) backing mech_compact_allocate_backing(
    void *heap, uint64_t count, uint64_t stride, uint64_t alignment, uint64_t zeroed) {
  uintptr_t caller = (uintptr_t)__builtin_return_address(0) - _dyld_get_image_vmaddr_slide(0);
  backing result = observed_original_backing(heap, count, stride, alignment, zeroed);
  fprintf(stderr, "site 0x%" PRIxPTR " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",
          caller, count, stride, zeroed);
  return result;
}
backing observed_original_reusable_backing(void *, uint64_t, uint64_t, uint64_t, uint64_t);
__attribute__((noinline)) backing mech_compact_allocate_reusable_backing(
    void *heap, uint64_t count, uint64_t stride, uint64_t alignment, uint64_t zeroed) {
  uintptr_t caller = (uintptr_t)__builtin_return_address(0) - _dyld_get_image_vmaddr_slide(0);
  backing result = observed_original_reusable_backing(heap, count, stride, alignment, zeroed);
  fprintf(stderr, "site 0x%" PRIxPTR " %" PRIu64 " %" PRIu64 " %" PRIu64 "\n",
          caller, count, stride, zeroed);
  return result;
}
'''


def census(size):
    case = "backprop/" + size
    fixture = expected(case)
    source = source_root / case / "original"
    folder = base / size / "census"
    folder.mkdir(parents=True, exist_ok=True)
    for name in ("entry.o", "entry.rs", "packets.rs"):
        shutil.copy2(source / name, folder / name)
    assert digest(source / "entry.o") == digest(folder / "entry.o")
    shutil.copytree(source / "compact_runtime", folder / "compact_runtime", dirs_exist_ok=True)
    runtime = folder / "compact_runtime/mod.rs"
    text = runtime.read_text()
    for provider in ("backing", "reusable_backing"):
        original = "fn mech_compact_allocate_" + provider + "("
        observed = "fn observed_original_" + provider + "("
        assert text.count(original) == 1
        text = text.replace(original, observed)
    point = "        let data = if let Some(header) = small {"
    assert text.count(point) == 1
    text = text.replace(point,
        '        eprintln!("shared {} {}", bytes, small.is_some() || recycled.is_some());\n'
        '        if recycled.is_some() { eprintln!("recycled {}", bytes); }\n' + point)
    start = text.index("    fn allocate_numeric_scratch")
    stop = text.index("    fn account_allocation", start)
    part = text[start:stop]
    assert 1 <= part.count("Box::into_raw(Box::new(") <= 2
    for item in ("record", "owner"):
        old = f"Box::into_raw(Box::new({item}))"
        new = '{ eprintln!("descriptor boxed"); ' + old + ' }'
        part = part.replace(old, new)
    if "*recycled_owner = owner;" in part:
        part = part.replace("*recycled_owner = owner;",
                            'eprintln!("descriptor reused"); *recycled_owner = owner;')
    text = text[:start] + part + text[stop:]
    runtime.write_text(text)
    (folder / "allocation-shim.c").write_text(wrapper)
    run([CLANG, *FROZEN["clang_flags"], "-c", "allocation-shim.c", "-o", "allocation-shim.o"], folder, "shim")
    cmd = read(source / "entry-link.json")
    run([*cmd[:-3], "-C", "link-arg=allocation-shim.o", *cmd[-3:]], folder, "link")
    out = run(["./mech-entry"], folder, "census")
    result = outputs(out.splitlines(), fixture)
    receipt = read(source.parent / "qualification.json")["original"]["qualified"]["entry"]
    assert result == receipt["output_sha256"]
    logging = (folder / "census.stderr").read_text().splitlines()
    asm = subprocess.check_output(
        [str(Path(CLANG).with_name("llvm-objdump")), "-d",
         "--disassemble-symbols=_mech_compact_closed_v2", "mech-entry"],
        text=True, cwd=folder)
    (folder / "root.asm").write_text(asm)
    [start] = re.findall(r"(?m)^([0-9a-f]+) <_mech_compact_closed_v2>:", asm)
    start = int(start, 16)
    calls = {int(pc, 16) for pc in re.findall(
        r"(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(?:bl\s+[^\n]*<_mech_compact_allocate_(?:reusable_)?backing>|blr\s+x\d+)",
        asm)}
    sequence = []
    descriptors = []
    cursor = 0
    while cursor < len(logging):
        _, bytes_, reused = logging[cursor].split()
        cursor += 1
        recycled = None
        if cursor < len(logging) and logging[cursor].startswith("recycled "):
            recycled = int(logging[cursor].split()[1])
            assert recycled == int(bytes_)
            cursor += 1
        descriptor = None
        if cursor < len(logging) and logging[cursor].startswith("descriptor "):
            descriptor = logging[cursor].split()[1]
            cursor += 1
        if cursor < len(logging) and logging[cursor].startswith("site "):
            _, address, cells, stride, zeroed = logging[cursor].split()
            cursor += 1
            address = int(address, 16) - 4
            assert address in calls, (hex(address), hex(start))
            assert int(bytes_) == int(cells) * int(stride)
            site = (f"0x{address-start:x}", int(cells), int(zeroed))
        else:
            site = (None, None, None)
        descriptors.append(descriptor)
        sequence.append((*site, int(bytes_), recycled is not None, reused == "true"))
    examples = dict(small=41, stock=163, large=326)[size]
    visits = [sequence[i:i + 20] for i in range(0,len(sequence),20)]
    assert len(visits) == examples * 2 and len(visits[-1]) == 20
    first = visits[0]
    assert visits[:examples] == visits[examples:]
    assert all([row[:-2] for row in visit] == [row[:-2] for row in first] for visit in visits)
    direct = [sum(not row[-1] for row in visit) for visit in visits[:examples]]
    print(case, "logical requests per example", len(first),
          "allocator calls", sum(direct), "per example range", min(direct), max(direct), flush=True)
    half = examples * 20
    assert descriptors[:half] == descriptors[half:]
    boxed = descriptors[:half].count("boxed")
    recorded = descriptors[:half].count("reused")
    print(case, boxed, "fresh boxed descriptors,", recorded, "record reuses", flush=True)
    return case, dict(boxed_descriptors=boxed, reused_descriptors=recorded, object_sha256=digest(source / "entry.o"), output_sha256=result,
                      shim_sha256=digest(folder / "allocation-shim.o"), examples=examples,
                      recycled=sum(sum(row[-2] for row in visit) for visit in visits[:examples]),
                      allocator_calls=sum(direct),
                      rows=[dict(offset=pc, cells=cells, bytes=bytes_, zeroed=zeroed,
                                 allocator_calls=sum(not visit[i][-1] for visit in visits[:examples]),
                                 recycled=sum(visit[i][-2] for visit in visits[:examples]))
                            for i, (pc, cells, zeroed, bytes_, _, _) in enumerate(first)])


with ThreadPoolExecutor(max_workers=3) as pool:
    result = dict(pool.map(census, ("small", "stock", "large")))
write(base / "census.json", result)
