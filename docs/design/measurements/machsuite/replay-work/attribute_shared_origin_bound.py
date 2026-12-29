"""Audit the reached fixed-origin admission and unchanged paired arithmetic."""
from pathlib import Path
from collections import Counter
from attribute_window import decode, loops
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write
import re, subprocess, sys

baseline, candidate = sys.argv[1:3]
timed = "--timed" in sys.argv[3:]


def disassemble(path):
    return subprocess.check_output(
        [OBJDUMP, "-d", "--disassemble-symbols=_mech_compact_closed_v2", path], text=True)


def machine_words(text):
    words = re.findall(r"(?m)^[ \t]*([0-9a-f]+):[ \t]+([0-9a-f]{8})[ \t]+", text)
    anchor = int(words[0][0], 16)
    return anchor, {int(pc, 16) - anchor: word for pc, word in words}


def admission(d, base):
    # The four reads of the cached range count and clipped key follow
    # the fixed limit. The invalid-count sentinel is compared immediately.
    expected = ("#0x60]", "#0x68]", "#0x70]", "#0x78]")
    [ready] = [
        a - 16 for a, (op, args) in d.items()
        if op == "mov" and "#-0x1" in args
        and all(d.get(a - 16 + i*4, ("",""))[0] == "ldur"
                and d[a-16+i*4][1].endswith(offset)
                for i, offset in enumerate(expected))
    ]
    chains, groups = [], []
    end = ready
    while True:
        predecessors = [pc for pc in range(end - 40, end, 4)
                        if d.get(pc, ("",""))[0] == "b.lo"
                        and int(d[pc][1].split()[0],16)-base == end]
        if not predecessors:
            break
        [branch] = predecessors
        assert d[branch-4][0] == "cmp"
        index = d[branch-4][1].split(",")[0]
        beginning = branch-8
        if d[beginning][0] == "ldr":
            beginning -= 4
        assert d[beginning][0] == "mov" and "#0x0" in d[beginning][1]
        groups.append(index)
        chains[:0] = list(range(beginning, branch+4, 4))
        end = beginning
    assert len(set(groups)) == 1
    return ready, chains, len(groups)


def scope(side, role, case, folder):
    if role == "A":
        source = Path(side + "-qualified", case, "original/entry.o")
    else:
        source = Path(side + "-probe-objects", case, "entry.o")
    asm = disassemble(source)
    (folder/(role+".asm")).write_text(asm)
    d = decode(asm)
    base, words = machine_words(asm)
    ready, visited, count = admission(d, base)
    [(head, back, ops)] = [(a,c,h) for a,c,h in loops(d)
        if 20 <= (c-a)//4+1 <= 55 and h["fdiv.2d"] == 1 and h["uzp1.2d"] == 0]
    body = range(head, back+4, 4)
    assert len(body)==34 and all("[sp" not in d[pc][1] for pc in body)
    info = dict(ready=ready, fixed_checks=count, admission_instructions=len(visited),
        admission_stack_loads=sum(d[pc][0]=="ldr" for pc in visited),
        admission=[(pc,words[pc],*d[pc]) for pc in visited],
        head=head, backedge=back, arithmetic=ops, size=len(body),
        object_sha256=digest(source), neighbor_bytes=24)
    if timed:
        plan = read(Path(candidate+"-matched/plan.json"))
        _, size = case.split("/")
        placements = read(Path(candidate+"-placement-"+size, "plan.json"))
        actors={lane+"/primary":plan["actors"][lane][case][role] for lane in ("entry","whole")}
        actors.update({lane: pair[role] for lane, pair in placements["actors"].items()})
        receipts = {}
        for label, actor in actors.items():
            binary = Path(actor["path"],actor["binary"])
            both, linked = machine_words(disassemble(binary))
            assert both == actor["entry_address"]
            assert digest(binary) == actor["binary_sha256"]
            assert digest(binary.parent/"entry.o") == info["object_sha256"]
            assert all(words[pc] == linked[pc] for pc in [*visited,*body])
            receipts[label] = dict(entry=both, body=both+head)
        info["linked"] = receipts
    return info


changes = read(Path(candidate+"-probe-objects/results.json"))
assert len(changes) == 30
changed = {case for case,row in changes.items() if row["changed"]}
assert changed == {"md-grid/"+s for s in ("small","stock","large")}
report = {}
for case in sorted(changed):
    folder = Path(candidate+"-proof",case)
    folder.mkdir(parents=True,exist_ok=True)
    before, after = (scope(stem,role,case,folder) for stem,role in [(baseline,"A"),(candidate,"B")])
    assert before["fixed_checks"] == 3 and after["fixed_checks"] == 1
    assert before["arithmetic"] == after["arithmetic"]
    if timed:
        assert {k:v["entry"] for k,v in before["linked"].items()} == {k:v["entry"] for k,v in after["linked"].items()}
    report[case] = dict(before=before, after=after)
    print(case,"checks",before["fixed_checks"],"→",after["fixed_checks"],
          "instructions",before["admission_instructions"],"→",after["admission_instructions"],
          "stack loads",before["admission_stack_loads"],"→",after["admission_stack_loads"],flush=True)
write(Path(candidate+"-proof/results.json"), report)
