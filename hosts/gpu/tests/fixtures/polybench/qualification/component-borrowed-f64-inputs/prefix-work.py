"""Census the unique admitted MVT path to the first allocator invocation."""
import json
from pathlib import Path
import re
import subprocess

here = Path(__file__).resolve().parent
disassembler = "/opt/homebrew/opt/llvm/bin/llvm-objdump"
records = {}
for arm, symbol in (
    ("baseline", "_mech_compact_closed_v2"),
    ("candidate", "_mech_compact_borrowed_f64_inputs_v1"),
):
    image = here / arm / "arm/whole/arm/mvt/original/worker"
    asm = subprocess.check_output([disassembler, "--disassemble-symbols=" + symbol, image], text=True)
    instructions = []
    for line in asm.splitlines():
        match = re.match(r"^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+([a-z.0-9]+)\s*(.*)$", line)
        if match:
            address, mnemonic, operands = match.groups()
            if mnemonic in ("blr", "bl"):
                # Only guards can leave this straight path. All targets are
                # outside the reached instruction interval.
                assert all(
                    int(re.search("0x([0-9a-f]+)", suffix).group(1), 16) > int(address, 16)
                    for _, op, suffix in instructions
                    if op.startswith("b.") or op in ("cbz", "cbnz", "tbz", "tbnz")
                )
                assert not any(op in ("b", "br", "ret") for _, op, _ in instructions)
                records[arm] = {
                    "symbol": symbol, "prefix_instructions": len(instructions),
                    "prefix_loads": sum(op in ("ldr", "ldur", "ldp") for _, op, _ in instructions),
                    "shape_or_admission_branches": sum(op.startswith("b.") or op in
                        ("cbz", "cbnz", "tbz", "tbnz") for _, op, _ in instructions),
                    "allocator_call_offset": int(address, 16) - int(instructions[0][0], 16),
                }
                (here / (arm + "-admission.asm")).write_text(
                    "\n".join(f"{pc} {op} {arg}".rstrip() for pc, op, arg in instructions) + "\n"
                )
                break
            instructions.append((address, mnemonic, operands))
    assert arm in records
records["transport_words"] = {"baseline": 30, "candidate": 20}
(here / "prefix-work.json").write_text(json.dumps(records, indent=2) + "\n")
print(json.dumps(records, indent=2))
