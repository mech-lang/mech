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
BASE = SCRATCH / "shared-bias-column-admission/full/arm/arm.json"
BASE_DRIVER = SCRATCH / "shared-bias-column-admission/compiler"
BASE_SOURCE = (BASE_DRIVER.parent / "selected-source-commit").read_text().strip()
BASE_SHA = (BASE_DRIVER.parent / "compiler.sha256").read_text().split()[0]
GROUPS = {"ordered-column-register-product-chain": ["2mm"]}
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
