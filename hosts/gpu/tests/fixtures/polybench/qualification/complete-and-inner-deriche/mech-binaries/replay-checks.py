#!/usr/bin/env python3
"""Replay untimed warm/actual calls from restored Mech workers on their original target platform."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess

def data(path):
    return json.loads(path.read_text())

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha256").hexdigest()

def validate(text, expected):
    calls={}
    for line in text.splitlines():
        tag,*fields=line.split()
        if tag=="call":
            name,status,origin=fields
            assert name not in calls and int(status)==expected["status"] and int(origin)==expected["origin"]
            calls[name]={"shapes":[],"words":hashlib.sha256(),"count":0}
        elif tag=="shape": calls[name]["shapes"].append(list(map(int,fields)))
        elif tag=="word":
            calls[name]["words"].update(bytes.fromhex(fields[0]))
            calls[name]["count"]+=1
        elif tag=="verified":
            cells,error=fields
            assert int(cells)==expected["cells"] and math.isfinite(float(error)) and float(error)==expected["max_absolute_error"]
            calls[name]["verified"]=True
        elif tag!="storage":
            raise ValueError(f"Unexpected untimed output {tag}")
    assert list(calls)==["warm","actual"]
    for call in calls.values():
        assert call["verified"] and call["count"]==expected["cells"] and call["shapes"]==expected["shapes"]
        assert call["words"].hexdigest()==expected["liveout_sha256"]

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--package",type=Path,required=True)
    p.add_argument("--restored",type=Path,required=True)
    args=p.parse_args()
    source=args.package/"plan.json"
    plan=data(source); mapped=data(args.restored/"mech-actors.json")
    assert mapped["source_plan_sha256"]==digest(source)
    env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
    checked={}
    for lane,cases in mapped["workers"].items():
        for name,arms in cases.items():
            for arm,entry in arms.items():
                original=plan["actors"][lane][name][arm]; expected=original["expected"]
                assert entry["sha256"]==original["sha256"]
                binary=(args.restored/entry["argv"][0]).resolve()
                args_for_worker=["check"] if lane=="entry" else [entry["argv"][1],"check"]
                key=(entry["sha256"],tuple(args_for_worker))
                if key not in checked:
                    assert digest(binary)==entry["sha256"]
                    stdout=subprocess.check_output([binary,*args_for_worker],env=env,text=True)
                    validate(stdout,expected)
                    checked[key]=expected
                assert expected==checked[key],f"{name}/{arm}: output differs from equivalent actor"
    print(json.dumps({"verified_distinct_actors":len(checked),"mapped_roles":sum(len(arms) for cases in mapped["workers"].values()
                    for arms in cases.values()),"calls_timed":0,"verified_warm_actual_each":True}))

if __name__=="__main__":main()
