"""Verify the reached grid bytes and native input packing for all three sizes."""
from collections import Counter
from pathlib import Path
import re
import sys

from recover_workers import read, write
from trace_batched_halfword_validation import PackTrace, lanes, packed


class WordPlaneTrace(PackTrace):
    filter_address = 0x500000

    def __init__(self, asm, values):
        super().__init__(asm, values)
        self.registers["x2"] = self.filter_address

    def before_filter(self, pc):
        op, args = self.asm[pc]
        if op not in ("ldr", "ldp"):
            return False
        address = re.search(r"\[([^\]]+)\]", args).group(1)
        _, pointer = self.read_pointer(address)
        return self.filter_address <= pointer < self.filter_address + 72

    def vector(self, op, parts):
        if not op.startswith("uzp1."):
            return super().vector(op, parts)
        count, width = {"uzp1.4s": (4, 32), "uzp1.8h": (8, 16)}[op]
        destination, a, b = parts
        selected = [*lanes(self.raw(a), width, count)[::2], *lanes(self.raw(b), width, count)[::2]]
        self.save(destination, packed(selected, width))

    def compare(self, values, role, loop):
        self.execute(self.before_filter, role)
        bytes_expected = 8 * len(values)
        assert self.read_bytes == Counter(dict.fromkeys(range(bytes_expected), 1))
        assert len(self.pack_bytes) == len(values) * 2
        addresses = sorted(self.pack_bytes)
        assert addresses == list(range(addresses[0], addresses[0] + len(addresses)))
        result = bytes(self.bytes_written[at] for at in addresses)
        assert result == b"".join(value.to_bytes(2, "little", signed=True) for value in values)
        groups = len(values) // 32
        assert self.visits[loop["first"]] == self.visits[loop["last"]] == groups
        if role == "B":
            assert self.counts["uzp1.4s"] == groups * 8 and self.counts["uzp1.8h"] == groups * 4
            assert self.counts["sqxtn.2s"] == 0
        return dict(instructions=sum(self.counts.values()), groups=groups, grid_bytes=bytes_expected,
                    pack_bytes=len(result), to_scalar=self.counts["mov.d"], ops=self.counts,
                    pcs=sorted(self.visits))


if __name__ == "__main__":
    [stem] = sys.argv[1:]
    folder = Path(stem + "-proof")
    results = {}
    for case, fact in read(folder / "emitted.json").items():
        values = read(Path("cases", case, "typed-inputs.json"))["source-grid"]["values"]
        row = {}
        for role, key in (("A", "baseline"), ("B", "candidate")):
            assembly = (folder / (case.replace("/", "-") + "-" + role + ".asm")).read_text()
            row[role] = WordPlaneTrace(assembly, values).compare(values, role, fact[key])
        results[case] = row
        print(case, row["A"]["instructions"], "→", row["B"]["instructions"],
              "issued instructions with identical packed bytes", flush=True)
    write(folder / "pack-trace.json", results)
