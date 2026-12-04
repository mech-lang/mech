"""Compare the original and decoded streamed products over variable input geometry and floating-point edge cases."""
from common import *
import argparse
import os
import runpy
import shutil
import struct

runtime_link = runpy.run_path(str(TOOLS / "qualify-polybench-compact-call.py"))["compact_runtime_link"]
ENV={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
POLICIES={"system":[],"bounded":["8192","16"],"denied":["0","0"]}

def bits(value):
    return struct.pack(">d",value).hex()

def samples(inputs,ports):
    fixtures=[(f"shape-{rows}-{columns}",rows,columns,1,"ordinary")
              for rows in (0,1,2,3,4,5,6,7,8,9,10,11,12,17)
              for columns in (0,1,2,3,7,8,9,16,17,42)]
    fixtures += [
        ("signed-zero",7,9,1,"signed-zero"), ("subnormal",5,17,1,"subnormal"),
        ("nan-payloads",6,9,1,"nan-payloads"), ("infinity",5,9,1,"infinity"),
        ("strong-cancellation",7,9,1,"strong-cancellation"),
        ("multi-column-buffered",5,9,3,"ordinary"),
        ("inline-limit",3,128,1,"ordinary"), ("over-inline-limit",3,129,1,"ordinary"),
        ("aliased-inputs",1,1,1,"aliased-inputs"),
        ("invalid-geometry",4,9,1,"invalid-geometry"),
        ("bad-packet-0",6,9,1,"ordinary"),
        ("retry",38,42,1,"retry"),
    ]
    for label, rows, cols, vector_cols, variant in fixtures:
        row=[label]
        for name, _, scalar in ports:
            assert not scalar
            axis=rows if name=="A" else cols + (variant=="invalid-geometry")
            columns=cols if name=="A" else vector_cols
            if variant=="aliased-inputs" and name=="x":
                assert ports[0][0]=="A"
                row.extend([str(axis),str(columns),"0"])
                continue
            length=axis*columns
            values=[bits(((i*11+2) % 17-8)/4) for i in range(length)]
            if variant=="signed-zero":
                values=[bits(-0.0 if i%3 else 0.0) for i in range(length)]
            elif variant=="subnormal" and name=="A":
                values=["8000000000000001" if i%2 else "0000000000000001" for i in range(length)]
            elif variant=="nan-payloads":
                values[:3]=["7ff80000000000ae","7ff80000000000bf","7ff00000000000cd"]
            elif variant=="infinity":
                values[:3]=[bits(float("inf")),bits(float("-inf")),bits(0.0)]
            elif variant=="strong-cancellation":
                values=[bits((1e12,1.0,-1e12,-1.0)[i%4]) for i in range(length)]
            elif variant=="retry":
                values=[bits(float(x)) for x in inputs[name]["values"]]
            row.extend([str(axis),str(columns),"new",*values])
        yield " ".join(row)

def qualify(driver,dest,base):
    src=FIXTURE/"atax.mec"
    case=next(row for row in read(FIXTURE/"cases.json")["cases"] if row["name"]=="atax")
    dest.mkdir(parents=True)
    inputs=dest/"inputs.json"
    write(inputs,case["inputs"])
    report={}
    for form in ("original","decoded"):
        directory=dest/form
        directory.mkdir()
        obj=directory/"entry.o"
        mode="emit-compact" if form=="original" else "emit-compact-decoded"
        with (directory/"emit.log").open("wb") as log:
            subprocess.run([driver,src,inputs,"0",f"{mode}={obj}"],cwd=REPO,env=ENV,
                           stdout=log,stderr=log,check=True)
        meta=read(obj.with_suffix(".metadata.json"))
        ports=[(bytes.fromhex(p["name"].rsplit("-",1)[1]).decode(),
                p["input_offset"],p["type"]["words"]==1) for p in meta["inputs"]]
        spec=", ".join(f"({at}, {str(is_scalar).lower()})" for _,at,is_scalar in ports)
        (directory/"layout.rs").write_text(
            f"const INPUT_WORDS: usize = {meta['input_words']};\n"
            f"const OUTPUT_WORDS: usize = {meta['output_words']};\n"
            f"const INPUTS: [(usize, bool); {len(ports)}] = [{spec}];\n")
        shutil.copyfile(HERE/"inputs-host.rs",directory/"main.rs")
        shutil.copytree(RUNTIME,directory/"compact_runtime")
        with (directory/"link.log").open("wb") as log:
            link = runtime_link(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                                 "-C","link-arg=entry.o","main.rs","-o","worker"],obj)
            subprocess.run(link,cwd=directory,env=ENV,
                           stdout=log,stderr=log,check=True)
        packets="\n".join(samples(case["inputs"],ports))+"\n"
        runs={}
        for policy,flags in POLICIES.items():
            worker=subprocess.run([directory/"worker",*flags],input=packets,text=True,
                                  env=ENV,capture_output=True)
            if worker.returncode:
                (directory/(policy+".stdout")).write_text(worker.stdout)
                (directory/(policy+".stderr")).write_text(worker.stderr)
                worker.check_returncode()
            output=directory/(policy+".stdout")
            output.write_text(worker.stdout)
            (directory/(policy+".stderr")).write_text(worker.stderr)
            if base:
                prior=(base/form/output.name).read_text()
                assert prior==worker.stdout,(form,policy,
                    [(a,b) for a,b in zip(prior.splitlines(),worker.stdout.splitlines()) if a!=b][:6])
            statuses=[line for line in worker.stdout.splitlines() if line.startswith("status ")]
            assert len(statuses)==len(packets.splitlines())
            if policy=="system":
                assert next(row for row in statuses if row.startswith("status retry ")).endswith("0 0")
            runs[policy]={"calls":len(statuses),"sha256":sha(output)}
        report[form]={"object_sha256":sha(obj),"results":runs,"phase_plans":meta.get("numeric_phases",[])}
        print(form,runs,flush=True)
    write(dest/"receipt.json",report)

p=argparse.ArgumentParser()
p.add_argument("driver",type=Path)
p.add_argument("out",type=Path)
p.add_argument("--baseline",type=Path)
args=p.parse_args()
qualify(args.driver.resolve(),args.out.resolve(),args.baseline.resolve() if args.baseline else None)
