"""Measure setup, native entry and teardown shares in qualified Backprop calls."""
from collections import defaultdict
import json
from pathlib import Path
from random import Random
import shutil
from statistics import median
import subprocess
import sys

from check_sparse_placement import PAGE, entry_address, worker
from recover_workers import digest, expected, outputs, read, write
from time_recovered_matrix import sample

stem, out_name = sys.argv[1:]
out = Path(out_name).resolve()
out.mkdir()
primary = Path(stem + "-matched")
plan = read(primary / "plan.json")
measured = read(primary / "results.json")
assert measured["plan_sha256"] == digest(primary / "plan.json")
assert measured["observation_sha256"] == digest(primary / "observations.jsonl")

cases = ["backprop/" + size for size in ("small", "stock", "large")]
fixtures, actors = {}, {}
for case in cases:
    fixtures[case] = expected(case)
    published = plan["actors"]["whole"][case]["B"]
    control = plan["actors"]["whole"][case]["C"]
    binary = Path(published["path"], published["binary"])
    assert digest(binary) == published["binary_sha256"]
    source = Path(stem + "-qualified", case, "original")
    origin = out / case / "source"
    origin.mkdir(parents=True)
    for name in ("entry.o", "packets.rs", "whole-link.json"):
        shutil.copyfile(source / name, origin / name)
    shutil.copytree(source / "compact_runtime", origin / "compact_runtime")
    text = (source / "whole.rs").read_text()
    at = '    let status = unsafe {\n        active_entry(\n            (&mut heap as *mut Heap'
    done = '        println!("sample {:.17e}", (compute + clock.elapsed()).as_secs_f64());'
    assert text.count(at) == text.count(done) == 1
    text = text.replace(at, '    let setup = start.map(|clock| clock.elapsed()).unwrap_or_default();\n' + at)
    text = text.replace(done, '''
        let reclaim = clock.elapsed();
        println!("sample {:.17e}", (compute + reclaim).as_secs_f64());
        println!("stages {} {} {}", setup.as_nanos(), (compute - setup).as_nanos(), reclaim.as_nanos());
''')
    (origin / "whole.rs").write_text(text)
    pad = entry_address(binary) % PAGE or PAGE
    marked = worker(origin, "A", "whole", pad, out / case / "placement",
                    fixtures[case], digest(origin / "entry.o"))
    assert marked["output_sha256"] == published["output_sha256"]
    assert marked["entry_address"] % PAGE == entry_address(binary) % PAGE
    marked["unmarked_entry_address"] = entry_address(binary)
    actors[case] = {"A": marked, "C": control}
    print(case, "verified instrumented call", hex(entry_address(binary)),
          "→", hex(marked["entry_address"]), flush=True)

rng = Random(167_127)
schedule = [rng.sample(cases, len(cases)) for _ in range(48)]
write(out / "plan.json", dict(published=measured["candidate"], actors=actors,
                              source_sha256=digest(primary / "results.json"), blocks=schedule))
series = defaultdict(list)
path = out / "observations.jsonl"
with path.open("x") as log:
    for block, order in enumerate(schedule):
        for case in order:
            pair = actors[case]
            def split():
                mark = pair["A"]
                proc = subprocess.run(["./" + mark["binary"], "sample"], cwd=mark["path"],
                                      capture_output=True, text=True, check=True, timeout=180)
                lines = proc.stdout.splitlines()
                [stage] = [line for line in lines if line.startswith("stages ")]
                result, nanoseconds = outputs([line for line in lines if line != stage],
                                             fixtures[case], timed=True)
                assert result == mark["output_sha256"]
                stages = tuple(map(int, stage.split()[1:]))
                assert len(stages) == 3 and min(stages) >= 0 and stages[1] > 0
                assert abs(nanoseconds - sum(stages)) < 1e-4
                return stages
            if block % 2 == 0:
                c = sample("C", pair["C"], "whole", fixtures[case])
                stages = split()
            else:
                stages = split()
                c = sample("C", pair["C"], "whole", fixtures[case])
            series[case].append((stages,c))
            print(json.dumps(dict(block=block, case=case, mech_stages_ns=stages, c_whole_ns=c)),
                  file=log, flush=True)
names = ("setup", "entry", "reclamation")
result = {}
for case, samples in series.items():
    assert len(samples) == 48
    shares = {name: median(stages[i] / sum(stages) for stages, _ in samples)
              for i, name in enumerate(names)}
    ratio = median(sum(stages) for stages, _ in samples) / median(c for _, c in samples)
    result[case] = dict(stage_shares=shares, diagnostic_whole_ratio=ratio)
    print(case, {key: round(v * 100, 3) for key,v in shares.items()}, f"{ratio:.3f}× C")
write(out / "results.json", dict(cases=result, plan_sha256=digest(out / "plan.json"),
                                  observations_sha256=digest(path)))
