#!/usr/bin/env python3
"""Check the six audited programs at SMALL using fresh local upstream C outputs."""
import argparse
import json
import math
from pathlib import Path
import re
import runpy
import tempfile

v = runpy.run_path(str(Path(__file__).with_name("test-polybench-proof-transfer.py")))
h = v["helpers"]
check, run, read, module = (h[k] for k in ("check", "run", "read", "module"))


def small_cases(suite):
    root, fixture = h["ROOT"], h["FIXTURE"]
    manifest = read(root / fixture / "cases.json")
    generator = module(root / "scripts/prepare-polybench-c.py")
    generator.SUITE = suite
    flags = ["-DSMALL_DATASET" if f == "-DMINI_DATASET" else f for f in manifest["c_flags"]]
    roles = read(root / "scripts/polybench_compact/complete-c-roles.json")
    support = module(root / "scripts/prepare-polybench-complete-control.py").SUPPORT
    for rel, digest in support.items():
        check(h["digest"](suite / rel) == digest, rel)
    for mini in manifest["cases"]:
        name = mini["name"]
        if name not in v["MARKERS"]:
            continue
        src = suite / mini["upstream_c_path"]
        check(h["digest"](src) == mini["upstream_c_sha256"], name)
        check(h["digest"](src.with_suffix(".h")) == roles[name]["header_sha256"], name)
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            wrapper, _ = generator.wrapper(src)
            (work / "control.c").write_text(wrapper)
            run(["clang", *flags, "-I", suite / "utilities", "-I", src.parent,
                 "control.c", "-lm", "-o", "control"], work)
            initialized = json.loads(run([work / "control", "inputs"], work))
            inputs = {key.strip("_").replace("_", "-"): val for key, val in initialized.items()}
            expected = json.loads(run([work / "control", "1"], work))["values"]
        check(inputs.keys() == mini["inputs"].keys(), name)
        check(all(isinstance(x, (int, float)) and math.isfinite(x) for x in expected), name)
        text = v["source"](name)
        # Only fixed type extents and comprehension endpoints depend on MINI.
        dims = {str(mini["inputs"][key]["u64"]): str(inputs[key]["u64"])
                for key in ["m", "n"] if key in inputs}
        text = re.sub(r"(\[f64\]:)(\d+),(\d+)",
                      lambda m: m[1] + dims.get(m[2], m[2]) + "," + dims.get(m[3], m[3]), text)
        text = re.sub(r"(?<=\.\.=)\d+(?=u64)", lambda m: dims.get(m[0], m[0]), text)
        keys = {"gramschmidt": ["A", "R", "Q"], "durbin": ["y"], "gemver": ["w"],
                "trisolv": ["x"], "nussinov": ["table"], "jacobi-1d": ["A"]}[name]
        shapes = [inputs[key]["shape"] for key in keys]
        yield name, text, dict(name=name, inputs=inputs, expected=expected), shapes


def main(args):
    validator = module(args.repo / "scripts/qualify-polybench-compact-call.py")
    args.out.mkdir(parents=True, exist_ok=True)
    records, errors = {}, []
    for name, text, case, shapes in small_cases(args.suite):
        folder = args.out / name
        folder.mkdir(exist_ok=True)
        src = folder / "size.mec"
        src.write_text(text)
        record = records[name] = {}
        for form in ("original", "decoded"):
            try:
                dest = folder / form
                meta = v["emit"](args.repo, args.driver, dest, src, case, form)
                packets = validator.packets(case, meta, shapes)
                calls = v["qualify"](args.repo, dest, case, shapes, packets, ["entry", "whole"])
                result = calls["entry"]
                key = v["MARKERS"][name]
                record[form] = dict(object=meta["object_sha256"], selected=any(v["find"](meta, key)),
                                    marker=key, shapes=shapes, cells=result["cells"],
                                    outputs=result["liveout_sha256"], max_absolute_error=result["max_absolute_error"])
                print(name, form, result["cells"], record[form]["selected"], flush=True)
            except Exception as exc:
                errors.append((name, form))
                print(name, form, str(exc)[-1000:], flush=True)
        if len(record) == 2:
            check(record["original"] == record["decoded"], name)
    h["write"](args.out / "results.json", records)
    check(not errors, errors)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("repo", "suite", "driver", "out"):
        parser.add_argument("--" + arg, type=Path, required=True)
    args = parser.parse_args()
    for key, path in vars(args).items():
        setattr(args, key, path.resolve())
    main(args)
