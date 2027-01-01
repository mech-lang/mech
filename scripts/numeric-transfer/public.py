#!/usr/bin/env python3
"""Compile untouched MINI sources through mech build and validate executable calls."""
import argparse
import json
import math
from pathlib import Path
import runpy
import subprocess

v = runpy.run_path(str(Path(__file__).with_name("generality.py")))
h, root, check = v["h"],v["root"],v["check"]


def files(case,folder,ports):
    config, data, shapes = folder/"input.mcfg",folder/"values.txt",[]
    values = []
    for name,val in case["inputs"].items():
        if name not in ports:
            continue
        if isinstance(val,dict) and "shape" in val:
            rows,cols = val["shape"]
            shapes.append(f"{name}: [{rows} {cols}]")
            values.append(f"{name} {rows} {cols} " + " ".join(map(str,val["values"])))
        else:
            values.append(f"{name} "+str(val["u64"] if isinstance(val,dict) else val))
    data.write_text("\n".join(values)+"\n")
    config.write_text("config := {build: {matrix-shapes: {\n" + "\n".join(shapes) + "\n}}}\n")
    return config,data


def execute(folder,mode,case,shapes,cache_bytes=32770*1024):
    call = subprocess.run([folder/"app",folder/"values.txt",mode,str(cache_bytes)],
                          cwd=folder,capture_output=True,text=True,timeout=180,env=h["ENV"])
    check(call.returncode == 0,call.stderr[-500:])
    rows = call.stdout.splitlines()
    check(len(rows) >= len(shapes),"missing outputs")
    actual = []
    for line,shape in zip(rows[-len(shapes):],shapes,strict=True):
        cells = line.split()
        check([int(x) for x in cells[:2]] == shape,"shape mismatch")
        check(len(cells)-2 == math.prod(shape),"missing cells")
        actual.extend(float(x) for x in cells[2:])
    check(len(actual)==len(case["expected"]) and all(math.isclose(a,b,abs_tol=1e-9,rel_tol=1e-10)
          for a,b in zip(actual,case["expected"])), "numerical mismatch")
    lane,seconds = call.stderr.splitlines()[-1].split()
    check(lane==mode and 0 < float(seconds) < math.inf, "timing protocol")
    return v["bits"](actual),float(seconds)


def prepare(args):
    fixture = root/h["FIXTURE"]
    reference = h["read"](args.reference/"objects.json")["cases"]
    args.out.mkdir(parents=True, exist_ok=True)
    records = {}
    for case in h["read"](fixture/"cases.json")["cases"]:
        name = case["name"]
        if args.case and name not in args.case:
            continue
        folder = args.out/name
        folder.mkdir(exist_ok=True)
        meta = records[name] = {}
        witness = reference[name]["enabled"]["original"]
        metadata = h["read"](args.reference/witness["worker"]/"entry.metadata.json")
        ports = [bytes.fromhex(item["name"].removeprefix("mech-source-input-")).decode()
                 for item in metadata["inputs"]]
        config, data = files(case,folder,ports)
        src = fixture/(name+".mec")
        check(h["digest"](src)==case["mech_sha256"], name)
        try:
            cmd = [args.cli,"--config",config,"build","--backend","compact","--keep-project",
                   "--name","test-numeric","--profile","release","--out",folder/"app",src]
            h["run"](cmd,folder)
            obj = folder/"app.project/entry.o"
            meta.update(executable=h["digest"](folder/"app"),object=h["digest"](obj),
                        input=h["digest"](data),config=h["digest"](config))
            witness = reference[name]["enabled"]["original"]
            meta["identical"] = meta["object"] == witness["object"]
            for mode in ["entry","whole"]:
                actual = execute(folder,mode,case,witness["calls"][mode]["shapes"])[0]
                check(actual == witness["calls"][mode]["liveout_sha256"],"different bits")
                meta[mode] = actual
            if any(isinstance(i,dict) and "shape" in i for i in case["inputs"].values()):
                index = next(i for i,line in enumerate(data.read_text().splitlines()) if len(line.split()) > 2)
                lines = data.read_text().splitlines()
                words = lines[index].split()
                words[1] = str(int(words[1])+1)
                lines[index] = " ".join(words)
                (folder/"bad").write_text("\n".join(lines)+"\n")
                bad = subprocess.run([folder/"app",folder/"bad"],capture_output=True,text=True)
                check(bad.returncode != 0 and "invalid shape" in bad.stderr,"malformed input accepted")
                meta["reject_shape"] = True
            print(name,"validated",meta["identical"],flush=True)
        except Exception as exc:
            error = str(exc).replace(str(root),"ROOT").replace(str(args.cli),"CLI").replace(str(folder),"OUT")
            meta["failure"] = error[-850:]
            print(name,"FAIL",error[-430:],flush=True)
        h["write"](args.out/"public.json",records)
    check(records and all(r.get("identical") and "failure" not in r for r in records.values()), "public check incomplete")


if __name__=="__main__":
    p = argparse.ArgumentParser()
    for k in ("cli","out","reference"):
        p.add_argument("--"+k,type=Path,required=True)
    p.add_argument("--case",action="append")
    prepare(p.parse_args())
