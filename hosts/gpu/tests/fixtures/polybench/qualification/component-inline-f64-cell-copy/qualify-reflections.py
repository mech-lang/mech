"""Compare the original and decoded private recurrence at every reachable cutoff."""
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

def samples(inputs,ports,system):
    for label,cutoff,variant in [*(("prefix-"+str(k),k,"finite") for k in range(41)),
                                 ("signed-zero",8,"signed-zero"),("nan",9,"nan"),
                                 ("infinity",10,"infinity"),("out-of-span",41,"finite"),
                                 ("shared-borrow",8,"shared"),("owned-seed",20,"owned"),("retry",40,"finite")]:
        if variant == "owned" and not system:
            continue
        row=[label]
        shared_array = None
        for ordinal,(name,_,scalar) in enumerate(ports):
            if scalar:
                assert name=="n"
                row.append(f"{cutoff:x}")
            else:
                assert name in ("r","y")
                data=[bits(float(value)) for value in inputs[name]["values"]]
                if variant=="signed-zero":
                    data=[bits(0.0 if at%2 else -0.0) for at in range(len(data))]
                elif name=="r" and variant in ("nan","infinity"):
                    data[3]="7ff800000000001d" if variant=="nan" else "7ff0000000000000"
                if variant == "shared" and shared_array is not None:
                    row.extend(["40", "1", str(shared_array)])
                else:
                    kind = "owned" if variant == "owned" and name == "y" else "new"
                    row.extend(["40", "1", kind, *data])
                    shared_array = ordinal
        yield " ".join(row)

def qualify(driver,dest,base):
    src=FIXTURE/"durbin.mec"
    case=next(row for row in read(FIXTURE/"cases.json")["cases"] if row["name"]=="durbin")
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
        runs={}
        for policy,flags in POLICIES.items():
            cases = list(samples(case["inputs"],ports, policy=="system"))
            packets="\n".join(cases)+"\n"
            worker=subprocess.run([directory/"worker",*flags],input=packets,text=True,
                                  env=ENV,capture_output=True,check=True)
            output=directory/(policy+".stdout")
            output.write_text(worker.stdout)
            (directory/(policy+".stderr")).write_text(worker.stderr)
            if base:
                prior=(base/form/output.name).read_text()
                assert prior==worker.stdout,(form,policy,
                    [(a,b) for a,b in zip(prior.splitlines(),worker.stdout.splitlines()) if a!=b][:6])
            statuses=[line for line in worker.stdout.splitlines() if line.startswith("status ")]
            assert len(statuses)==len(cases)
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
