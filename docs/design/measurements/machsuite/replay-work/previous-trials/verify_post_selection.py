from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import json
import subprocess

ROOT = Path(__file__).resolve().parent
PREVIOUS = Path("./scratch/loop-opt")
POLY_DATA = Path("./scratch/polybench-inlined-placement/all-entry")
POLY_SOURCE = Path("./mech/hosts/gpu/tests/fixtures/polybench")

def read(path):
    return json.loads(path.read_bytes())

def emit(task, driver, out):
    group, name, form, source, inputs, expected = task
    work = out/group/name/form
    work.mkdir(parents=True)
    option = "emit-compact-decoded" if form == "decoded" else "emit-compact"
    cp = subprocess.run(
        [str(driver), str(source), str(inputs), "0", f"{option}=entry.o"],
        cwd=work, capture_output=True, timeout=180,
    )
    (work/"emit.stderr").write_bytes(cp.stderr)
    cp.check_returncode()
    actual = sha256((work/"entry.o").read_bytes()).hexdigest()
    result = dict(base=expected, emitted=actual, identical=expected==actual)
    return f"{group}/{name}/{form}", result

def cases(holdout_baseline):
    for row in read(holdout_baseline/"qualification-holdout.json").values():
        name = row["case"]
        path = PREVIOUS/"qualified"/name
        for form in ("original", "decoded"):
            yield "holdout", name, form, path/"main.mec", path/"typed-inputs.json", row["proof"][form]["object_sha256"]
    for name, row in read(PREVIOUS/"compiler-object-verification.json").items():
        group, name, form = name.split("/")
        if group == "polybench":
            yield group, name, form, POLY_SOURCE/(name+".mec"), POLY_DATA/name/form/"inputs.json", row["emitted"]

if __name__ == "__main__":
    parser = ArgumentParser()
    parser.add_argument("--driver",type=Path,required=True)
    parser.add_argument("--selection",type=Path,required=True)
    parser.add_argument("--out",type=Path,required=True)
    parser.add_argument("--holdout-baseline",type=Path,default=PREVIOUS)
    args = parser.parse_args()
    args.out.mkdir()
    selection = read(args.selection)
    with ThreadPoolExecutor(max_workers=3) as pool:
        results = dict(pool.map(lambda case: emit(case,args.driver.resolve(),args.out),cases(args.holdout_baseline)))
    (args.out/"results.json").write_text(json.dumps(dict(
        candidate=selection["candidate"], baseline=selection["baseline"], objects=results,
    ),indent=2)+"\n")
    for group in ("holdout", "polybench"):
        results_for_group = {k:v for k,v in results.items() if k.startswith(group+"/")}
        changed = [k for k,v in results_for_group.items() if not v["identical"]]
        print(group, len(results_for_group), "objects", len(changed), "changed", changed, flush=True)
