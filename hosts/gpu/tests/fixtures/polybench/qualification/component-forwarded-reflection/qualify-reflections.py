"""Compare the original and decoded private recurrence at every reachable cutoff."""
from common import *
import argparse
import os
import shutil
import struct

ENV={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
POLICIES={"system":[],"bounded":["8192","16"],"denied":["0","0"]}

def bits(value):
    return struct.pack(">d",value).hex()

def samples(inputs,ports):
    length=inputs['n']['u64']
    for label,cutoff,variant in [*(("prefix-"+str(k),k,"finite") for k in range(length+1)),
                                 ("signed-zero",min(length,8),"signed-zero"),("nan",min(length,9),"nan"),
                                 ("infinity",min(length,10),"infinity"),("late-nan",length,"late-nan"),("late-infinity",length,"late-infinity"),("out-of-span",length+1,"finite"),
                                 ("retry",length,"finite")]:
        row=[label]
        for name,_,scalar in ports:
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
                if name == "r" and variant in ("late-nan", "late-infinity"):
                    data[min(11, len(data) - 1)] = "7ff000000000002a" if variant == "late-nan" else "fff0000000000000"
                row.extend([str(x) for x in inputs[name]["shape"]]+["new",*data])
        yield " ".join(row)

def qualify(driver,dest,base,src=None,source_inputs=None):
    src=src or FIXTURE/"durbin.mec"
    original=next(row for row in read(FIXTURE/"cases.json")["cases"] if row["name"]=="durbin")
    case_inputs=source_inputs or original["inputs"]
    dest.mkdir(parents=True)
    inputs=dest/"inputs.json"
    write(inputs,case_inputs)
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
            subprocess.run(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                           "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=directory,env=ENV,
                           stdout=log,stderr=log,check=True)
        packets="\n".join(samples(case_inputs,ports))+"\n"
        runs={}
        for policy,flags in POLICIES.items():
            worker=subprocess.run([directory/"worker",*flags],input=packets,text=True,
                                  env=ENV,capture_output=True,check=True)
            output=directory/(policy+".stdout")
            output.write_text(worker.stdout)
            (directory/(policy+".stderr")).write_text(worker.stderr)
            if base:
                assert (base/form/"layout.rs").read_bytes() == (directory/"layout.rs").read_bytes()
                prior = subprocess.run([base/form/"worker", *flags], input=packets, text=True,
                                       env=ENV, capture_output=True, check=True).stdout
                assert prior==worker.stdout,(form,policy,
                    [(a,b) for a,b in zip(prior.splitlines(),worker.stdout.splitlines()) if a!=b][:6])
            statuses=[line for line in worker.stdout.splitlines() if line.startswith("status ")]
            assert len(statuses)==case_inputs["n"]["u64"]+8
            if policy=="system":
                assert next(row for row in statuses if row.startswith("status retry ")).endswith("0 0")
            runs[policy]={"calls":len(statuses),"sha256":sha(output)}
        report[form]={"object_sha256":sha(obj),"results":runs,"phase_plans":meta.get("numeric_phases",[])}
        print(form,runs,flush=True)
    write(dest/"receipt.json",report)

if __name__ == "__main__":
    p=argparse.ArgumentParser()
    p.add_argument("driver",type=Path)
    p.add_argument("out",type=Path)
    p.add_argument("--baseline",type=Path)
    args=p.parse_args()
    qualify(args.driver.resolve(),args.out.resolve(),args.baseline.resolve() if args.baseline else None)
