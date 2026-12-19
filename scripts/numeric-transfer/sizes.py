#!/usr/bin/env python3
"""Reconstruct SMALL controls locally. Retain only receipts in version control."""
import argparse
import json
import math
from pathlib import Path
import re
import runpy
import shutil

here = Path(__file__).resolve().parent
v = runpy.run_path(str(here/"generality.py"))
h, root = v["h"], v["root"]
check, run, read, module, digest = (h[k] for k in ("check","run","read","module","digest"))
fixtures = root/h["FIXTURE"]
validator = module(root/"scripts/qualify-polybench-compact-call.py")
suite_gen = module(root/"scripts/prepare-polybench-complete-suite.py")
raw = module(root/"scripts/prepare-polybench-c.py")
roles = read(root/"scripts/polybench_compact/complete-c-roles.json")
manifest = read(fixtures/"cases.json")
flags = ["-DSMALL_DATASET" if x=="-DMINI_DATASET" else x for x in manifest["c_flags"]]


def sized_source(case,inputs):
    # Only the test generator supplies dataset parameters. No compiler setting
    # depends on the size or identity of a fixture.
    name = case["name"]
    src = v["v"]["source"](name)
    check(digest(fixtures/(name+".mec")) == case["mech_sha256"], name)
    extent = lambda key:inputs[key]["u64"]
    if name=="deriche":
        # MINI uses one square line type in both directions. The rectangular
        # dataset instantiates exactly that source at each line length.
        head, tail = src.split("#Causal(",1)
        body, rest = ("#Causal("+tail).split("coefficient :=",1)
        w,hgt = extent("w"),extent("h")
        def lines(rows,cols,tag):
            return (body.replace("64,64",f"{rows},{cols}")
                    .replace("64,1",f"{cols},1").replace("i <- 1u64..=64u64]'.",f"i <- 1u64..={rows}u64]'.")
                    .replace("64u64",f"{cols}u64").replace("#Causal","#Causal"+tag)
                    .replace("#Anticausal","#Anticausal"+tag).replace("filter-rows","filter-"+tag.lower()))
        rest = rest.replace("64,64",f"{w},{hgt}").replace("filter-rows(imgIn","filter-x(imgIn").replace(
            "filter-rows(horizontal","filter-y(horizontal")
        return head+lines(w,hgt,"X")+lines(hgt,w,"Y")+"coefficient :="+rest
    dims = {str(case["inputs"][key]["u64"]):str(extent(key))
            for key in ("n","m","nx","ny") if key in inputs}
    if name=="adi":
        dims["19"] = str(extent("n")-1)
    if name=="heat-3d":
        dims["100"] = str(extent("n")**2)
    if name=="fdtd-2d":
        src = src.replace("[f64]:20,1",f'[f64]:{extent("tmax")},1')
    src = re.sub(r"(\[f64\]:)(\d+),(\d+)",lambda m:m[1]+dims.get(m[2],m[2])+","+dims.get(m[3],m[3]),src)
    return re.sub(r"\b\d+(?=u64)",lambda m:dims.get(m[0],m[0]),src)


def controls(folder, suite, mini):
    folder.mkdir(parents=True,exist_ok=True)
    name = mini["name"]
    src = suite/mini["upstream_c_path"]
    check(digest(src)==mini["upstream_c_sha256"] and digest(src.with_suffix(".h"))==roles[name]["header_sha256"],name)
    raw.SUITE = suite
    entry,_ = raw.wrapper(src)
    (folder/"entry.c").write_text(entry)
    def compile_c(lane):
        run(["clang",*flags,"-I",suite/"utilities","-I",src.parent,lane+".c","-lm","-o",lane],folder)
    compile_c("entry")
    initial = json.loads(run([folder/"entry","inputs"],folder))
    inputs = {k.strip("_").replace("_","-"):q for k,q in initial.items()}
    expected = json.loads(run([folder/"entry","1"],folder))["values"]
    check(inputs.keys()==mini["inputs"].keys() and all(math.isfinite(x) for x in expected),name)
    case = {**mini,"inputs":inputs,"expected":expected}
    parts = suite_gen.layout(raw.clean(src.read_text()),roles[name],case)
    shapes = parts[4]
    (folder/"whole.c").write_text(suite_gen.generated_source(case,roles[name],parts))
    shutil.copyfile(root/"scripts/polybench_compact/complete-control.h",folder/"complete-control.h")
    (folder/"expected.inc").write_text("static const double expected_values[] = {\n"+
                                       ",\n".join(float(v).hex() for v in expected)+"\n};\n")
    compile_c("whole")
    receipt = validator.validation(run([folder/"whole","check"],folder),len(expected),False)["actual"]
    check(receipt["shapes"]==shapes and receipt["liveout_sha256"]==v["bits"](expected),name)
    (folder/"input.mec").write_text(sized_source(mini,inputs))
    h["write"](folder/"case.json",case)
    return dict(source=digest(folder/"input.mec"),payload=digest(folder/"case.json"),
                upstream=mini["upstream_c_sha256"],shapes=shapes,calls=receipt,
                entry=digest(folder/"entry"),whole=digest(folder/"whole"))


def prepare(args):
    args.out.mkdir(parents=True,exist_ok=True)
    for rel, sha in module(root/"scripts/prepare-polybench-complete-control.py").SUPPORT.items():
        check(digest(args.suite/rel)==sha,rel)
    index = {}
    for case in manifest["cases"]:
        name = case["name"]
        try:
            index[name] = controls(args.out/name,args.suite,case)
            print(name,"pass",flush=True)
        except Exception as e:
            error = str(e).replace(str(args.out),"OUT").replace(str(args.suite),"SUITE")
            index[name] = {"error":error[-500:]}
            print(name,"FAIL",error[-180:],flush=True)
        h["write"](args.out/"c.json",index)


def qualify(args):
    index = read(args.out/"c.json")
    for name,record in index.items():
        if record.get("error"):
            continue
        dest = args.out/name
        case = read(dest/"case.json")
        check(digest(dest/"case.json")==record["payload"] and digest(dest/"input.mec")==record["source"],name)
        try:
            for form in ("original","decoded"):
                folder = dest/form
                meta = h["emit"](root,args.driver,folder,dest/"input.mec",case,form)
                packet = validator.packets(case,meta,record["shapes"])
                record[form] = meta["object_sha256"]
                if form=="original":
                    initial = packet
                    record["workers"] = h["qualify"](root,folder,case,record["shapes"],packet,["entry","whole"])
                else:
                    check(packet == initial and record["original"]==record["decoded"],"decode mismatch")
            print(name,"pass",flush=True)
        except Exception as e:
            error = str(e).replace(str(args.out),"OUT").replace(str(args.driver),"DRIVER").replace(str(root),"ROOT")
            record["error"] = error[-600:]
            print(name,"FAIL",error[-240:],flush=True)
        h["write"](args.out/"small.json",index)


if __name__=="__main__":
    p = argparse.ArgumentParser()
    p.add_argument("action",choices=["prepare","qualify"])
    p.add_argument("--suite",type=Path)
    p.add_argument("--driver",type=Path)
    p.add_argument("--out",type=Path,required=True)
    args = p.parse_args()
    (prepare if args.action=="prepare" else qualify)(args)
