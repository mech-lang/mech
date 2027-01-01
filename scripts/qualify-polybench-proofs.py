#!/usr/bin/env python3
"""Check ordinary, unobserved compact objects and measure one fixed comparison.

The diagnostic compiler is built by polybench-proof-ablation.py. Only locally
supplied PolyBench inputs are used. No upstream code is written to the repo.
"""
import argparse
import concurrent.futures
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = Path("hosts/gpu/tests/fixtures/polybench")
ENV = {k: v for k, v in os.environ.items()
       if not k.startswith(("DYLD_", "LD_", "MECH_", "ABLATE_PROOF"))}


def module(path):
    spec = importlib.util.spec_from_file_location(path.stem, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


def check(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_text())


def write(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True, allow_nan=False) + "\n")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(cmd, cwd, env=ENV):
    proc = subprocess.run(cmd, env=env, cwd=cwd, text=True, capture_output=True, timeout=180)
    if proc.returncode:
        raise ValueError(f"{cmd} failed in {cwd}: {proc.stderr[-1600:]} {proc.stdout[-500:]}")
    return proc.stdout


def emit(repo, driver, folder, source, case, form, disable=None):
    folder.mkdir(exist_ok=True, parents=True)
    inputs, obj = folder / "inputs.json", folder / "entry.o"
    write(inputs, case["inputs"])
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    env = dict(ENV, ABLATE_PROOF=disable) if disable else ENV
    line = run([driver, source, inputs, "0", f"{mode}={obj}"], repo, env).splitlines()[-1]
    result = json.loads(line)
    check(result["status"] == "ok", line)
    meta = read(Path(result["metadata"]))
    check(meta["symbol"] == "mech_compact_closed_v2" and meta["concrete_heap_context"]
          and meta["object_sha256"] == digest(obj), "wrong object or ABI")
    return meta


def qualify(repo, folder, case, shapes, packets, lanes):
    validator = module(repo / "scripts/qualify-polybench-compact-call.py")
    templates = repo / "scripts/polybench_compact"
    runtime = folder / "compact_runtime"
    if not runtime.exists():
        runtime.symlink_to(validator.RUNTIME, target_is_directory=True)
    (folder / "packets.rs").write_text(packets)
    for source, dest in [("worker.rs", "main.rs"), ("automatic.rs", "automatic.rs")]:
        shutil.copyfile(templates / source, folder / dest)
    actual = {}
    for lane in lanes:
        cfg = ["--cfg", "automatic_storage"] if lane == "whole" else []
        link = ["rustc", "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort",
                "-C", "link-arg=entry.o", *cfg, "main.rs", "-o", lane]
        run(validator.compact_runtime_link(link, folder / "entry.o"), folder)
        args = ["whole", "check"] if lane == "whole" else ["check"]
        stdout = run([folder / lane, *args], folder)
        result = validator.validation(stdout, len(case["expected"]), False)["actual"]
        check(result["shapes"] == shapes, (case["name"], lane, result["shapes"], shapes))
        actual[lane] = {"worker_sha256": digest(folder / lane), **result}
    check(len({a["liveout_sha256"] for a in actual.values()}) == 1, "boundaries disagree")
    return actual


def prepare(args):
    repo, out = args.repo, args.out
    out.mkdir(parents=True, exist_ok=True)
    cases = read(repo / FIXTURE / "cases.json")["cases"]
    shapes = read(ROOT / FIXTURE / "training-experiments/r233-compact-polybench-qualification.json")["cases"]
    validator = module(repo / "scripts/qualify-polybench-compact-call.py")
    gates = module(ROOT / "scripts/polybench-proof-ablation.py").GATES

    def prepare_case(case):
        name = case["name"]
        output_shapes = shapes[name]["output_shapes"]
        source = repo / FIXTURE / (name + ".mec")
        check(digest(source) == case["mech_sha256"], "source changed")
        labels = [("enabled", args.driver, None)]
        if args.diagnostic:
            labels.extend([("control", args.diagnostic, None),
                           *((k, args.diagnostic, k) for k in [*gates, "all"])])
        records, linked, baseline = {}, {}, {}
        for label, driver, disable in labels:
            for form in ("original", "decoded"):
                folder = out / name / label / form
                meta = emit(repo, driver, folder, source, case, form, disable)
                packets = validator.packets(case, meta, output_shapes)
                obj = meta["object_sha256"]
                key = obj, packets
                if label == "control":
                    check(key == baseline[form], f"diagnostic driver changed {name}")
                if label == "enabled":
                    baseline[form] = key
                if key not in linked:
                    actual = qualify(repo, folder, case, output_shapes, packets, ["entry", "whole"])
                    linked[key] = (str(folder.relative_to(out)), actual)
                (folder / "inputs.json").unlink()
                path, actual = linked[key]
                if folder != out / path:
                    (folder / "entry.o").unlink()
                records.setdefault(label, {})[form] = dict(object=obj, worker=path, calls=actual)
                if form == "decoded":
                    other = records[label]["original"]["calls"]["entry"]
                    check(other["liveout_sha256"] == actual["entry"]["liveout_sha256"], name)
        write(out / name / "receipt.json", records)
        print(name, len(linked), [label for label in records
                                  if records[label]["original"]["object"] != baseline["original"][0]], flush=True)
        return name, records

    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        records = dict(pool.map(prepare_case, cases))
    write(out / "objects.json", {"cases": records, "driver": digest(args.driver),
                                "diagnostic": digest(args.diagnostic) if args.diagnostic else None})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--driver", type=Path, required=True)
    parser.add_argument("--diagnostic", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    if not __debug__:
        parser.error("validation requires Python assertions")
    for field, value in vars(args).items():
        if isinstance(value, Path):
            setattr(args, field, value.resolve())
    prepare(args)
