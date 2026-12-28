"""Compare cache preparation and exact product bodies in one linked layout."""
from hashlib import sha256
import json
import os
from pathlib import Path
from random import Random
import runpy
import shutil
from statistics import median
import subprocess
import sys

here = Path(__file__).resolve().parent
root = here.parent
quartet = root / "quartet-dense-right-product"
wide = root / "wide-dense-right-product"
sys.path.insert(0, str(quartet))
layout = runpy.run_path(quartet / "crossover.py")
env = {key: val for key, val in os.environ.items() if not key.startswith(("MECH_", "DYLD_", "LD_"))}
out = here / "cache-control"
out.mkdir()
base, candidate = (layout["bodies"]()[role] for role in "AB")
two_root = wide / "qualified/entry/3mm/original"
two_cert = json.loads((wide / "same-address/bodies.json").read_text())["B"]
two = layout["extract"](two_root / "entry.o", two_cert["bytes"], "B")
assert sha256(two).hexdigest() == two_cert["sha256"]
bodies = {"selected": base, "two-rows": two, "four-rows": candidate}

src = quartet / "qualified/entry/3mm/original"
witness = json.loads((src.parents[1] / "qualification.json").read_text())
link = witness["cases"]["3mm"]["original"]["link"]
assert link[-2:] == ["-o", "worker"]
for filename in ("main.rs", "packets.rs", "entry.o"):
    shutil.copyfile(src / filename, out / filename)
shutil.copytree(src / "compact_runtime", out / "compact_runtime")
path = out / "main.rs"
code = path.read_text()

def replace_once(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)

code = replace_once(code, "bindings: &Bindings, timed: bool, expected:",
                    "bindings: &Bindings, timed: bool, sweep: bool, expected:")
code = replace_once(code, "    if timed {\n        flush_cache();",
                    "    if timed && sweep {\n        flush_cache();")
code = replace_once(code, '    let measure = std::env::args().nth(1).as_deref() == Some("sample");',
                    '''    let mode = std::env::args().nth(1);
    let measure = matches!(mode.as_deref(), Some("sample" | "sample-unswept"));
    let sweep = mode.as_deref() != Some("sample-unswept");''')
code = replace_once(code, "invoke(label, &mut heap, &bindings, timed, EXPECTED);",
                    "invoke(label, &mut heap, &bindings, timed, sweep, EXPECTED);")
path.write_text(code)
source = (out / "entry.o").read_bytes()
assert source.count(candidate) == 1

workers = {}
expected_text = None
text_range = None
for role in ("four-rows","selected","two-rows"):
    body = bodies[role]
    material = body + candidate[len(body):]
    assert len(material) == len(candidate)
    (out / "entry.o").write_bytes(source.replace(candidate, material, 1))
    process = subprocess.run(link, cwd=out, capture_output=True, env=env, check=True)
    (out / f"{role}.link.log").write_bytes(process.stdout + process.stderr)
    actor = out / role
    (out / "worker").rename(actor)
    subprocess.run(["codesign", "--verify", actor], check=True, capture_output=True)
    start, text = layout["text_section"](actor.read_bytes())
    address = layout["symbol"](actor, "B")
    at = address - start
    if expected_text is None:
        assert text[at:at+len(candidate)] == candidate
        expected_text = text
        text_range = (start, address)
    assert (start, address) == text_range
    assert text == expected_text[:at] + material + expected_text[at+len(candidate):]
    workers[role] = {"path": str(actor), "sha256": sha256(actor.read_bytes()).hexdigest(),
                     "body_sha256": sha256(body).hexdigest(), "code_start": hex(address), "bytes": len(body)}

rng = Random("matched 3mm cache preparation v1")
labels = [(role, condition) for role in bodies for condition in ("swept", "unswept")]
schedule = []
for epoch in range(4):
    cohort = [labels[i:] + labels[:i] for i in range(len(labels))]
    if epoch % 2:
        cohort = [list(reversed(row)) for row in cohort]
    rng.shuffle(cohort)
    schedule.extend(cohort)
(out / "actors.json").write_text(json.dumps({"workers": workers, "schedule": schedule}, indent=2) + "\n")
rows = []
previous_output = None
with (out / "observations.jsonl").open("w") as transcript:
    for block, order in enumerate(schedule):
        row = {}
        for role, condition in order:
            actor = workers[role]["path"]
            mode = "sample" if condition == "swept" else "sample-unswept"
            elapsed, visible = layout["sample"]([actor,mode], False)
            if previous_output is None:
                previous_output = visible
            assert visible == previous_output, (role, condition, block)
            row[f"{role}/{condition}"] = elapsed
        rows.append(row)
        print(json.dumps({"block": block, "actor_order": order, "seconds": row}), file=transcript, flush=True)
(out / "checked-output.txt").write_text("\n".join(previous_output) + "\n")

def compare(before, now):
    a = median(row[before] for row in rows)
    b = median(row[now] for row in rows)
    draws = []
    for _ in range(20000):
        picked = [rows[at+rng.randrange(6)] for at in range(0,24,6) for _ in range(6)]
        draws.append(100*(median(r[before] for r in picked)/median(r[now] for r in picked)-1))
    draws.sort()
    return {"runtime_ratio": b/a, "speedup_percent": 100*(a/b-1),
            "speedup_interval95_percent": [draws[499],draws[19499]]}

report = {
    mode: {actor: compare(f"selected/{mode}",f"{actor}/{mode}") for actor in ("two-rows","four-rows")}
    for mode in ("swept","unswept")
}
report["cache_sweep"] = {actor: compare(f"{actor}/unswept",f"{actor}/swept") for actor in bodies}
(out / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report, indent=2), flush=True)
