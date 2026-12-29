"""Verify the sparse affine initializer's complete-span clear and retained overlays."""
from pathlib import Path
import re
import subprocess
import sys

from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


previous, experiment = sys.argv[1:3]
timed = "--timed" in sys.argv
changed = read(Path(experiment + "-probe-objects/results.json"))
assert {k for k, row in changed.items() if row["changed"]} == {"nw/small", "nw/stock", "nw/large"}
assert len(changed) == 30
out = Path(experiment + "-proof")
out.mkdir(exist_ok=True)

LINE = re.compile(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+")
RELOCATION = re.compile(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+ARM64_RELOC_\S+[ \t]+(\S+)")


def listing(file, symbol):
    text = subprocess.check_output([OBJDUMP, "-d", "-r", "--disassemble-symbols=" + symbol, file], text=True)
    words = LINE.findall(text)
    start = int(words[0][0], 16)
    return text, start, {int(a,16)-start: w for a,w in words}, {int(a,16)-start:s for a,s in RELOCATION.findall(text)}


def require_linked(binary, symbol, base_words, relocations):
    _, position, words, _ = listing(binary, symbol)
    # Every nonrelocated word must match the compiler object. The original
    # link-check observes the relocated function through its full output.
    assert all(words.get(k)==v for k,v in base_words.items() if k not in relocations), (binary, symbol)
    return position


results = {}
for size in ("small", "stock", "large"):
    key = f"nw/{size}"
    results[key] = {}
    for side in "AB":
        stage = (Path(previous + "-qualified", key, "original") if side=="A" else Path(experiment + "-probe-objects", key))
        meta = read(stage / "entry.metadata.json")
        assert digest(stage / "entry.o") == meta["object_sha256"]
        assert "compact affine integer fill" in (stage / ("emit.stderr" if side=="A" else "compile.stderr")).read_text()
        main, root_base, root_code, root_relocs = listing(stage / "entry.o", "_mech_compact_closed_v2")
        helper = [name for name in root_relocs.values() if name.startswith("_.Lfn")]
        assert len(set(helper))==1, helper
        symbol = helper[0]
        init, _, body, relocs = listing(stage / "entry.o", symbol)
        fn = out / f"{size}-{side}"
        fn.with_suffix(".root.asm").write_text(main)
        fn.with_suffix(".initializer.asm").write_text(init)
        code = decode(init)
        found_memset = {offset: name for offset,name in relocs.items() if name == "_memset"}
        assert bool(found_memset) == (side == "B")
        # The zero constant can live just before the actual innermost loop.
        zero_pack = [i for i,(op,args) in code.items() if op.startswith("movi") and args.endswith("#0x0")]
        assert bool(zero_pack) == (side=="A"), (size, side, zero_pack)
        [facts] = meta["score_row_runs"]
        rows, columns = facts["rows"], facts["columns"]
        count = rows*columns
        interior = (rows-1)*(columns-1)
        cells = count - interior
        text = Path("cases", key, "main.mec").read_text()
        assert "row == 1u64? | true => gap(column) | false => (column == 1u64? | true => gap(row) | false => 0i64)" in text
        assert f"index <- 1u64..={count}u64" in text
        entry = dict(loop_count=len(loops(code)), cells=count, sparse_cells=cells, interior=interior,
                     initializer_words=len(body), root_bytes=meta["code_bytes"],
                     object_sha256=meta["object_sha256"], external_clear=bool(found_memset))
        if timed:
            main = read(Path(experiment + "-matched/plan.json"))
            diag = read(Path(experiment + "-placement-" + size, "plan.json"))
            actors = [(lane+"/primary", main["actors"][lane][key][side]) for lane in ("entry","whole")]
            actors.extend((where, pair[side]) for where,pair in diag["actors"].items())
            entry["timed"]={}
            for where, actor in actors:
                binary = Path(actor["path"], actor["binary"])
                assert digest(binary) == actor["binary_sha256"] and digest(binary.parent/"entry.o")==entry["object_sha256"]
                address = require_linked(binary, "_mech_compact_closed_v2", root_code, root_relocs)
                target = require_linked(binary, symbol, body, relocs)
                assert address == actor["entry_address"]
                entry["timed"][where]=dict(entry=address, initialize=target)
        if side=="A":
            old_root, old_relocs = root_code, root_relocs
        else:
            assert old_root == root_code and old_relocs == root_relocs, key
        results[key][side] = entry
    a,b = results[key].values()
    assert (a["cells"], a["interior"])==(b["cells"], b["interior"])
    assert a["loop_count"]>b["loop_count"] and a["initializer_words"]>b["initializer_words"]
    if timed:
        assert all(b["timed"][k]["entry"]==job["entry"] for k,job in a["timed"].items())
    print(key, f"{b['interior']:,} interior cell writes replaced by clear of {b['cells']*8:,} bytes",
          f"with {b['sparse_cells']} overlay cells", "initializer counts",
          a["initializer_words"], b["initializer_words"], flush=True)
write(out/"attribution.json", results)
