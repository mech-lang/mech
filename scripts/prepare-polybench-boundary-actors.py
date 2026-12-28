#!/usr/bin/env python3
"""Prepare uniform whole-call and compiler-proved direct actors for a frozen PolyBench pair."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

COMMON = Path("scripts/qualify-polybench-compact-call.py")
QUALIFY = Path("scripts/qualify-polybench-automatic-storage.py")
RUNTIME = Path("hosts/gpu/src/native_artifact/compact_runtime")
FIXTURES = Path("hosts/gpu/tests/fixtures/polybench")
WORKER = Path("scripts/polybench_compact/worker.rs")
AUTOMATIC = Path("scripts/polybench_compact/automatic.rs")
HOST_FILES = (COMMON, QUALIFY, WORKER, AUTOMATIC, Path("src/core/tests/support/allocation_probe.rs"))
FORMS = ("original", "decoded")
KEYS = ("status", "origin", "cells", "shapes", "liveout_sha256", "max_absolute_error")
LINK = ["rustc", "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
        "-C", "link-arg=entry.o", "--cfg", "automatic_storage", "main.rs", "-o", "worker"]
ENV = {key: value for key, value in os.environ.items() if not key.startswith(("MECH_", "DYLD_", "LD_"))}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


def write(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def sha(path):
    with Path(path).open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def pin(path):
    return {"path": str(path.resolve()), "sha256": sha(path)}


def runtime_hash(folder):
    result = hashlib.sha256()
    for path in sorted(folder.rglob("*.rs")):
        result.update(path.relative_to(folder).as_posix().encode() + b"\0" + sha(path).encode() + b"\n")
    return result.hexdigest()


def load_validator(path):
    spec = importlib.util.spec_from_file_location("compact_validation", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def copy(source, destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)


def run(command, cwd, stem):
    with (cwd / (stem + ".stdout")).open("wb") as out, (cwd / (stem + ".stderr")).open("wb") as err:
        result = subprocess.run(command, cwd=cwd, env=ENV, stdout=out, stderr=err)
    if result.returncode:
        raise RuntimeError(f"{command[0]} failed: {(cwd/(stem+'.stderr')).read_text()[-1600:]}")


def context(args):
    frozen = read(args.freeze)
    runtime = runtime_hash(args.repo / RUNTIME)
    schema = read(args.repo / FIXTURES / "optimization-protocol.json")
    names = list(schema["optimization"]) + list(schema["holdout"])
    require(len(names) == len(set(names)) == 30, "Expected the complete frozen 15/15 protocol")
    cases = {row["name"]: row for row in read(args.repo / FIXTURES / "cases.json")["cases"]}
    refs = {}
    direct = {}
    drivers = {"A": args.a_driver, "B": args.b_driver}
    folders = {"A": args.a_qualification, "B": args.b_qualification}
    for arm, directory in folders.items():
        proof = frozen["arms"][arm]
        kval = read(directory / "qualification.json")
        compiler_hash = sha(drivers[arm])
        require(compiler_hash == proof["compiler"]["sha256"] == kval["compiler_sha256"], f"{arm}: compiler mismatch")
        require(sha(directory / "qualification.json") in {item["sha256"] for item in proof["qualification"]},
                f"{arm}: qualification differs from freeze")
        require(set(kval["cases"]) == set(proof["cases"]) == set(names), f"{arm}: incomplete freeze")
        for name in names:
            for form in FORMS:
                old = proof["cases"][name][form]
                source = directory / name / form
                raw = kval["cases"][name][form]
                require(sha(source/"entry.o") == old["object"]["sha256"] == raw["object_sha256"], f"{source}: Object mismatch")
                require(sha(source/"entry.metadata.json") == old["metadata"]["sha256"] == raw["metadata_sha256"],
                        f"{source}: metadata mismatch")
                require(sha(source/"packets.rs") == old["packets_sha256"] and runtime == old["runtime_sha256"],
                        f"{source}: packet or runtime mismatch")
                require(sha(args.repo/FIXTURES/(name+".mec")) == cases[name]["mech_sha256"] == old["source_sha256"],
                        f"{source}: changed Mech program")
                meta = read(source / "entry.metadata.json")
                require(meta["symbol"] == "mech_compact_closed_v2" and meta["concrete_heap_context"] and
                        not meta["phase_observer"] and "source_work" not in meta and len(meta["output_types"]) == 1,
                        f"{source}: expected one complete uninstrumented ordinary result")
                require(kval["cases"][name][form]["calls"] == old["qualified"], f"{source}: original evidence changed")
                refs[arm,name,form] = old, source
                route = meta.get("automatic_matrix_storage", {})
                symbol = route.get("direct_entry", {}).get("symbol")
                direct[arm,name,form] = route.get("selected") is True and symbol == "mech_compact_f64_into_v1"
    return names, refs, drivers, {name for name in names if all(direct[a,name,f] for a in drivers for f in FORMS)}


def current_host(repo):
    return {"files": {str(f): sha(repo/f) for f in HOST_FILES}, "runtime_tree": runtime_hash(repo/RUNTIME),
            "rustc": subprocess.check_output(["rustc", "-vV"], text=True)}


def populate_host(repo, work, names):
    host = work / "host"
    for name in HOST_FILES:
        copy(repo/name, host/name)
    shutil.copytree(repo/RUNTIME, host/RUNTIME)
    for name in ["cases.json", "baseline-m3-mini.json", "optimization-protocol.json",
                 "training-experiments/r233-compact-polybench-qualification.json", *(n+".mec" for n in names)]:
        copy(repo/FIXTURES/name, host/FIXTURES/name)
    write(work/"host.json", current_host(repo))


def build_whole(work, refs, key, validator):
    arm,name,form = key
    old, source = refs[key]
    folder = work/"whole"/arm/name/form
    folder.mkdir(parents=True)
    for name_in, name_out in ((WORKER, "main.rs"), (AUTOMATIC, "automatic.rs")):
        copy(work/"host"/name_in, folder/name_out)
    for f in ("entry.o", "packets.rs"):
        copy(source/f, folder/f)
    # The relative link remains valid after publishing the completed directory.
    (folder/"compact_runtime").symlink_to(os.path.relpath(work/"host"/RUNTIME, folder), target_is_directory=True)
    link = validator.compact_runtime_link(LINK, folder/"entry.o")
    run(link, folder, "link")
    run([folder/"worker", "whole", "check"], folder, "checks")
    checks = validator.validation((folder/"checks.stdout").read_text(), old["qualified"]["actual"]["cells"], False)
    write(folder/"qualification.json", {"arm":arm, "case":name, "form":form, "object_sha256":sha(folder/"entry.o"),
          "runtime_tree_sha256":old["runtime_sha256"], "protocol_packet_sha256":sha(folder/"packets.rs"),
          "link":link, "stdout_sha256":sha(folder/"checks.stdout"), "worker_sha256":sha(folder/"worker"),
          "checks":checks, "calls_timed":0})


def build_direct(work, drivers, arm, name):
    folder = work/"direct"/arm/name
    folder.parent.mkdir(parents=True,exist_ok=True)
    run([sys.executable, work/"host"/QUALIFY, "--repo", work/"host", "--case", name, "--driver", drivers[arm],
         "--out", folder, "--direct-output"], work, f"direct-{arm}-{name}")


def binding(path, command, numeric, receipt, work, final):
    # Public paths refer to the final folder even while a new build is still staged.
    return {"argv":[str(final/path.relative_to(work)),command], "sha256":sha(path), "warm":numeric["warm"],
            "actual":numeric["actual"], "receipt":{"path":str(final/receipt.relative_to(work)),"sha256":sha(receipt)}}


def validate_numeric(values, old, label):
    require(list(values) == ["warm","actual"], f"{label}: expected two untimed calls")
    for call,row in values.items():
        require("seconds" not in row and row["status"]==0 and all(row[k]==old["qualified"][call][k] for k in KEYS),
                f"{label}: {call} differs from its accepted output")


def recheck(binary, mode, expected, validator):
    result = subprocess.run([binary, mode, "check"],cwd=binary.parent,env=ENV,capture_output=True,check=True)
    checks = validator.validation(result.stdout.decode(),expected["actual"]["cells"],False)
    require(checks==expected, f"{binary}: fresh untimed values differ from receipt")


def manifest(args, work, state, validator, recheck_calls=False, *, qualification_source=None):
    names, refs, drivers, direct = state
    host = read(work/"host.json")
    for key,wanted in current_host(args.repo).items():
        require(host[key] == wanted, f"Measured host changed: {key}")
    require(runtime_hash(work/"host"/RUNTIME) == host["runtime_tree"], "Cached runtime source changed")
    for f in HOST_FILES:
        require(sha(work/"host"/f) == host["files"][str(f)], f"Cached host source changed: {f}")
    roles={"schema":"mech.polybench.paired-boundary-actors.v1","manifest_version":1,"calls_timed":0,
           "host":{"path":str(args.out/"host.json"),"sha256":sha(work/"host.json")},"arms":{}}
    if qualification_source is None:
        roles["frozen_inputs"] = pin(args.freeze)
    else:
        roles["entry_qualification"] = pin(qualification_source)
    for arm,driver in drivers.items():
        cases={}
        roles["arms"][arm]={"driver":pin(driver),"cases":cases}
        for name in names:
            direct_receipt = None
            if name in direct:
                d=work/"direct"/arm/name
                direct_receipt=read(d/"qualification.json")
                require(direct_receipt["complete"] and direct_receipt["calls_timed"]==0 and
                        direct_receipt["compiler_sha256"]==roles["arms"][arm]["driver"]["sha256"] and
                        direct_receipt["source_sha256"]==refs[arm,name,"original"][0]["source_sha256"],
                        f"{d}: direct qualification changed")
            cases[name]={}
            for form in FORMS:
                old,_=refs[arm,name,form]
                folder=work/"whole"/arm/name/form
                proof=folder/"qualification.json"
                q=read(proof);binary=folder/"worker"
                require(q["link"]==validator.compact_runtime_link(LINK, folder/"entry.o") and sha(binary)==q["worker_sha256"] and q["calls_timed"]==0 and
                        sha(folder/"entry.o")==q["object_sha256"]==old["object"]["sha256"] and
                        sha(folder/"packets.rs")==q["protocol_packet_sha256"]==old["packets_sha256"] and
                        sha(folder/"main.rs")==host["files"][str(WORKER)] and sha(folder/"automatic.rs")==host["files"][str(AUTOMATIC)] and
                        runtime_hash(folder/"compact_runtime")==q["runtime_tree_sha256"]==host["runtime_tree"],
                        f"{folder}: ordinary worker or link inputs changed")
                output=folder/"checks.stdout"
                require(sha(output)==q["stdout_sha256"] and
                        validator.validation(output.read_text(),old["qualified"]["actual"]["cells"],False)==q["checks"],
                        f"{folder}: raw checks have changed")
                validate_numeric(q["checks"],old,binary)
                if recheck_calls: recheck(binary,"whole",q["checks"],validator)
                item={"object_sha256":old["object"]["sha256"],"whole":binding(binary,"whole",q["checks"],proof,work,args.out),"inner":None}
                cases[name][form]=item
                if direct_receipt is None:continue
                f=d/form; rec=direct_receipt["forms"][form]; data=rec["actors"]["raw"]
                require(sha(f/"entry.o")==rec["object_sha256"]==old["object"]["sha256"] and
                        sha(f/"score-raw")==rec["score-raw_sha256"] and sha(f/"probe-raw")==rec["probe-raw_sha256"]
                        and sha(f/"packets.rs")==rec["packet_source_sha256"]==old["packets_sha256"] and
                        sha(f/"main.rs")==host["files"][str(WORKER)] and sha(f/"automatic.rs")==host["files"][str(AUTOMATIC)] and
                        runtime_hash(f/"compact_runtime")==host["runtime_tree"],f"{f}: direct worker or link inputs changed")
                require(rec["placement"]["direct_entry"]["symbol"]=="mech_compact_f64_into_v1" and
                        rec["probe"]["raw"]["actual"]["system_allocations"]==0 and set(rec["refusals"]["score"])=={"short","alias"},
                        f"{f}: direct ABI contract is unqualified")
                validate_numeric(data,old,f)
                if recheck_calls: recheck(f/"score-raw","raw",data,validator)
                item["inner"]=binding(f/"score-raw","raw",data,d/"qualification.json",work,args.out)
    return roles


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ("repo","freeze","a-driver","b-driver","a-qualification","b-qualification","out"):
        parser.add_argument("--"+name,type=lambda p:Path(p).resolve(),required=True)
    parser.add_argument("--jobs",type=int,default=4)
    parser.add_argument("--recheck-calls",action="store_true",help="Run the two untimed validations again when verifying cached actors.")
    args=parser.parse_args()
    require(args.jobs>0,"Expected a positive number of jobs")
    state=context(args)
    names,refs,drivers,direct=state
    validator=load_validator(args.repo/COMMON)
    if args.out.exists():
        saved=read(args.out/"manifest.json")
        fresh=manifest(args,args.out,state,validator,args.recheck_calls)
        require(saved==fresh,"Cached manifest or actor provenance differs; use a new output directory for new inputs")
        print(args.out/"manifest.json");return
    args.out.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".polybench-actors-",dir=args.out.parent) as outer:
        work=Path(outer)/"actors";work.mkdir()
        populate_host(args.repo,work,names)
        with ThreadPoolExecutor(max_workers=args.jobs) as pool:
            jobs=[pool.submit(build_direct,work,drivers,a,n) for a in drivers for n in sorted(direct)]
            jobs.extend(pool.submit(build_whole,work,refs,key,validator) for key in refs)
            for job in jobs:job.result()
        q=manifest(args,work,state,validator)
        write(work/"manifest.json",q)
        # Publish evidence only after both compilers and every original/decoded actor passed.
        try:
            work.rename(args.out)
        except OSError:
            if not (args.out/"manifest.json").is_file():raise
            existing=manifest(args,args.out,state,validator)
            require(existing==read(args.out/"manifest.json"),"Concurrent publication disagrees with qualification")
    print(args.out/"manifest.json")

if __name__=="__main__":
    main()
