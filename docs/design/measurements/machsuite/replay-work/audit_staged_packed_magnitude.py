"""Verify reached unpacking, signed-check elimination and matching timing links."""
from argparse import ArgumentParser
from collections import Counter
from pathlib import Path
import re
import subprocess

from attribute_window import decode, loops
from audit_deinterleaved_halfword_packs import disassemble, live_words, numerical_loop, verify
from recover_workers import CLANG, digest, read, write
from trace_batched_halfword_validation import lanes, packed
from trace_checked_word_planes import WordPlaneTrace


def leaf(binary):
    nm = Path(CLANG).with_name("llvm-nm")
    names = subprocess.check_output([nm, "-n", binary], text=True)
    matches = []
    for symbol in re.findall(r"(?m)^[0-9a-f]+ [tT] (_\.Lfn\d+)$", names):
        asm = disassemble(binary, symbol)
        if any(op == "sqxtn.2s" for op, _ in decode(asm).values()):
            matches.append((symbol, asm))
    [chosen] = matches
    return chosen


def classify(asm, unsigned, narrow_bytes):
    code = decode(asm)
    candidates = []
    expected_narrows = 24 if narrow_bytes == 2 else 8
    abs_op = "abs.8h" if narrow_bytes == 2 else "abs.4s"
    for first, last, histogram in loops(code):
        narrows = sum(n for op, n in histogram.items() if op.startswith("sqxtn"))
        if narrows == expected_narrows and histogram.get(abs_op, 0) == (0 if unsigned else 4):
            candidates.append((first, last, histogram))
    return [dict(first=first, last=last, instructions=sum(histogram.values()), ops=histogram)
            for first,last,histogram in candidates]


def arithmetic(asm, narrow_bytes):
    if narrow_bytes == 2:
        return numerical_loop(asm)
    for first, last, histogram in loops(decode(asm)):
        if histogram.get("mul.4s") == histogram.get("mla.4s") == 2:
            return dict(first=first, last=last, instructions=sum(histogram.values()))
    raise ValueError("missing two-pack window loop")


class StagedTrace(WordPlaneTrace):
    def __init__(self, assembly, values):
        super().__init__(assembly, values)
        self.registers["x3"] = 0x700000

    def transfer(self, op, args):
        if op == "str" and args.startswith("w"):
            location = re.search(r"\[([^\]]+)\]", args).group(1)
            _, address = self.read_pointer(location)
            self.pack_bytes.update(range(address, address + 4))
        super().transfer(op, args)

    def vector(self, op, parts):
        if op != "add.2d":
            return super().vector(op, parts)
        out, a, b = parts
        x, y = (lanes(self.raw(reg), 64, 2) for reg in (a, b))
        self.save(out, packed([low + high for low,high in zip(x,y,strict=True)], 64))

    def compare(self, values, role, loops, narrow_bytes):
        self.execute(self.before_filter, role)
        start, end = min(self.read_bytes), max(self.read_bytes) + 1
        assert end <= len(values) * 8 and start % 8 == end % 8 == 0
        assert self.read_bytes == Counter(dict.fromkeys(range(start, end), 1))
        reached_values = values[start // 8:end // 8]
        assert len(self.pack_bytes) == len(reached_values) * narrow_bytes
        places = sorted(self.pack_bytes)
        assert places == list(range(places[0], places[0] + len(places)))
        written = bytes(self.bytes_written[at] for at in places)
        assert written == b"".join(value.to_bytes(narrow_bytes, "little", signed=True) for value in reached_values)
        groups = len(reached_values) // (64 // narrow_bytes)
        iterations = groups if role == "A" else groups - 1
        [loop] = [candidate for candidate in loops
                  if self.visits[candidate["first"]] == self.visits[candidate["last"]] == iterations]
        assert self.counts["abs.8h" if narrow_bytes == 2 else "abs.4s"] == (4 * groups if role == "A" else 0)
        return loop, dict(instructions=sum(self.counts.values()), groups=groups, grid_begin=start,
                          grid_bytes=end-start, pack_bytes=len(written), ops=self.counts,
                          pcs=sorted(self.visits))


def preflight(stem, parent):
    root = Path(stem + "-proof")
    root.mkdir(exist_ok=True)
    probes = read(Path(stem + "-probe-objects/results.json"))
    changed = {name for name,x in probes.items() if x["changed"]}
    assert len(probes) == 30 and changed == {k + "/" + s for k in ("stencil2d", "stencil3d")
                                           for s in ("small", "stock", "large")}, changed
    emitted = {}
    trace = {}
    for case in sorted(changed):
        paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
                 "B": Path(stem + "-probe-objects", case, "entry.o")}
        symbol, trial = leaf(paths["B"])
        machine = {"A": disassemble(paths["A"], symbol), "B": trial}
        narrow_bytes = 2 if case.startswith("stencil2d/") else 4
        assert probes[case]["sha256"] == digest(paths["B"])
        grid = read(Path("cases", case, "typed-inputs.json"))["source-grid"]["values"]
        results = {}
        active = {}
        for role, asm in machine.items():
            (root / (case.replace("/", "-") + "-" + role + ".asm")).write_text(asm)
            precise = classify(asm, role == "B", narrow_bytes)
            active[role], results[role] = StagedTrace(asm, grid).compare(grid, role, precise, narrow_bytes)
        a, b = (active[role] for role in "AB")
        for op in ("ldp", "sqxtn.2s", "sqxtn2.4s", "sqxtn.4h", "sqxtn2.8h", "stp"):
            assert a["ops"].get(op) == b["ops"].get(op), (case, op)
        for field in ("groups", "grid_begin", "grid_bytes", "pack_bytes"):
            assert results["A"][field] == results["B"][field]
        trace[case] = results
        emitted[case] = dict(symbol=symbol, objects={k:digest(v) for k,v in paths.items()},
                             baseline=a, candidate=b,
                             leaf_words={role:live_words(asm)[1] for role,asm in machine.items()},
                             arithmetic={role:arithmetic(asm, narrow_bytes) for role,asm in machine.items()})
        abs_op = "abs.8h" if narrow_bytes == 2 else "abs.4s"
        print(case, "per group", a["instructions"], "→", b["instructions"],
              "reached", results["A"]["instructions"], "→", results["B"]["instructions"],
              "absolute values", results["A"]["ops"][abs_op], "→", results["B"]["ops"][abs_op],
              flush=True)
    write(root / "emitted.json", emitted)
    write(root / "pack-trace.json", trace)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--previous")
    args = parser.parse_args()
    if args.previous:
        preflight(args.stem, args.previous)
    else:
        verify(args.stem)
