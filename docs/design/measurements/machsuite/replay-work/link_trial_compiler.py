"""Link the pinned typed driver to a candidate from the persistent Cargo target."""
from argparse import ArgumentParser
from pathlib import Path
import json
import subprocess

from recover_compilers import DEPS, FINGERPRINTS, REPO, ROOT, args_for, libraries
from recover_workers import digest, write


def link(build_log, folder):
    results = [json.loads(line) for line in build_log.read_text().splitlines()]
    assert results[-1] == {"reason": "build-finished", "success": True}
    [gpu] = [Path(file) for record in results
             if record.get("reason") == "compiler-artifact" and record["target"]["name"] == "mech_gpu"
             for file in record["filenames"] if file.endswith(".rlib")]
    [recipe] = FINGERPRINTS.glob("mech-gpu-*/example-polybench_qualification.json")
    deps = libraries(recipe)
    assert deps["mech_gpu"] == gpu
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip()
    assert not subprocess.check_output(["git", "status", "--porcelain"], cwd=REPO, text=True)
    folder.mkdir()
    source = ROOT / "typed-driver.rs"
    target = folder / "candidate-driver"
    command = ["rustc", "--crate-name", "polybench_qualification", "--edition=2024", "-C",
               "opt-level=3", "-L", f"dependency={DEPS}", *args_for(deps), str(source), "-o", str(target)]
    write(folder / "driver-link.json", command)
    subprocess.run(command, cwd=folder, check=True)
    (folder / "commit").write_text(head + "\n")
    write(folder / "provenance.json", dict(commit=head, driver_sha256=digest(target),
                                            build_log_sha256=digest(build_log), gpu_sha256=digest(gpu)))
    print(head, target, flush=True)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("build_log", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    link(args.build_log.resolve(), args.output.resolve())
