"""Locate the stock CRS effect inside instrumented complete calls at both placements."""
from collections import Counter
from itertools import permutations
from pathlib import Path
from random import Random
from statistics import median
import json
import re
import shutil
import subprocess
import sys

from audit_shared_right_lane_products import disassemble, machine_words
from audit_shared_sparse_tails import actors_check
from check_sparse_placement import worker
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, expected, outputs, read, write
from time_recovered_matrix import measures, sample


parent, trial = sys.argv[1:]
case = "spmv/stock"
fixture = expected(case)
original = read(Path(trial + "-placement-stock/plan.json"))
facts = read(Path(trial + "-proof/emitted.json"))[case]
proven = read(Path(trial + "-proof/timed.json"))["alternate"]
out = Path(trial + "-complete-stages-stock").resolve()
out.mkdir()
names = ("binding", "entry", "reclamation", "whole")
roles = {"A": parent, "B": trial}
folders = {}

for role, stem in roles.items():
    source = Path(stem + "-qualified", case, "original")
    folder = out / ("source-" + role)
    folder.mkdir()
    for name in ("entry.o", "packets.rs", "whole-link.json"):
        shutil.copyfile(source / name, folder / name)
    shutil.copytree(source / "compact_runtime", folder / "compact_runtime")
    code = (source / "whole.rs").read_text()
    begin = '    let status = unsafe {\n        active_entry(\n            (&mut heap as *mut Heap'
    end = '        println!("sample {:.17e}", (compute + clock.elapsed()).as_secs_f64());'
    assert code.count(begin) == code.count(end) == 1
    code = code.replace(begin, '    let binding = start.map(|clock| clock.elapsed()).unwrap_or_default();\n' + begin)
    code = code.replace(end, '''        let cleanup = clock.elapsed();
        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
        println!("stages {} {} {}", binding.as_nanos(), (compute - binding).as_nanos(), cleanup.as_nanos());''')
    (folder / "whole.rs").write_text(code)
    folders[role] = folder

actors = {}
layouts = {}
for offset in ("2e00", "2e80"):
    prior = original["actors"]["whole/" + offset]
    cohort = {"C": prior["C"]}
    assert digest(Path(prior["C"]["arguments"][0])) == prior["C"]["input_data_sha256"]
    for role, folder in folders.items():
        before = prior[role]
        after = worker(folder, role, "whole", int(offset, 16), out, fixture, before["object_sha256"])
        assert after["output_sha256"] == before["output_sha256"]
        cohort[role] = after
    layout = actors_check(cohort, facts)
    old_layout = proven[case + "/whole/" + offset]["layout"]
    assert layout["entry"] == old_layout["entry"]
    assert layout["leaves"]["A"]["leaf"] == layout["leaves"]["B"]["leaf"]
    assert layout["leaves"]["A"]["paired_prefix_guard"] == layout["leaves"]["B"]["paired_prefix_guard"]
    for role, folder in folders.items():
        binary = Path(cohort[role]["path"], cohort[role]["binary"])
        object_start, obj = machine_words(disassemble(folder / "entry.o"))
        address, root = machine_words(disassemble(binary))
        relocations = subprocess.check_output([OBJDUMP, "-r", folder / "entry.o"], text=True)
        types = {int(position, 16) - object_start: (kind, symbol)
                 for position, kind, symbol in re.findall(
                     r"(?m)^([0-9a-f]+)[ \t]+(ARM64_RELOC_\S+)[ \t]+(\S+)", relocations)}
        for position, word in obj.items():
            new = int(root[position], 16)
            old = int(word, 16)
            if new == old:
                continue
            kind, symbol = types[position]
            if kind == "ARM64_RELOC_BRANCH26":
                assert symbol == "_.Lfn6" and new >> 26 == old >> 26 == 0b100101
                immediate = (new & 0x3ffffff) << 2
                if immediate >= 1 << 27:
                    immediate -= 1 << 28
                assert address + position + immediate == int(layout["leaves"][role]["leaf"], 16)
            else:
                assert kind in ("ARM64_RELOC_GOT_LOAD_PAGE21", "ARM64_RELOC_GOT_LOAD_PAGEOFF12")
                assert new & 31 == old & 31
    actors[offset] = cohort
    layouts[offset] = layout
    print(offset, "placed and verified", layout["entry"], layout["leaves"]["A"]["leaf"], flush=True)


def components(role, actor):
    if role == "C":
        return {"whole": sample(role, actor, "whole", fixture)}
    process = subprocess.run(["./" + actor["binary"], "sample"], cwd=actor["path"],
                             capture_output=True, text=True, check=True, timeout=180)
    lines = process.stdout.splitlines()
    [stages] = [line for line in lines if line.startswith("stages ")]
    key, elapsed = outputs([line for line in lines if line != stages], fixture, timed=True)
    assert key == actor["output_sha256"]
    parts = tuple(map(int, stages.split()[1:]))
    assert len(parts) == 3 and min(parts) >= 0 and parts[1] > 0 and abs(sum(parts) - elapsed) < 1e-4
    return dict(zip(names, (*parts, sum(parts)), strict=True))


rng = Random(33_108_582)
orders = {offset: ["".join(order) for order in permutations("ABC")] * 8 for offset in actors}
for order in orders.values():
    rng.shuffle(order)
    assert set(Counter(order).values()) == {8}
schedule = [rng.sample(list(actors), k=len(actors)) for _ in range(48)]
write(out / "plan.json", dict(actors=actors, layouts=layouts, orders=orders, schedule=schedule,
                             original_plan_sha256=digest(Path(trial + "-placement-stock/plan.json"))))
rows = {offset: [] for offset in actors}
with (out / "observations.jsonl").open("x") as log:
    for block, offsets in enumerate(schedule):
        for offset in offsets:
            order = orders[offset][block]
            observation = {role: components(role, actors[offset][role]) for role in order}
            rows[offset].append(observation)
            print(json.dumps(dict(block=block, offset=offset, order=order, observations=observation)),
                  file=log, flush=True)

draws = [rng.choices(range(48), k=48) for _ in range(10_000)]
results = {}
for offset, items in rows.items():
    totals = [item["A"]["whole"] for item in items]
    ratios = measures([{role: row[role]["whole"] for role in "ABC"} for row in items], draws)
    phases = {}
    for name in names:
        a, b = ([row[role][name] for row in items] for role in "AB")
        changes = sorted((median(b[i] for i in draw) - median(a[i] for i in draw))
                         / median(totals[i] for i in draw) for draw in draws)
        phases[name] = dict(change=(median(b) - median(a)) / median(totals),
                            ci95=[changes[250], changes[9749]])
    results[offset] = dict(ratios=ratios, phases=phases)
    print(offset, results[offset], flush=True)
write(out / "results.json", dict(results=results, plan_sha256=digest(out / "plan.json"),
                                observations_sha256=digest(out / "observations.jsonl")))
