"""Trace exact sparse decompositions and verify the matched worker links."""
from pathlib import Path
import sys

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble, live_words, verify
from audit_shared_sparse_tails import Trace, fixture
from recover_workers import digest, read, write

stem, parent = sys.argv[1:3]
if "--verify" in sys.argv:
    verify(stem)
    raise SystemExit

folder = Path(stem + "-proof")
folder.mkdir(exist_ok=True)
probes = read(Path(stem + "-probe-objects/results.json"))
assert len(probes) == 30
assert {case for case, info in probes.items() if info["changed"]} == {
    "spmv/" + size for size in ("small", "stock", "large")
}
facts = {}
for size in ("small", "stock", "large"):
    case = "spmv/" + size
    regions, rows, terms = fixture(Path("cases", case, "typed-inputs.json"))
    symbol = "_.Lfn6"
    objects = {
        "A": Path(parent + "-qualified", case, "original", "entry.o"),
        "B": Path(stem + "-probe-objects", case, "entry.o"),
    }
    f = dict(symbol=symbol, objects={}, leaf_words={}, arithmetic={}, trace={})
    for role, obj in objects.items():
        asm = disassemble(obj, symbol)
        (folder / f"spmv-{size}-{role}.asm").write_text(asm)
        trace = Trace(asm, regions).run(rows, terms, prevalidated=role == "B")
        code = decode(asm)
        candidates = [(at, end, counters) for at, end, counters in loops(code)
                      if counters["fmul"] == counters["fadd"] == 1]
        at, end, operations = max(candidates, key=lambda loop:trace["visits"][loop[0]])
        assert trace["visits"][at] == trace["visits"][end] > 0
        if role == "B":
            assert operations["cmp"] == 0 and operations["ldr"] == 3
            assert trace["key_checks"] <= 2
        f["arithmetic"][role] = dict(first=at, last=end, instructions=sum(operations.values()),
                                    reached=trace["visits"][at], ops=operations)
        f["trace"][role] = trace
        f["objects"][role] = digest(obj)
        f["leaf_words"][role] = live_words(asm)[1]
        f["baseline" if role == "A" else "candidate"] = f["arithmetic"][role]
    assert f["objects"]["B"] == probes[case]["sha256"]
    facts[case] = f
    before, after = (f["trace"][role] for role in "AB")
    print(case, "terms", terms,
          [(key, before[key], after[key]) for key in ("instructions", "branches", "key_checks")],
          "loop", [f["arithmetic"][role]["instructions"] for role in "AB"], flush=True)
write(folder / "emitted.json", facts)
