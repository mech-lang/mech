"""Assemble the Level 6 fragment with declarations from the shared encoder.

Declaration boundaries follow mechdeflate.mec's top-level layout.
"""
import re
import sys
from pathlib import Path

LIBRARY = Path(__file__).resolve().parent
ENTRY = b"\ndeflate-compress-into(input<[u8]>, output<[u8]>)\n"
DECLARATION = re.compile(rb"^(?:<([a-z][\w-]*)>|([a-z][\w-]*))(?=\(|\s*:=)", re.M)
NAME = re.compile(rb"[a-z][\w-]*")


def definitions(source):
    starts = list(DECLARATION.finditer(source))
    ends = [match.start() for match in starts[1:]] + [len(source)]
    return {
        match[1] or match[2]: source[match.start():end]
        for match, end in zip(starts, ends)
    }


def referenced_names(source):
    return NAME.findall(re.sub(rb"//[^\n]*", b"", source))


def assemble(shared, level6):
    shared = shared.replace(b"\r\n", b"\n")
    level6 = level6.replace(b"\r\n", b"\n")
    if not shared.endswith(ENTRY):
        raise ValueError("expected the Level 12 entry at the end of the shared source")
    common = definitions(shared[:-len(ENTRY)])
    # The compact source parser has a fixed work budget. Keep the transitive
    # dependencies of the Level 6 fragment in their original declaration order.
    needed = set()
    pending = referenced_names(level6)
    while pending:
        name = pending.pop()
        if name in common and name not in needed:
            needed.add(name)
            pending.extend(referenced_names(common[name]))
    imports = re.findall(rb"^\+>[^\n]*\n", shared, re.M)
    return b"".join(imports) + b"\n" + b"".join(
        definition for name, definition in common.items() if name in needed
    ) + b"\n" + level6


if __name__ == "__main__":
    sys.stdout.buffer.write(assemble(
        (LIBRARY / "mechdeflate.mec").read_bytes(),
        (LIBRARY / "level6.mec").read_bytes(),
    ))
