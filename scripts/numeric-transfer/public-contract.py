#!/usr/bin/env python3
"""Exercise the documented build and invocation without the suite driver."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile


def expect(cmd, root, success=True):
    task = subprocess.run(cmd,cwd=root,capture_output=True,text=True,timeout=180)
    if (task.returncode == 0) != success:
        raise ValueError((cmd,task.stdout[-200:],task.stderr[-500:]))
    return task.stdout


def exercise(cli, root):
    expression = "a := A<[f64]>\na' ** (a ** x<[f64]>)\n"
    source = root/"project.mec"
    typed = root/"typed.mec"
    source.write_text(expression)
    typed.write_text(expression.replace("A<[f64]>","A<[f64]:2,3>").replace("x<[f64]>","x<[f64]:3,1>"))
    config = root/"project.mcfg"
    payload = root/"values.txt"
    values = "A 2 3 1 2 3 4 5 6\nx 3 1 1 0 0\n"
    app = root/"project"
    build = ["build","--backend","compact","--profile","release","--out",app]
    for path,flags in [(source,["--config",config]),(typed,["--no-config"])]:
        config.write_text("config := {build: {matrix-shapes: {A: [2 3]\nx: [3 1]}}}\n")
        expect([cli,*flags,*build,path],root)
        payload.write_text(values)
        if expect([app,payload],root).split() != ["3","1","17","22","27"]:
            raise ValueError("wrong result")
        for bad in (values+"x 3 1 1 2 3\n",values+"y 6\n",values.replace("2 3 1","3 2 1"),
                    values.splitlines()[0],values.rstrip()+" 1",values.rstrip()[:-1]):
            payload.write_text(bad)
            expect([app,payload],root,False)
        app.unlink()
    bytecode = root/"project.mecb"
    expect([cli,"--no-config","build","--emit","bytecode","--out",bytecode,source],root)
    expect([cli,"--config",config,*build,bytecode],root)
    payload.write_text(values)
    if expect([app,payload],root).split() != ["3","1","17","22","27"]:
        raise ValueError("wrong decoded result")
    app.unlink()
    expect([cli,"--no-config",*build,source],root,False)
    for rows in (0,3):
        config.write_text(f"config := {{build: {{matrix-shapes: {{A: [{rows} 3]}}}}}}\n")
        expect([cli,"--config",config,*build,typed],root,False)
    limits = root/"limits.json"
    for field in ("max_nodes","max_inputs","max_outputs","max_code_bytes","max_stack_bytes"):
        budget = dict(max_nodes=4096,max_inputs=4096,max_outputs=4096,
                      max_definition_table_bytes=134217728,max_code_bytes=16777216,
                      max_stack_bytes=65536)
        budget[field] = 0
        limits.write_text(json.dumps(budget))
        test = subprocess.run([cli,"--no-config",*build,"--native-compile-limits",limits,typed],
                              cwd=root,capture_output=True,text=True,timeout=180)
        if test.returncode==0 or "Limit" not in test.stderr:
            raise ValueError((field,test.stderr[-450:]))
    if app.exists():
        raise ValueError("a failed build published an application")
    print("two source builds, one bytecode build, 12 malformed packets, three rejected builds and five resource-limit checks passed")


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--cli",type=Path,required=True)
    args=parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        exercise(args.cli.resolve(),Path(folder))
