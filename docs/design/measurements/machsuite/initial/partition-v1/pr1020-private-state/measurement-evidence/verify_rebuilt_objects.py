from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from hashlib import sha256
import json
import subprocess
import sys

ROOT=Path(__file__).resolve().parent
POLY=Path("./scratch/libm/polybench-objects")
DATA=Path("./scratch/polybench-inlined-placement/all-entry")
SOURCES=Path("./mech")/"hosts/gpu/tests/fixtures/polybench"

def emit(item):
    suite, name, source, inputs, form, expected = item
    work=ROOT/"verify"/suite/name/form
    work.mkdir(parents=True,exist_ok=True)
    option="emit-compact-decoded" if form=="decoded" else "emit-compact"
    command=[str(ROOT/"candidate-driver"),str(source),str(inputs),"0",f"{option}=entry.o"]
    result=subprocess.run(command,cwd=work,capture_output=True,text=True,timeout=180)
    (work/"emit.stderr").write_text(result.stderr)
    result.check_returncode()
    actual=sha256((work/"entry.o").read_bytes()).hexdigest()
    print(suite,name,form,"identical" if actual == expected else "changed",flush=True)
    return f"{suite}/{name}/{form}", {"base":expected, "emitted":actual, "identical":actual==expected}

def tasks():
    qual=json.loads((ROOT/"qualification-optimization.json").read_bytes())
    for record in qual.values():
        name=record["case"]
        folder=ROOT/"qualified"/name
        for form in ("original","decoded"):
            yield "machsuite",name,folder/"main.mec",folder/"typed-inputs.json",form,record["proof"][form]["object_sha256"]
    poly=json.loads((POLY/"results.json").read_bytes())
    for name, record in poly.items():
        for form, state in record.items():
            yield "polybench",name,SOURCES/(name+".mec"),DATA/name/form/"inputs.json",form,state["candidate"]

if __name__=="__main__":
    with ThreadPoolExecutor(max_workers=3) as pool:
        results=dict(pool.map(emit,tasks()))
    (ROOT/"compiler-object-verification.json").write_text(json.dumps(results,indent=2)+"\n")
    changed=[name for name, record in results.items() if not record["identical"]]
    print("changed", changed, flush=True)
    assert all(name.startswith("polybench/") for name in changed)
