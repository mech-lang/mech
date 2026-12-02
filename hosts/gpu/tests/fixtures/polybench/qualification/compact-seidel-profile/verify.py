"""Verify the retained data off-line. Rebuild diagnostic actors optionally on Apple Silicon."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import sys
import tarfile
import tempfile
from contextlib import contextmanager

ROOT = Path(__file__).resolve().parent


def check(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def code(image, address, size):
    """Map a virtual address to the AArch64 Mach-O __text bytes."""
    magic, cpu, _, _, count = struct.unpack_from("<IIIII", image)
    check(magic == 0xFEEDFACF and cpu == 0x0100000C, "expected 64-bit AArch64 Mach-O")
    command = 32
    for _ in range(count):
        kind, length = struct.unpack_from("<II", image, command)
        if kind == 0x19:
            sections, = struct.unpack_from("<I", image, command + 64)
            for index in range(sections):
                at = command + 72 + 80 * index
                name, _, start, span, offset = struct.unpack_from("<16s16sQQI", image, at)
                if name.rstrip(b'\x00') == b'__text' and start <= address and address + size <= start + span:
                    begin = offset + address - start
                    return image[begin:begin + size]
        command += length
    raise ValueError("requested range outside the text section")


def run(folder, *args, capture=False):
    return subprocess.run(args, cwd=folder, check=True, capture_output=capture, text=True)


def symbol(folder, image, name):
    symbols = run(folder, "nm", "-an", image, capture=True).stdout
    match = re.search(r"(?m)^([0-9a-fA-F]+)\s+[Tt]\s+_" + re.escape(name) + "$", symbols)
    check(match is not None, f"missing {name}")
    return int(match[1], 16)


def materialize(folder, manifest):
    payload = ROOT / "evidence.tar.gz"
    check(sha(payload.read_bytes()) == manifest["archive"], "archive fingerprint")
    with tarfile.open(payload, "r:gz") as archive:
        check(set(archive.getnames()) == set(manifest["files"]), "archive inventory")
        for name, expected in manifest["files"].items():
            path = Path(name)
            check(not path.is_absolute() and ".." not in path.parts, "invalid member path")
            member = archive.getmember(name)
            check(member.isfile(), "unexpected non-file member")
            data = archive.extractfile(member).read()
            check(sha(data) == expected, f"hash mismatch: {name}")
            target = folder / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)


def verify(folder, native, sample):
    load = lambda name: json.loads((folder / name).read_bytes())
    ident = load("profile-identity.json")
    report = load("attribution.json")
    previous = (folder / "attribution.json").read_bytes()
    check(previous == (ROOT / "attribution.json").read_bytes(), "report export mismatch")
    strict = (folder / "pinned-c").read_bytes()
    check(sha(strict) == ident["strict_donor_sha256"], "C donor")
    start, end = ident["strict_pc_range"]
    strict_text = code(strict, start, end-start)
    check(sha(strict_text) == ident["strict_computation_sha256"], "C numerical bytes")
    obj = (folder / "mech-compact.o").read_bytes()
    check(sha(obj) == ident["compact_object_sha256"], "Mech donor")
    phase_bytes = report["compact_phase"]["code_bytes"]
    compact_text = code(obj, 0, phase_bytes)
    check(sha(compact_text) == ident["linked_hot_phase_sha256"], "Mech numerical bytes")
    run(folder, sys.executable, "analyze.py")
    check(previous == (folder / "attribution.json").read_bytes(), "recomputed attribution disagrees")
    if native:
        run(folder, "clang", "-O2", "-c", "sampler.c", "-o", "sampler.o")
        run(folder, "clang", "-c", "strict.S", "-o", "strict.o")
        for actor, obj, sym, wanted in (
            ("compact", "mech-compact.o", "mech_compact_numeric_5", compact_text),
            ("strict", "strict.o", "profile_c_body", strict_text),
        ):
            executable = actor + "-profile"
            run(folder, "rustc", "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
                "--cfg", actor, "-C", "link-arg=" + obj, "-C", "link-arg=sampler.o",
                "profile-worker.rs", "-o", executable)
            entry = symbol(folder, executable, sym)
            check(code((folder/executable).read_bytes(),entry,len(wanted)) == wanted, f"{actor} linked bytes differ")
            total = len(wanted)
            if actor == "compact":
                wrapper = symbol(folder, executable, "mech_compact_closed_v2")
                check(wrapper - entry == 0x380, "sampled PC base")
                total = wrapper - entry + load("annotated/entry.metadata.json")["code_bytes"]
            run(folder, "./" + executable, "1", str(total), "179", capture=True)
            if sample:
                for period in (127, 223):
                    output = run(folder, "./" + executable, "5000", str(total), str(period), capture=True)
                    (folder / f"new-{actor}-{period}.hits").write_text(output.stdout)


@contextmanager
def output(target):
    if target is not None:
        target.mkdir(parents=True, exist_ok=False)
        yield target.resolve()
    else:
        with tempfile.TemporaryDirectory() as tmp:
            yield Path(tmp)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path)
    parser.add_argument("--sample", action="store_true")
    args = parser.parse_args()
    if args.sample and not args.native:
        parser.error("--sample requires --native")
    with output(args.native) as folder:
        materialize(folder, json.loads((ROOT / "SHA256.json").read_bytes()))
        verify(folder, args.native is not None, args.sample)
    print("Verified both numerical code ranges, both path histograms, all four PC profiles and the retained report.")


if __name__ == "__main__":
    main()
