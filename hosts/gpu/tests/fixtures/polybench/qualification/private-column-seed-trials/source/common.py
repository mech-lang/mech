import hashlib
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent
REPO = Path("/Users/cim310/.codex/worktrees/polybench-pr1000/mech")
FIXTURE = REPO / "hosts/gpu/tests/fixtures/polybench"
RUNTIME = REPO / "hosts/gpu/src/native_artifact/compact_runtime"
TOOLS = REPO / "scripts"
STATISTICS = SCRATCH / "b-stream-timing/campaign.py"
BASE = SCRATCH/'reflected-prefix-dot/full-qualified/arm/arm.json'
BASE_DRIVER = SCRATCH/'reflected-prefix-dot/compiler'
BASE_SOURCE = '013a9dc2925e7784673e65a25645c9c6f83f5dd3'
BASE_SHA = '8a36b7c9faf6e20aa186293114ed8004abe6f083f0ce7eb6d0d55c60fbd9eac1'
GROUPS = {
    "covered-column-output": ["gramschmidt"],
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
