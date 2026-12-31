"""Compile two renamed sources and compare their Mach-O instructions with a control package."""
import argparse
import hashlib
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

from check_default_config import run_consumer

LIBRARY = Path(__file__).resolve().parents[1]


def renamed(text):
    # The entry expression repeats a declared name. Rename calls and definitions
    # together, retaining the exact byte extent of each source location.
    names = set(re.findall(r"^([a-z][\w-]*)\(", text, re.M))
    if not names or not all(re.search("^" + re.escape(n) + r"\([^=]*?=>", text, re.M) for n in names):
        raise ValueError("unresolved declaration")
    translated = {
        name: chr(97 + (ord(name[0]) - 97 + 13) % 26) + name[1:]
        for name in names
    }
    if set(translated.values()).intersection(re.findall(r"[a-z][\w-]*", text)):
        raise ValueError("rename would capture a name")
    pattern = r"(?<![\w/-])(" + "|".join(map(re.escape, sorted(names))) + r")(?=\()"
    result = re.sub(pattern, lambda m: translated[m[1]], text)
    if len(result) != len(text) or re.search(pattern, result):
        raise ValueError("incomplete rename")
    return result, len(names)


def instructions(path):
    raw = path.read_bytes()
    if struct.unpack_from("<I", raw)[0] != 0xFEEDFACF:
        raise ValueError("expected a 64-bit little-endian Mach-O object")
    offset = 32
    for _ in range(struct.unpack_from("<I", raw, 16)[0]):
        command, size = struct.unpack_from("<II", raw, offset)
        if command == 25:  # LC_SEGMENT_64
            for i in range(struct.unpack_from("<I", raw, offset + 64)[0]):
                name, segment, _, count, start = struct.unpack_from(
                    "<16s16sQQI", raw, offset + 72 + 80 * i
                )
                if segment.rstrip(b"\0") == b"__TEXT" and name.rstrip(b"\0") == b"__text":
                    if not count or start + count > len(raw):
                        raise ValueError("invalid instruction extent")
                    return raw[start:start + count]
        offset += size
    raise ValueError(f"missing instructions in {path}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compiler", type=Path)
    parser.add_argument("control", type=Path, help="package built by build-two-level.sh")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as path:
        root = Path(path)
        # The control package requests the short append projection at both levels.
        leased = run_consumer(args.control, root)
        if leased != {6, 12}:
            raise ValueError(f"expected terminal leases at both levels, got {sorted(leased)}")
        target = root / "library"
        for name, source in [
            ("alpha", (LIBRARY / "mechdeflate.mec").read_text()),
            ("beta", subprocess.check_output([sys.executable, LIBRARY / "assemble-level6.py"], text=True)),
        ]:
            text, count = renamed(source)
            (root / f"{name}.mec").write_text(text)
            print(name, count, "renamed functions")
        subprocess.run([
            args.compiler.resolve(), "--no-config", "build", root / "alpha.mec",
            "--backend", "cranelift", "--emit", "compact-library",
            "--compiler-config", LIBRARY / "compiler.mcfg",
            "--native-compile-limits", LIBRARY / "native-compile-limits.json",
            "--library-default", "24", "--library-entry", "9", root / "beta.mec",
            LIBRARY / "level6.mcfg", LIBRARY / "level6-native-compile-limits.json",
            "--out", target,
        ], check=True)
        for original, renamed_path in [
            ("build/program.o", "build/program.o"),
            ("levels/6/program.o", "levels/9/program.o"),
        ]:
            expected = instructions(args.control / original)
            if instructions(target / renamed_path) != expected:
                raise ValueError(f"machine code changed in {original}")
            print(original, len(expected), hashlib.sha256(expected).hexdigest())


if __name__ == "__main__":
    main()
