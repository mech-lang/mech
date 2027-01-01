#!/usr/bin/env python3
"""Prepare one reusable compiler arm on a chosen population, without measuring calls."""

import argparse
import json
import runpy
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent


def load(path):
    return json.loads(path.read_bytes())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("repo", "campaign", "driver", "entry", "out"):
        parser.add_argument(
            "--" + name, required=True, type=lambda x: Path(x).resolve()
        )
    parser.add_argument("--case", dest="cases", action="append")
    parser.add_argument("--split", type=lambda value: Path(value).resolve(),
                        help="Explicit optimization and holdout partition")
    parser.add_argument(
        "--all", action="store_true", help="Prepare all 30 for a final integration"
    )
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    shared = runpy.run_path(str(HERE / "prepare-polybench-boundary-actors.py"))
    campaign = runpy.run_path(str(args.campaign))
    validator = shared["load_validator"](args.repo / shared["COMMON"])
    split_path = args.split or validator.FIXTURE / "optimization-protocol.json"
    sources = {"split": split_path, "cases": validator.FIXTURE / "cases.json"}
    studies = runpy.run_path(str(HERE / "benchmark-polybench-studies.py"))
    optimization, holdout = studies["split_cases"](sources)
    population = optimization + holdout
    names = population if args.all else args.cases
    require = shared["require"]
    require(
        bool(names) and len(set(names)) == len(names) and set(names) <= set(population),
        "Invalid case list",
    )
    require(args.all != bool(args.cases), "Choose --all or explicit optimization cases")
    require(
        args.all or set(names) <= set(optimization),
        "Targeted actor preparation is optimization-only",
    )
    cases = {c["name"]: c for c in load(validator.FIXTURE / "cases.json")["cases"]}
    shapes = load(
        validator.FIXTURE
        / "training-experiments/r233-compact-polybench-qualification.json"
    )["cases"]
    driver = campaign["pin"](args.driver)
    arm = campaign["inventory"]([args.entry], driver, validator, cases, shapes, names)
    refs = {}
    direct = []
    for name in names:
        available = []
        for form in shared["FORMS"]:
            record = arm["cases"][name][form]
            folder = args.entry / name / form
            meta = load(folder / "entry.metadata.json")
            require(
                meta["symbol"] == "mech_compact_closed_v2"
                and not meta["phase_observer"]
                and "source_work" not in meta
                and len(meta["output_types"]) == 1,
                "Unexpected instrumented Object",
            )
            route = meta.get("automatic_matrix_storage", {})
            available.append(
                route.get("selected") is True
                and route.get("direct_entry", {}).get("symbol")
                == "mech_compact_f64_into_v1"
            )
            refs["arm", name, form] = record, folder
        if all(available):
            direct.append(name)
    state = names, refs, {"arm": args.driver}, direct
    args.out.parent.mkdir(parents=True, exist_ok=True)
    require(not args.out.exists(), "Choose a new arm directory")
    with tempfile.TemporaryDirectory(prefix=".arm-", dir=args.out.parent) as stage:
        work = Path(stage) / "prepared"
        work.mkdir()
        shared["populate_host"](args.repo, work, names)
        with ThreadPoolExecutor(max_workers=args.jobs) as pool:
            jobs = [
                pool.submit(shared["build_whole"], work, refs, key, validator)
                for key in refs
            ]
            jobs.extend(
                pool.submit(
                    shared["build_direct"], work, {"arm": args.driver}, "arm", name
                )
                for name in direct
            )
            for job in jobs:
                job.result()
        bundle = shared["manifest"](
            args,
            work,
            state,
            validator,
            qualification_source=args.entry / "qualification.json",
        )
        shared["write"](
            work / "arm.json",
            {
                "schema": "mech.polybench.candidate-arm.v1",
                "inventory": arm,
                "boundary_workers": bundle["arms"]["arm"],
                "entry_qualification": bundle["entry_qualification"],
                "host": bundle["host"],
                "unscored": True,
            },
        )
        work.rename(args.out)
    print(args.out / "arm.json")


if __name__ == "__main__":
    main()
