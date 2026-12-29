"""Link a selected compiler against the already qualified stock holdout."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import importlib.util
import json
import shutil

from recover_holdout_workers import FIXTURES, link_mech_object
from recover_workers import ROOT, digest, read, run, write

PLAN = Path("holdout/measurement-holdout/plan.json")
WORKER_TEMPLATES = ROOT / "recovered-stock-holdout"


def qualify(previous, selection, optimization, compiler, out):
    choice = read(selection)
    assert choice["frozen_before_holdout"] and choice["optimization_result_sha256"] == digest(optimization)
    prior = read(previous / "qualification.json")
    commit = (compiler / "commit").read_text().strip()
    assert prior["candidate"] == choice["baseline"] and commit == choice["candidate"]
    assert read(optimization)["baseline"] == prior["candidate"] and read(optimization)["candidate"] == commit
    spec = importlib.util.spec_from_file_location(
        "frozen_packet_tool", WORKER_TEMPLATES / "early/qualify_mech.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    out.mkdir()
    (out / PLAN.parent).mkdir(parents=True)
    shutil.copyfile(previous / PLAN, out / PLAN)

    def check(case, accepted):
        source = FIXTURES / case
        fixture = read(source / "typed-fixture.json")
        forms = {}
        for form in ("original", "decoded"):
            folder = out / case / form
            folder.mkdir(parents=True)
            mode = "emit-compact" if form == "original" else "emit-compact-decoded"
            output = run([str(compiler / "candidate-driver"), str(source / "main.mec"),
                          str(source / "typed-inputs.json"), "0", f"{mode}=entry.o"], folder, "emit")
            assert json.loads(output)["status"] == "ok"
            metadata = read(folder / "entry.metadata.json")
            assert digest(folder / "entry.o") == metadata["object_sha256"]
            forms[form] = link_mech_object(
                folder, case, form, fixture, accepted["candidate"][form],
                metadata, WORKER_TEMPLATES, module.packet_source,
            )
        unchanged = all(forms[form]["object_sha256"] == accepted["candidate"][form]["object_sha256"]
                        for form in forms)
        print(case, "identical" if unchanged else "changed", "with exact results", flush=True)
        return case, {"C": accepted["C"], "accepted": accepted["candidate"], "candidate": forms}

    assert len(prior["cases"]) == 9
    with ThreadPoolExecutor(max_workers=3) as pool:
        cases = dict(pool.map(lambda item: check(*item), prior["cases"].items()))
    write(out / "qualification.json", dict(baseline=choice["baseline"], candidate=commit,
                                           selection_sha256=digest(selection), cases=cases))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    for option in ("previous", "selection", "optimization", "compiler", "out"):
        parser.add_argument(option, type=Path)
    args = parser.parse_args()
    qualify(*(path.resolve() for path in vars(args).values()))
