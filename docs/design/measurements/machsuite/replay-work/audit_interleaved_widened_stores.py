"""Audit result-store lowering in the three emitted Stencil 2D loops."""
from argparse import ArgumentParser
from collections import Counter
from pathlib import Path
import re
import subprocess

from attribute_window import decode
from audit_deinterleaved_halfword_packs import disassemble, live_words, numerical_loop, verify
from recover_workers import CLANG, digest, read, write

REGISTER_PAIR = re.compile(
    r"\{\s*v(\d+)(?:\.4s)?,\s*v(\d+)(?:\.4s)?\s*\},\s*\[(x\d+|sp)\](.*)"
)


def find_leaf(obj):
    nm = Path(CLANG).with_name("llvm-nm")
    symbols = subprocess.check_output([nm, "-n", obj], text=True)
    leaves = []
    for symbol in re.findall(r"(?m)^[0-9a-f]+ [tT] (_\.Lfn\d+)$", symbols):
        assembly = disassemble(obj, symbol)
        if any(op.startswith("st2") for op, _ in decode(assembly).values()):
            leaves.append((symbol, assembly))
    [found] = leaves
    return found


def summarize(assembly, structure_stores):
    loop = numerical_loop(assembly)
    body = decode(assembly)
    instructions = [body[pc] for pc in range(loop["first"], loop["last"] + 1, 4)]
    stores = [(pc, args) for pc in range(loop["first"], loop["last"] + 1, 4)
              if (op := body[pc][0]).startswith("st2") and (args := body[pc][1])]
    moves = [(op, args) for op, args in instructions
             if op.startswith(("mov", "fmov")) and args[0] in "dqv"]
    histogram = Counter(op for op, _ in instructions)
    vector_loads = [(op, args) for op, args in instructions
                    if op.startswith(("ldr", "ldur", "ldp")) and args.startswith("q")]
    spills = [(op, args) for op,args in instructions if "[sp" in args and
              op.startswith(("ldr", "ldur", "ldp", "str", "stur", "stp", "st2"))]
    if structure_stores:
        assert len(stores) == 6 and histogram["sshr.4s"] == 6, histogram
        for (pc, args), advance in zip(stores, (True, False) * 3, strict=True):
            match = REGISTER_PAIR.fullmatch(args)
            assert match, args
            result, sign, base, rest = match.groups()
            assert (int(result) + 1) % 32 == int(sign)
            assert rest in ((", #0x20", ", #32") if advance else ("",)), (pc, args)
            assert body[pc-4] in (("sshr.4s", f"v{sign}, v{result}, #0x1f"),
                                  ("sshr.4s", f"v{sign}, v{result}, #31")), body[pc-4]
        assert all(REGISTER_PAIR.fullmatch(a[1]).group(3) == REGISTER_PAIR.fullmatch(b[1]).group(3)
                   for a, b in zip(stores[::2], stores[1::2], strict=True))
    else:
        assert not stores and histogram["stp"] == 6
        assert histogram["sshll.2d"] == histogram["sshll2.2d"] == 6
    return dict(**loop, ops=dict(histogram), loads=len(vector_loads), spills=spills, moves=moves)


def preflight(stem, parent, sizes):
    root = Path(stem + "-proof")
    root.mkdir(exist_ok=True)
    specs = read(Path(stem + "-probe-objects/results.json"))
    changed = {case for case, row in specs.items() if row["changed"]}
    assert len(specs) == 30 and changed == {"stencil2d/" + size for size in sizes}, changed
    results = {}
    for case in sorted(changed):
        paths = {"A": Path(parent + "-qualified", case, "original", "entry.o"),
                 "B": Path(stem + "-probe-objects", case, "entry.o")}
        name, trial = find_leaf(paths["B"])
        assemblies = {"A": disassemble(paths["A"], name), "B": trial}
        work = {role: summarize(asm, role == "B") for role, asm in assemblies.items()}
        a, b = (work[role] for role in "AB")
        assert a["loads"] == b["loads"], (case, a, b)
        for op in set(a["ops"]) | set(b["ops"]):
            if op.startswith(("smull", "smlal", "mla.", "mul.")):
                assert a["ops"].get(op) == b["ops"].get(op), (case, op)
        for role, assembly in assemblies.items():
            (root / (case.replace("/", "-") + "-" + role + ".asm")).write_text(assembly)
        assert specs[case]["sha256"] == digest(paths["B"])
        results[case] = dict(symbol=name, objects={k: digest(p) for k, p in paths.items()},
                             baseline=a, candidate=b, arithmetic=work,
                             leaf_words={role: live_words(asm)[1] for role, asm in assemblies.items()})
        print(case, "total", a["instructions"], "→", b["instructions"], "moves",
              len(a["moves"]), "→", len(b["moves"]), "spills",
              len(a["spills"]), "→", len(b["spills"]), flush=True)
    write(root / "emitted.json", results)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--previous")
    parser.add_argument("--size", action="append", choices=("small", "stock", "large"))
    args = parser.parse_args()
    if args.previous:
        preflight(args.stem, args.previous, args.size or ("small", "stock", "large"))
    else:
        verify(args.stem)
