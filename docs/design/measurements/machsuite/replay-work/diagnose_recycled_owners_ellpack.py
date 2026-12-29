"""Localize the retained ELLPACK complete-call loss with a fixed numerical leaf."""
from pathlib import Path
from random import Random
import json
import shutil
import sys

from align_macho_text import relink_source
from audit_shared_sparse_tails import disassemble, leaf
from check_sparse_placement import PAGE, worker
from diagnose_sparse_tail_stages import CASE, STAGES, START, STOP, measures, sample
from recover_workers import digest, expected, read, write

parent, stem = sys.argv[1:3]
root = Path(stem + "-ellpack-stages")
root.mkdir()
fixture = expected(CASE)
matched = Path(stem + "-aligned-regression-leaves")
reference = read(matched/"plan.json")["actors"]["whole/" + CASE]
target_words = leaf(disassemble(Path(reference["A"]["path"], reference["A"]["binary"])))[1]
actors = {}
target = None
for role, build in (("A", parent), ("B", stem)):
    source = Path(build + "-qualified", CASE, "original")
    supplied = root / role / "source"
    supplied.mkdir(parents=True)
    for file in ("entry.o", "whole.rs", "whole-link.json", "packets.rs", "entry.rs", "entry-link.json"):
        shutil.copyfile(source/file, supplied/file)
    shutil.copytree(source/"compact_runtime", supplied/"compact_runtime")
    status = supplied/"whole.rs"
    text = status.read_text()
    assert text.count(START) == text.count(STOP) == 1
    text = text.replace(START, '    let binding = start.map(|clock| clock.elapsed()).unwrap_or_default();\n' + START)
    text = text.replace(STOP, '''        let cleanup = clock.elapsed();
        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
        println!("stages {} {} {}", binding.as_nanos(), (compute - binding).as_nanos(), cleanup.as_nanos());''')
    status.write_text(text)
    sources, obj = relink_source(supplied, root/role/"adjusted")
    padding = PAGE//2
    for attempt in range(4):
        assert 0 < padding <= PAGE and padding % 4 == 0
        actor = worker(sources, role, "whole", padding, root/role/f"link-{attempt}", fixture, obj)
        address, words = leaf(disassemble(Path(actor["path"], actor["binary"])))
        assert words == target_words
        assert actor["output_sha256"] == reference[role]["output_sha256"]
        if target is None:
            target = address
        if address == target:
            actors[role] = {**actor, "leaf_address": address}
            break
        padding += target-address
    else:
        raise ValueError(f"could not match numerical leaf for {role}")
assert actors["A"]["leaf_address"] == actors["B"]["leaf_address"]
rng = Random(13_914)
orders = ["AB", "BA"] * 24
rng.shuffle(orders)
p = root/"plan.json"
write(p, dict(case=CASE, reference_sha=digest(matched/"results.json"), actors=actors, orders=orders))
samples = []
raw = root/"observations.jsonl"
with raw.open("x") as log:
    for n, order in enumerate(orders):
        row = {role:sample(actors[role], fixture) for role in order}
        samples.append(row)
        print(json.dumps(dict(block=n, order=order, stages=row)), file=log, flush=True)
estimate = measures(samples, [rng.choices(range(48), k=48) for _ in range(10_000)])
write(root/"results.json", dict(stages=estimate, plan_sha=digest(p), observations_sha=digest(raw)))
for key, row in estimate.items():
    print(key, row, flush=True)
