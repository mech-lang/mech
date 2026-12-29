"""Locate a complete-call slowdown using the same numerical objects and entry placement."""
import json
from pathlib import Path
from random import Random
import shutil
from statistics import median
import subprocess
import sys

from audit_shared_sparse_tails import disassemble, leaf
from check_sparse_placement import PAGE, worker
from recover_workers import digest, expected, outputs, read, write

CASE = "ellpack/stock"
STAGES = ("binding", "native", "cleanup", "total")
START = "    let status = unsafe {\n        active_entry(\n            (&mut heap as *mut Heap"
STOP = '        println!("sample {:.17e}", (compute + clock.elapsed()).as_secs_f64());'


def prepare(stem, actor, role, out, fixture):
    before = Path(actor["path"], actor["binary"])
    source = Path(stem + "-qualified", CASE, "original")
    assert digest(before) == actor["binary_sha256"]
    assert digest(before.with_name("entry.o")) == digest(source / "entry.o")
    template = out / role / "source"
    template.mkdir(parents=True)
    for name in ("entry.o", "whole.rs", "whole-link.json", "packets.rs"):
        shutil.copyfile(source / name, template / name)
    shutil.copytree(source / "compact_runtime", template / "compact_runtime")
    file = template / "whole.rs"
    body = file.read_text()
    assert body.count(START) == body.count(STOP) == 1
    body = body.replace(START, "    let binding = start.map(|clock| clock.elapsed()).unwrap_or_default();\n" + START)
    body = body.replace(STOP, '''        let cleanup = clock.elapsed();
        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
        println!("stages {} {} {}", binding.as_nanos(), (compute - binding).as_nanos(), cleanup.as_nanos());''')
    file.write_text(body)
    requested = actor["entry_address"] % PAGE or PAGE
    instrumented = worker(template, role, "whole", requested, out / role / "instrumented",
                          fixture, digest(source / "entry.o"))
    after = Path(instrumented["path"], instrumented["binary"])
    natural_leaf, natural_words = leaf(disassemble(before))
    staged_leaf, staged_words = leaf(disassemble(after))
    assert natural_words == staged_words
    assert instrumented["output_sha256"] == actor["output_sha256"]
    return {**instrumented, "primary_leaf": natural_leaf, "instrumented_leaf": staged_leaf,
            "primary_entry_address": actor["entry_address"]}


def sample(actor, fixture):
    run = subprocess.run(["./" + actor["binary"], "sample"], cwd=actor["path"], text=True,
                         capture_output=True, check=True, timeout=180)
    rows = run.stdout.splitlines()
    [line] = [item for item in rows if item.startswith("stages ")]
    observed, timed = outputs([item for item in rows if item != line], fixture, timed=True)
    assert observed == actor["output_sha256"]
    parts = tuple(map(int, line.split()[1:]))
    assert len(parts) == 3 and parts[1] > 0 and abs(sum(parts) - timed) < 1e-4
    return dict(zip(STAGES, (*parts, sum(parts)), strict=True))


def measures(samples, draws):
    result = {}
    for stage in STAGES:
        a, b = [[row[role][stage] for row in samples] for role in "AB"]
        before, after = median(a), median(b)
        if before == 0 or after == 0:
            continue
        paired = sorted(median(a[i] for i in idx) / median(b[i] for i in idx) for idx in draws
                        if median(b[i] for i in idx) > 0)
        result[stage] = dict(speedup=before / after, ci95=[paired[250], paired[9749]])
    cost = sum(median(row["A"][stage] for row in samples) for stage in STAGES[:3])
    for stage in STAGES[:3]:
        a, b = (median(row[role][stage] for row in samples) for role in "AB")
        result.setdefault(stage, {})["difference_vs_parent_total"] = (b - a) / cost
    return result


def run(parent, candidate, comparison, out):
    comparison = Path(comparison)
    out = Path(out)
    fixture = expected(CASE)
    timed = read(comparison / "plan.json")["actors"]["whole"][CASE]
    assert timed["A"]["entry_address"] == timed["B"]["entry_address"]
    actors = {role: prepare(stem, timed[role], role, out, fixture)
              for role, stem in zip("AB", (parent, candidate), strict=True)}
    assert actors["A"]["entry_address"] == actors["B"]["entry_address"]
    assert actors["A"]["instrumented_leaf"] == actors["B"]["instrumented_leaf"]
    rng = Random(13_914)
    orders = ["AB", "BA"] * 24
    rng.shuffle(orders)
    plan = out / "plan.json"
    write(plan, dict(case=CASE, primary_sha=digest(comparison / "results.json"), actors=actors, orders=orders))
    samples = []
    raw = out / "observations.jsonl"
    with raw.open("x") as log:
        for block, order in enumerate(orders):
            row = {role: sample(actors[role], fixture) for role in order}
            samples.append(row)
            print(json.dumps(dict(block=block, order=order, stages=row)), file=log, flush=True)
    draws = [rng.choices(range(48), k=48) for _ in range(10_000)]
    result = measures(samples, draws)
    write(out / "results.json", dict(stages=result, plan_sha=digest(plan), observations_sha=digest(raw)))
    print(result, flush=True)


if __name__ == "__main__":
    run(*sys.argv[1:])
