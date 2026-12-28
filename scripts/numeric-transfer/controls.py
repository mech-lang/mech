#!/usr/bin/env python3
"""Check the gate-open object and packet against the production build before ablation."""
import argparse
from hashlib import sha256
from pathlib import Path
import runpy

v = runpy.run_path(str(Path(__file__).with_name("generality.py")))
h, root = v["h"], v["root"]
check, read, write, digest = (h[k] for k in ("check","read","write","digest"))
validator = h["module"](root / "scripts/qualify-polybench-compact-call.py")
gates = {"cholesky":"paired","lu":"prefix","ludcmp":"prefix","heat-3d":"windows",
         "seidel-2d":"row_run","gramschmidt":"reduction","syrk":"wide","syr2k":"wide"}


def prepare(args):
    args.out.mkdir(parents=True,exist_ok=False)
    result = {}
    fixture = root/h["FIXTURE"]
    for case in read(fixture/"cases.json")["cases"]:
        name = case["name"]
        if name not in gates:
            continue
        target = result[name] = {"gate":gates[name]}
        reference = read(args.after/name/"receipt.json")["enabled"]["original"]
        source = fixture/(name+".mec")
        check(digest(source)==case["mech_sha256"],name)
        shapes = reference["calls"]["entry"]["shapes"]
        for label,gate in [("control",None),("off",gates[name])]:
            try:
                forms = []
                for form in ("original","decoded"):
                    folder = args.out/name/label/form
                    meta = h["emit"](root,args.driver,folder,source,case,form,gate)
                    packet = validator.packets(case,meta,shapes)
                    forms.append(dict(object=meta["object_sha256"],packets=sha256(packet.encode()).hexdigest()))
                check(forms[0]==forms[1], name+" decode")
                facts = target[label] = forms[0]
                for alias,ref in [("after",args.after),("before",args.before)]:
                    rec = read(ref/name/"receipt.json")["enabled"]["original"]
                    if facts["object"] == rec["object"] and facts["packets"] == digest(ref/rec["worker"]/"packets.rs"):
                        facts["alias"] = alias
                        break
                if label=="control":
                    check(facts.get("alias")=="after",name+" instrumented code changed")
                elif "alias" not in facts:
                    folder = args.out/name/label/"original"
                    facts["calls"] = h["qualify"](root,folder,case,shapes,packet,("entry","whole"))
                    for lane,receipt in facts["calls"].items():
                        check(receipt["liveout_sha256"] == reference["calls"][lane]["liveout_sha256"],name)
            except Exception as exc:
                error = str(exc).replace(str(root),"ROOT").replace(str(args.out),"OUT").replace(str(args.driver),"DRIVER")
                target[label] = {"failure":error[-750:]}
                if label=="control":
                    write(args.out/"ablation.json",result)
                    raise
        print(name,target["off"].get("failure",target["off"].get("alias","distinct")),flush=True)
        write(args.out/"ablation.json",result)
    check(set(result)==set(gates), "missing controls")


if __name__=="__main__":
    p = argparse.ArgumentParser()
    for k in ("driver","out","before","after"):
        p.add_argument("--"+k,required=True,type=Path)
    prepare(p.parse_args())
