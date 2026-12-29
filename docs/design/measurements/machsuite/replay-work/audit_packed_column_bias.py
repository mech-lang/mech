"""Audit packed bias stores, preserved dot work, and timing placements."""
from collections import Counter
from pathlib import Path
import subprocess
import sys

from attribute_window import decode, loops
from audit_shared_right_lane_products import machine_words, observations, verify_ratios
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

SIZES = ("small", "stock", "large")
LANES = ("whole", "entry")
DOT = Counter({"ldr": 5, "sub": 1, "add": 2, "uzp1.2d": 2, "fmul.2d": 4,
               "fadd.2d": 4, "uzp2.2d": 2, "cbnz": 1})
UPDATE = Counter({"add": 4, "ldp": 2, "fmul.2d": 6, "fsub.2d": 2, "stp": 1,
                  "fadd": 4, "mov": 2, "cmp": 1, "b.lo": 1})


def function(object_file, symbol):
    code = subprocess.check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=" + symbol, object_file], text=True,
    )
    address, words = machine_words(code)
    return address, words, decode(code)


def update_loop(object_file, symbol):
    address, words, code = function(object_file, symbol)
    [(begin, end)] = [(begin, end) for begin, end, ops in loops(code) if ops == UPDATE]
    return dict(symbol=symbol, offset=begin, address=address + begin,
                words=[words[i] for i in range(begin, end + 4, 4)])


def emitted(parent, trial, out):
    probe = read(Path(trial + "-probe-objects/results.json"))
    changed = {"backprop/" + size for size in SIZES}
    assert len(probe) == 30
    assert {case for case, event in probe.items() if event["changed"]} == changed
    result = {}
    for size in SIZES:
        case = "backprop/" + size
        roots = {role: Path(stem + "-qualified", case, "original")
                 for role, stem in (("A", parent), ("B", trial))}
        objects = {role: root / "entry.o" for role, root in roots.items()}
        meta = {role: read(root / "entry.metadata.json") for role, root in roots.items()}
        assert digest(objects["B"]) == probe[case]["sha256"]
        assert meta["B"]["fused_column_epilogues"] == [
            dict(entry=62, exit=64, pointwise=1, transposed_left=False),
            dict(entry=81, exit=83, pointwise=1, transposed_left=False),
        ]
        assert "biased_column_product_leaf" not in meta["A"]
        leaf = meta["B"]["biased_column_product_leaf"]
        assert leaf["eligible_sites"] == [62, 81]
        _, plain_a, _ = function(objects["A"], "_mech_compact_column_product")
        _, plain_b, _ = function(objects["B"], "_mech_compact_column_product")
        assert plain_a == plain_b
        _, _, code = function(objects["B"], "_" + leaf["symbol"])
        dots = [(begin, end) for begin, end, ops in loops(code) if ops == DOT]
        assert len(dots) == 2
        stores = [pc for pc, (op, args) in code.items() if op == "stp" and args.startswith("q")]
        assert len(stores) == 2
        expected = ("ldp", "fadd.2d", "fadd.2d", "stp")
        assert all(tuple(code[i][0] for i in range(pc - 12, pc + 4, 4)) == expected for pc in stores)
        shapes = read(Path("cases", case, "typed-inputs.json"))
        steps = shapes["examples"]["shape"][0]
        cells = sum(shapes[name]["shape"][0] for name in ("first-bias", "second-bias"))
        loops_by_role = {role: update_loop(objects[role], symbol)
                         for role, symbol in (("A", "_.Lfn12"), ("B", "_.Lfn13"))}
        assert loops_by_role["A"]["words"] == loops_by_role["B"]["words"]
        text = {role: {"object_sha256": data["object_sha256"], "stack_bytes": data["stack_bytes"],
                       "code_bytes": data["code_bytes"]} for role, data in meta.items()}
        result[case] = dict(text=text, leaf=leaf, paired_dot_instruction_count=sum(DOT.values()),
                            bias_store_instructions=expected, paired_dot_offsets=dots,
                            omitted_intermediate_stores=steps*cells,
                            omitted_intermediate_loads=steps*cells,
                            omitted_intermediate_bytes=2*8*steps*cells,
                            update_loops=loops_by_role)
        print(case, steps*cells, "intermediate stores and corresponding loads removed", flush=True)
    write(out / "emitted.json", result)
    return result


def audit_group(plan, group, selector, case, result):
    expected = result[case]
    actors = plan["actors"][group][selector] if isinstance(selector, str) and "/" in selector else plan["actors"][f"{group}/{selector:04x}"]
    receipt = {}
    for role, actor in actors.items():
        file = Path(actor["path"], actor["binary"])
        assert digest(file) == actor["binary_sha256"]
        if role == "C":
            continue
        assert digest(file.with_name("entry.o")) == expected["text"][role]["object_sha256"]
        resolved = update_loop(file, expected["update_loops"][role]["symbol"])
        assert resolved["words"] == expected["update_loops"][role]["words"]
        receipt[role] = dict(binary_sha256=actor["binary_sha256"],
                             entry_address=actor["entry_address"], update_address=resolved["address"])
    assert receipt["A"]["entry_address"] == receipt["B"]["entry_address"]
    return dict(actors=receipt, same_hot_address=receipt["A"]["update_address"] == receipt["B"]["update_address"])


def timed(trial, out, result):
    primary = Path(trial + "-matched")
    plan = read(primary / "plan.json")
    rows = observations(primary, plan)
    point = read(primary / "results.json")
    assert point["plan_sha256"] == digest(primary / "plan.json")
    assert point["observation_sha256"] == digest(primary / "observations.jsonl")
    receipts = {}
    for (lane, case), values in rows.items():
        verify_ratios(values, point[lane]["cases"][case])
        actors = plan["actors"][lane][case]
        assert (actors["A"]["binary_sha256"] != actors["B"]["binary_sha256"]) == (case in result)
        if case in result:
            receipts[lane + "/" + case] = audit_group(plan, lane, case, case, result)
        else:
            for actor in actors.values():
                assert digest(Path(actor["path"], actor["binary"])) == actor["binary_sha256"]
    for size in SIZES:
        case = "backprop/" + size
        folder = Path(trial + "-placement-" + size)
        plan = read(folder / "plan.json")
        control = read(folder / "results.json")
        assert control["plan_sha256"] == digest(folder / "plan.json")
        assert control["observations_sha256"] == digest(folder / "observations.jsonl")
        for (lane, pad), values in observations(folder, plan, placement=True).items():
            verify_ratios(values, control[lane]["placement"][f"{pad:04x}"])
            receipts[f"{lane}/{case}/{pad:04x}"] = audit_group(plan, lane, pad, case, result)
    write(out / "timed.json", receipts)
    for name, row in sorted(receipts.items()):
        print(name, "hot update at equal address" if row["same_hot_address"] else row["actors"])


if __name__ == "__main__":
    parent, trial, *flags = sys.argv[1:]
    out = Path(trial + "-proof")
    out.mkdir(exist_ok=True)
    proof = emitted(parent, trial, out)
    if "--timed" in flags:
        timed(trial, out, proof)
