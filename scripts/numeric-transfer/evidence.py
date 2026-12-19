#!/usr/bin/env python3
"""Pack qualification evidence and verify it offline without executing an application."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import platform
import runpy
import subprocess

here = Path(__file__).resolve().parent
campaign = runpy.run_path(str(here/"campaign.py"))
transfer = runpy.run_path(str(here/"compare.py"))
read,check,digest = (campaign[k] for k in ("read","check","digest"))
fixture = campaign["h"]["ROOT"]/campaign["h"]["FIXTURE"]


def pack(root, archive):
    payload = {k:read(root/"campaign"/(k+".json")) for k in ("plan","observations","statistics")}
    payload["host"] = dict(python=platform.python_version(),
        cpu=subprocess.check_output(["sysctl","-n","machdep.cpu.brand_string"],text=True).strip(),
        rustc=subprocess.check_output(["rustc","-V"],text=True).strip())
    payload["drivers"] = {role:digest(root/f) for role,f in
        [("before","base-driver"),("after","frozen-driver"),("diagnostic","diagnostic-driver"),("cli","cli6")]}
    payload["source"] = {r["name"]:dict(mech=r["mech_sha256"],c=r["upstream_c_sha256"])
                         for r in read(fixture/"cases.json")["cases"]}
    payload["fixture"] = digest(fixture/"cases.json")
    for k,f in dict(before="base/objects",after="frozen/objects",public="ordinary/public",
                    small="small2/small",ablation="off/ablation",work="work",
                    baseline_profile="profile/profiles",profile="after-profile/profiles",
                    variants="generality/results",groups="frozen-groups/results",
                    previous="previous-six/results").items():
        payload[k] = read(root/(f+".json"))
    for k in ("measurement","filter-check"):
        payload[k]={t:read(root/k/(t+".json")) for t in ("plan","observations","ratios")}
    buf=json.dumps(payload,sort_keys=True,separators=(",",":"),allow_nan=False).encode()
    check(all(x not in buf for x in (b"/Users/",b"/private/",b"/var/folders/")), "local path")
    archive.parent.mkdir(parents=True,exist_ok=True)
    archive.write_bytes(gzip.compress(buf,compresslevel=9,mtime=0))


def verify(archive):
    data=json.loads(gzip.decompress(archive.read_bytes()))
    plan=data["plan"]
    check((plan["seed"],plan["blocks"],plan["draws"]) ==
          (campaign["SEED"],campaign["BLOCKS"],campaign["DRAWS"]), "wrong protocol")
    check(digest(fixture/"cases.json")==data["fixture"], "different reference data")
    for arm in ("before","after"):
        check(data[arm]["driver"]==data["drivers"][arm],"different driver")
    for case in read(fixture/"cases.json")["cases"]:
        name=case["name"]
        check(digest(fixture/(name+".mec"))==data["source"][name]["mech"],name)
        cli=data["public"][name]
        small=data["small"][name]
        check(small["original"]==small["decoded"],name)
        for lane in ("entry","whole"):
            job=data["observations"]["mini"][name][lane]
            larger=data["observations"]["small"][name][lane]
            check(larger["hashes"]["C"]==small[lane] and
                  larger["hashes"]["after"]==small["workers"][lane]["worker_sha256"],name)
            check(larger["objects"]["after"]==small["original"],name)
            for arm in ("before","after"):
                rec=data[arm]["cases"][name]["enabled"]
                emitted=rec["original"]
                check(rec["decoded"]["object"]==emitted["object"]==job["objects"][arm],name)
                check(job["hashes"][job["refs"][arm]]==data[job["refs"][arm]]["cases"]
                      [name]["enabled"]["original"]["calls"][lane]["worker_sha256"], name)
                check(cli[lane]==emitted["calls"][lane]["liveout_sha256"],name)
            check(cli["object"]==job["objects"]["after"] and cli["reject_shape"] and
                  cli["executable"]==job["hashes"]["cli"],name)
            if name in data["ablation"]:
                checks=data["ablation"][name]
                check(checks["control"]["object"]==job["objects"]["after"],name)
                if "failure" not in checks["off"]:
                    check(checks["off"]["object"]==job["objects"]["disabled"],name)
            if name in data["work"]:
                for arm in ("before","after"):
                    census=data["work"][name][arm]
                    check(census["object"]==job["objects"][arm],name)
                    sample=data["baseline_profile" if arm=="before" else "profile"][name]
                    check(sample["object"]==census["object"] and sample["top"].get(census["symbol"],0)>0,name)
    for test in ("variants","groups","previous"):
        for k,case in data[test].items():
            check("failure" not in case and case["original"]==case["decoded"],k)
            if test=="variants":
                check(case["original"]["selected"]==case["admit"],k)
    check(campaign["analyze"](data["observations"])==data["statistics"],"statistics mismatch")
    for k in ("measurement","filter-check"):
        r=data[k]
        for key,arm in [("reviewed","before"),("revised","after"),("diagnostic","diagnostic")]:
            check(r["plan"]["drivers"][key]==data["drivers"][arm], key)
        check(transfer["summarize"](r["plan"],r["observations"])==r["ratios"],k)
    print("Verified",hashlib.sha256(archive.read_bytes()).hexdigest())


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--pack",type=Path)
    p.add_argument("archive",type=Path)
    args=p.parse_args()
    if args.pack:
        pack(args.pack,args.archive)
    verify(args.archive)
