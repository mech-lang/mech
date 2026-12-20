"""End-to-end alternative LZ compressor on the Apple silicon history backend.

Run with the path to the release Mech compiler. Generate a new source in a
temporary directory. No changes to the production compressor or its config.
"""
import argparse
from pathlib import Path
import random
import re
import runpy
import struct
import subprocess
import tempfile
import zlib

LIB = Path(__file__).resolve().parents[1]
MAX_MATCH = 130
WINDOW = 1 << 14
LITERALS = 286
# Only the sliding parser, its store fallback and shared generic code are needed.
ENTRY = b"""alternate-into(input<[u8]>, output<[u8]>) => (out<[u8]>) :=
  length := sequence/length(input)
  candidate := (length >= 41472u64? | true => level6-find-stored-island(input, length) | false => {begin: 0u64, end: 0u64, ready: false})
  reference := length > 1048576u64
  island := candidate.ready && !reference
  out := (length >= 257u64?
    | true => level6-reference-compress(input, output, length, candidate.begin, candidate.end, island)
    | false => deflate-store-uncompressed(input, output)).

alternate-into(input<[u8]>, output<[u8]>)
"""


def change_once(source, text, replacement):
    if source.count(text) != 1:
        raise ValueError("source declaration changed at " + text)
    return source.replace(text, replacement)


def declaration(name, body):
    # Literal codes 286 and 287 are reserved. Remove their slots without
    # changing the codewords assigned to any of the remaining symbols.
    if name in {"fixed-packed-price", "deflate-main-code-extra", "deflate-fixed-main-codewords"}:
        row = re.search(r"\[([\du ]+)\]", body)
        words = row[1].split()
        if len(words) != 320:
            raise ValueError(name)
        return body[:row.start(1)] + " ".join(words[:LITERALS]+words[288:]) + body[row.end(1):]
    # The shorter alphabet changes the packed offset base, total count
    # and trim bound. The output format still has the standard distance codes.
    changes = {288: LITERALS, 289: LITERALS+1, 319: LITERALS+31, 320: LITERALS+32,
               258: MAX_MATCH}
    if name.startswith(("level6-window-", "level6-reference-", "level6-prepared-")) or name in {
            "level6-seeded-history", "level6-in-window", "rebase-node"}:
        changes[32768] = WINDOW
    if name.startswith("level6-window-") or name == "level6-seeded-history":
        changes.update({98303: 3*WINDOW-1, 65537: 2*WINDOW+1, 32767: WINDOW-1})
    if name == "level6-window-prepare":
        changes.update({16384: WINDOW//2, (1<<64)-16384: (1<<64)-WINDOW//2})
    if name == "level6-window-head3":
        changes[15] = WINDOW.bit_length()-1
    if name == "level6-window-slot4":
        changes[65535] = 2*WINDOW-1
    if name == "level6-medium-hash":
        changes.update({16: 32-WINDOW.bit_length(), 65535: 2*WINDOW-1})
    # Reduce the low token field independently of the code recipe and
    # search reply. Producers and consumers must agree across all paths.
    bits = MAX_MATCH.bit_length()
    if name in {"level6-reference-record-match", "level6-period-token"}:
        body = change_once(body, "shift-left-wrap(at, 25u64)", f"shift-left-wrap(at, {bits+16}u64)")
        body = change_once(body, "shift-left-wrap(distance, 9u64)", f"shift-left-wrap(distance, {bits}u64)")
    if name in {"level6-write-tokens", "level6-write-coded-tokens", "level6-small-frequencies"}:
        body = change_once(body, "shift-right-wrap(token, 25u64)", f"shift-right-wrap(token, {bits+16}u64)")
        body = change_once(body, "and(token, 511u64)", f"and(token, {(1<<bits)-1}u64)")
        body = change_once(body, "shift-right-wrap(token, 9u64)", f"shift-right-wrap(token, {bits}u64)")
    if name == "level6-reference-prefers-next":
        body = change_once(body, "4u64 * (next-length - length)", "8u64 * (next-length - length)")
        body = change_once(body, "bits/leading-zeros(distance) + 2u64", "bits/leading-zeros(distance) + 3u64")
    if name == "level6-lookahead-floor":
        body = change_once(body, "distance) + 3u64", "distance) + 4u64")
        body = change_once(body, "weight, 3u64), 2u64", "weight, 7u64), 3u64")
    if name == "optimal-sampled-minimum":
        changes[4096] = 3072
    if name == "optimal-choose-minimum":
        body = change_once(body, "used >= 80u64)? | true => 3u64", "used >= 80u64)? | true => 4u64")
    body = body.replace(":1,98304>", f":1,{3*WINDOW}>")
    return re.sub(r"\b(\d+)(?=u64\b|u16\b)", lambda m: str(changes.get(int(m[1]), int(m[1]))), body)


def source():
    assembly = runpy.run_path(str(LIB/"assemble-level6.py"))
    full = assembly["assemble"]((LIB/"mechdeflate.mec").read_bytes(), (LIB/"level6.mec").read_bytes())
    defs = assembly["definitions"](full)
    # A state machine declaration and its transition body are retained
    # with the immediately preceding declaration by the fragment parser.
    owners = {fsm: name for name, body in defs.items()
              for fsm in re.findall(rb"^#([A-Z][\w-]*)\(", body, re.M)}

    def dependencies(body):
        return (assembly["referenced_names"](body)
                + [owners[k] for k in re.findall(rb"#([A-Z][\w-]*)\(", body)])
    pending = dependencies(ENTRY)
    needed = set()
    while pending:
        name = pending.pop()
        if name in defs and name not in needed:
            needed.add(name)
            pending.extend(dependencies(defs[name]))
    imports = re.findall(rb"^\+>[^\n]*\n", full, re.M)
    selected = [declaration(name.decode(), body.decode()).encode()
                for name, body in defs.items() if name in needed]
    return b"".join(imports)+b"\n"+b"".join(selected)+b"\n"+ENTRY


def stage(root):
    files = []
    compressor = source()
    for stem, workers in (("alternate", 2), ("serial", 0)):
        path = root/(stem+".mec")
        path.write_bytes(compressor)
        # Do not import any setting that names a generated routine.
        config = "\n".join(line for line in (LIB/"level6.mcfg").read_text().splitlines()
                           if "mech_compact_numeric_" not in line)+"\n"
        worker = '    { name: "MECH_COMPACT_HISTORY_WORKERS" value: "'+str(workers)+'" }'
        config = change_once(config, "  legacy: [", "  legacy: [\n"+worker)
        path.with_suffix(".mcfg").write_text(config)
        files.append(path)
    return files


def check_mismatched_reader(compiler, root, source_file):
    """One writer disagrees with the producer. Its token proof must fail."""
    text = source_file.read_text()
    shift = MAX_MATCH.bit_length() + 16
    correct = f"shift-right-wrap(token, {shift}u64)"
    wrong = f"shift-right-wrap(token, {shift+1}u64)"
    if text.count(correct) < 2:
        raise AssertionError("missing ordinary and coded readers")
    broken = root/"mismatched.mec"
    broken.write_text(text.replace(correct, wrong, 1))
    command = [compiler, "--no-config", "build", broken, "--backend", "cranelift",
               "--emit", "compact-library", "--compiler-config", source_file.with_suffix(".mcfg"),
               "--native-compile-limits", LIB/"level6-native-compile-limits.json",
               "--out", root/"mismatched-package"]
    check = subprocess.run(command, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if check.returncode == 0 or "InvalidPlan" not in check.stdout:
        raise AssertionError("expected rejection of inconsistent token fields\n" + check.stdout[-1000:])
    print("Rejected inconsistent token position shift")


def build(compiler, root):
    parallel, serial = stage(root)
    limits = LIB/"level6-native-compile-limits.json"
    package = root/"package"
    subprocess.run([compiler, "--no-config", "build", parallel, "--backend", "cranelift",
                    "--emit", "compact-library", "--compiler-config", parallel.with_suffix(".mcfg"),
                    "--native-compile-limits", limits, "--library-default", "2",
                    "--library-entry", "1", serial, serial.with_suffix(".mcfg"), limits,
                    "--out", package], check=True)
    for obj, threaded in [(package/"build/program.o", True), (package/"levels/1/program.o", False)]:
        imports = subprocess.check_output(["nm", "-u", obj], text=True)
        if (("mech_compact_with_prepared_matches_" in imports) != threaded
                or ("mech_compact_pin_prepared_matches" in imports) != threaded
                or ("mech_compact_apply_prepared_matches" in imports) != threaded):
            raise AssertionError(f"unexpected history lowering in {obj}")
    return package


def matches(encoded):
    """Read the actual token limits, independently of the zlib round trip."""
    cursor = 0

    def bits(n):
        nonlocal cursor
        start = cursor >> 3
        value = int.from_bytes(encoded[start:start+3], "little") >> (cursor & 7)
        cursor += n
        assert cursor <= len(encoded)*8
        return value & ((1 << n)-1)

    def alphabet(widths):
        # Canonical code assignment in increasing length and symbol order.
        table = {}
        code = 0
        for width in range(1, max(widths)+1):
            code <<= 1
            for sym, length in enumerate(widths):
                if length == width:
                    table[width, code] = sym
                    code += 1

        def read():
            value = 0
            for n in range(1, 16):
                value = (value << 1) + bits(1)
                if (n, value) in table:
                    return table[n, value]
            raise ValueError("invalid prefix")
        return read

    final = False
    while not final:
        final, kind = bits(1), bits(2)
        if kind == 0:
            cursor = (cursor+7) & ~7
            length = bits(16)
            assert bits(16) == (length ^ 65535)
            cursor += 8*length
            continue
        if kind == 1:
            literal = alphabet([8]*144+[9]*112+[7]*24+[8]*8)
            distance = alphabet([5]*32)
        else:
            assert kind == 2
            nl, nd, nh = 257+bits(5), 1+bits(5), 4+bits(4)
            assert nl <= LITERALS
            code_lengths = [0]*19
            order = [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15]
            for k in order[:nh]:
                code_lengths[k] = bits(3)
            code = alphabet(code_lengths)
            lengths = []
            while len(lengths) < nl+nd:
                sym = code()
                if sym < 16:
                    lengths.append(sym)
                elif sym == 16:
                    lengths.extend([lengths[-1]]*(3+bits(2)))
                elif sym == 17:
                    lengths.extend([0]*(3+bits(3)))
                else:
                    lengths.extend([0]*(11+bits(7)))
            assert len(lengths) == nl+nd
            literal, distance = alphabet(lengths[:nl]), alphabet(lengths[nl:])
        while True:
            sym = literal()
            if sym == 256:
                break
            if sym < 256:
                continue
            length_base = (3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,
                           35,43,51,59,67,83,99,115,131,163,195,227,258)
            i = sym-257
            length = length_base[i]+bits(0 if i == 28 else max(0, i//4-1))
            d = distance()
            extra = max(0, d//2-1)
            span = d+1 if d < 4 else 1+((2+(d&1)) << extra)+bits(extra)
            yield length, span
    assert (cursor+7)//8 == len(encoded)


def cases():
    rng = random.Random(719)
    # Distances on both sides of the new epoch, plus an out-of-window
    # repeat. Long copies must be split by the smaller match cap.
    motif = rng.randbytes(12289)
    yield b""
    yield b"uncompressed"
    yield (motif*3)[:2*WINDOW+3]
    yield (motif*3)[:2*WINDOW+4]
    yield motif*110
    distant = rng.randbytes(WINDOW+157)
    yield (distant+motif*3+distant)*21
    yield bytes(rng.randrange(11) for _ in range(182339))


def verify(caller):
    inputs = list(cases())
    data = b"".join(struct.pack("<I",len(x))+x for x in inputs)
    out = subprocess.check_output([caller],input=data)
    seen = 0
    longest = farthest = 0
    for raw in inputs:
        streams = []
        for serial in (True, False):
            workers, count = struct.unpack_from("<II",out)
            stream, out = out[8:8+count], out[8+count:]
            assert len(stream) == count
            decoder = zlib.decompressobj(-15)
            assert decoder.decompress(stream) == raw
            assert decoder.eof and not decoder.unused_data and not decoder.unconsumed_tail
            if serial:
                assert workers == 0
            else:
                # The first full stripe needs two epochs and the input guard.
                # These two adjacent sizes detect a hard-coded larger window.
                if len(raw) < 2*WINDOW+4:
                    assert workers == 0
                elif len(raw) == 2*WINDOW+4:
                    assert workers == 1
                else:
                    assert workers == 2
            streams.append(stream)
        assert streams[0] == streams[1], "history changed the encoded output"
        pairs = list(matches(streams[1]))
        for width, gap in pairs:
            assert 0 < width <= MAX_MATCH and 0 < gap <= WINDOW
            longest, farthest = max(longest,width), max(farthest,gap)
        seen += len(pairs)
        print(len(raw), "bytes,", workers, "workers,", len(pairs), "matches")
    assert not out and longest == MAX_MATCH and farthest > WINDOW//2
    print("Verified",seen,"matches, maximum length",longest,"maximum distance",farthest)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compiler", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        package = build(args.compiler.resolve(),root)
        check_mismatched_reader(args.compiler.resolve(), root, root/"alternate.mec")
        caller = root/"caller"
        subprocess.run(["cc","-std=c11","-O2","-Wall","-Wextra","-Werror",
                        "-I"+str(package/"include"), Path(__file__).with_name("alternate_history.c"),
                        package/"lib/libalternate.a", "-liconv","-lresolv","-lz","-pthread","-o",caller],
                       check=True)
        verify(caller)


if __name__ == "__main__":
    main()
