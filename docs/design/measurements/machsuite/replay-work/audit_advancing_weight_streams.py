"""Verify the ordered update and its linked advancing memory instructions."""
from argparse import ArgumentParser
from pathlib import Path
import re
import subprocess

from attribute_window import decode, loops
import audit_deinterleaved_halfword_packs as matched
from recover_workers import CLANG, digest, read, write

SIZES = ("small", "stock", "large")


def find_update(object_file, advanced):
    nm = Path(CLANG).with_name("llvm-nm")
    symbols = subprocess.check_output([nm, "-n", object_file], text=True)
    matches = []
    for symbol in re.findall(r"(?m)^[a-f0-9]+ [tT] (_\.Lfn\d+)$", symbols):
        asm = matched.disassemble(object_file, symbol)
        code = decode(asm)
        for first, last, ops in loops(code):
            if (last - first > 128
                    or ops["fmul.2d"] != 6 or ops["fsub.2d"] != 2
                    or ops["ldp"] != 2 or ops["stp"] != 1
                    or ops["fadd"] != 4 or ops["mov"] != 2):
                continue
            body = [code[pc] for pc in range(first, last + 4, 4)]
            memory = [(op, args.split(";")[0].rstrip()) for op, args in body if op in ("ldp", "stp")]
            writeback = []
            for op, args in memory:
                result = re.search(r"\[(x\d+)\], #(0x[0-9a-f]+|\d+)$", args)
                if result:
                    base, step = result.groups()
                    assert int(step, 0) == 32, (symbol, op, args)
                    writeback.append(base)
            if advanced and len(writeback) != 3 or not advanced and writeback:
                continue
            assert all("[sp" not in args for _, args in body)
            if advanced:
                assert len(set(writeback)) == 3
            matches.append((symbol, asm, dict(first=first, last=last, instructions=len(body),
                                              ops=ops, memory=memory, writeback=writeback,
                                              ordered_float=[(op, args) for op, args in body
                                                             if op.startswith("f") or op == "mov"])))
    result = {symbol: (asm, info) for symbol, asm, info in matches}
    assert len(result) == len(matches)
    return result


def preflight(stem, previous):
    folder = Path(stem + "-proof")
    folder.mkdir(exist_ok=True)
    inventory = read(Path(stem + "-probe-objects/results.json"))
    reached = {case for case, fact in inventory.items() if fact["changed"]}
    assert len(inventory) == 30 and reached == {"backprop/" + size for size in SIZES}, reached
    receipt = {}
    for case in sorted(reached):
        old = Path(previous + "-qualified", case, "original/entry.o")
        new = Path(stem + "-probe-objects", case, "entry.o")
        assert digest(new) == inventory[case]["sha256"]
        updates = {"A": find_update(old, False), "B": find_update(new, True)}
        assert set(updates["A"]) == set(updates["B"]) == {"_.Lfn10", "_.Lfn12"}
        leaves = {}
        for symbol in sorted(updates["A"]):
            before, a = updates["A"][symbol]
            after, b = updates["B"][symbol]
            assert a["instructions"] == 23 and b["instructions"] == 19
            assert [op for op, _ in a["ordered_float"]] == [op for op, _ in b["ordered_float"]]
            if symbol == "_.Lfn12":
                assert a["ordered_float"] == b["ordered_float"]
            objects = {}
            words = {}
            for role, path, assembly in (("A", old, before), ("B", new, after)):
                label = case.replace("/", "-") + "-" + symbol.removeprefix("_.") + "-" + role
                (folder / (label + ".asm")).write_text(assembly)
                objects[role] = digest(path)
                _, words[role] = matched.live_words(assembly)
            leaves[symbol] = dict(symbol=symbol, baseline=a, candidate=b, arithmetic={"A": a, "B": b},
                                  objects=objects, leaf_words=words)
            print(case, symbol, a["instructions"], "→", b["instructions"], b["memory"], flush=True)
        receipt[case] = leaves["_.Lfn12"]
        receipt[case]["other_update"] = leaves["_.Lfn10"]
    write(folder / "emitted.json", receipt)



def verify_timed(stem):
    verify_actor = matched.audit_actors

    def audit(actors, proof):
        result = verify_actor(actors, proof)
        result["other_update"] = verify_actor(actors, proof["other_update"])
        return result

    matched.audit_actors = audit
    matched.verify(stem)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("stem")
    cli.add_argument("--previous")
    args = cli.parse_args()
    if args.previous:
        preflight(args.stem, args.previous)
    else:
        verify_timed(args.stem)
