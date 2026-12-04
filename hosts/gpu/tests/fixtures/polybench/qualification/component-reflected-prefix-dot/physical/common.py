import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

REPO = next(parent for parent in Path(__file__).resolve().parents
            if (parent / "Cargo.toml").is_file() and (parent / "hosts/gpu").is_dir())
SCRATCH = Path(os.getenv("MECH_POLYBENCH_WORK", "/private/tmp/mech-polybench-optimization"))
HERE = Path(os.getenv("MECH_REFLECTED_PREFIX_WORK", str(SCRATCH / "reflected-prefix-dot")))
FIXTURE = REPO / "hosts/gpu/tests/fixtures/polybench"
RUNTIME = REPO / "hosts/gpu/src/native_artifact/compact_runtime"
TOOLS = REPO / "scripts"
STATISTICS = SCRATCH / "b-stream-timing/campaign.py"
BASE = SCRATCH/'inline-pair-stable-links/full-qualified/arm/arm.json'
BASE_DRIVER = SCRATCH/'inline-pair-stable-links/selected/compiler'
BASE_SOURCE = '2ae5d8c453ead19d94cb94210091dd9ffaea2065'
BASE_SHA = 'e3d0ae6bd77e78c53808dd533626b6b8ebd31375dac5d9c0766928fc18e60f3a'
GROUPS = {
    "reflected-prefix-dot": ["durbin"],
}
CASES = {variant: cases for group, cases in GROUPS.items() for variant in (group, group+"-recheck")}
C_INDEX = SCRATCH / "full-ordinary-controls/qualified/index.json"


def read(path):
    return json.loads(Path(path).read_bytes())


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def valid(ref):
    path = Path(ref["path"])
    assert sha(path) == ref["sha256"], path
    return path


def write(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def run(script, *args):
    subprocess.run([sys.executable, str(TOOLS / script), *map(str,args)], cwd=REPO, check=True)


def trial(action, directory, *flags):
    args = ["--out", directory, *flags]
    if action in ("declare", "plan-component", "plan-assembly", "freeze"):
        args.extend(("--repo",REPO,"--campaign",STATISTICS))
    run("benchmark-polybench-studies.py",action,*args)


def arm(directory, driver, names):
    entry = directory / "entry"
    output = directory / "arm"
    directory.mkdir(parents=True,exist_ok=False)
    flags = [arg for name in names for arg in ("--case",name)]
    run("qualify-polybench-compact-call.py","--driver",driver,"--out",entry,*flags)
    run("prepare-polybench-study-arm.py","--repo",REPO,"--campaign",STATISTICS,
        "--driver",driver,"--entry",entry,"--out",output,*(flags or ["--all"]))
    return output / "arm.json"
