"""Link the same typed fixture driver to the two pinned compiler revisions."""
from io import BytesIO
from pathlib import Path
import json
import os
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parent
REPO = Path("./mech")
TARGET = Path("./mech/target/machsuite-compiler-v1")
DEPS = TARGET / "release/deps"
FINGERPRINTS = TARGET / "release/.fingerprint"
BASELINE = "cc99f46dc7533c8e0fc6240199f187fcf6c9298a"
CANDIDATE = "b3397159887ae93f2db16921568aa5a27334ddf1"


def read(path):
    return json.loads(path.read_bytes())


def write(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n")


def libraries(fingerprint):
    paths = {}
    for _, crate, _, checksum in read(fingerprint)["deps"]:
        encoded = checksum.to_bytes(8, "little").hex()
        [marker] = [p for p in FINGERPRINTS.glob("*/lib-" + crate) if p.read_text().strip() == encoded]
        path = DEPS / f"lib{crate}-{marker.parent.name.rsplit('-', 1)[-1]}.rlib"
        assert path.is_file(), path
        paths[crate] = path
    return paths


def args_for(deps):
    return [arg for name, path in deps.items() for arg in ("--extern", f"{name}={path}")]


def build_accepted(gpu_recipe):
    gpu_deps = libraries(gpu_recipe)
    features = json.loads(read(gpu_recipe)["features"])
    assert set(features) - {"default"} == {
        "aot", "jit", "canonical-native", "canonical-native-runtime",
        "canonical-native-program", "canonical-native-program-runtime",
    }
    flags = [arg for feature in features for arg in ("--cfg", f'feature="{feature}"')]
    manifest = REPO / "hosts/gpu"
    before = ROOT / "accepted-compiler"
    before.mkdir(exist_ok=True)
    saved = subprocess.check_output(["git", "archive", BASELINE, "hosts/gpu/src"], cwd=REPO)
    with tarfile.open(fileobj=BytesIO(saved)) as archive:
        archive.extractall(before, filter="data")
    rlib = before / "libmech_gpu.rlib"
    compile_gpu = ["rustc", "--crate-name", "mech_gpu", "--edition=2024", "-D", "warnings",
                   "--crate-type", "rlib", "-C", "opt-level=3", "-C", "embed-bitcode=no",
                   "-C", "metadata=machsuite_tail_payload_v1", "-L", f"dependency={DEPS}",
                   *flags, *args_for(gpu_deps), str(before / "hosts/gpu/src/lib.rs"), "-o", str(rlib)]
    write(before / "build-command.json", compile_gpu)
    subprocess.run(compile_gpu, cwd=manifest,
                   env={**os.environ, "CARGO_PKG_VERSION": "0.3.5", "CARGO_MANIFEST_DIR": str(manifest),
                        "RUSTC_BOOTSTRAP": "1"}, check=True)
    (before / "gpu-commit").write_text(BASELINE + "\n")
    print("accepted GPU library", BASELINE, flush=True)
    return rlib


def build():
    actual = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip()
    assert actual == CANDIDATE
    [gpu_recipe] = list(FINGERPRINTS.glob("mech-gpu-*/lib-mech_gpu.json"))
    rlib = ROOT / "accepted-compiler/libmech_gpu.rlib"
    stamp = rlib.parent / "gpu-commit"
    if not rlib.is_file() or not stamp.is_file() or stamp.read_text().strip() != BASELINE:
        rlib = build_accepted(gpu_recipe)
    built = any(result.get("reason") == "build-finished" and result.get("success")
                for result in map(json.loads, (TARGET / "candidate-build.jsonl").read_text().splitlines()))
    assert built, "Cargo build has not completed successfully"
    [driver_recipe] = list(FINGERPRINTS.glob("mech-gpu-*/example-polybench_qualification.json"))
    compilations = libraries(driver_recipe)
    candidate_gpu = compilations["mech_gpu"]
    assert candidate_gpu.stem.removeprefix("libmech_gpu-") == gpu_recipe.parent.name.removeprefix("mech-gpu-")
    worker = ROOT / "typed-driver.rs"
    assert worker.is_file()
    for role, lib, commit in [("accepted", rlib, BASELINE), ("candidate", candidate_gpu, CANDIDATE)]:
        folder = ROOT / (role + "-compiler")
        folder.mkdir(exist_ok=True)
        externs = {**compilations, "mech_gpu": lib}
        command = ["rustc", "--crate-name", "polybench_qualification", "--edition=2024", "-C",
                   "opt-level=3", "-L", f"dependency={DEPS}", *args_for(externs), str(worker),
                   "-o", str(folder / "candidate-driver")]
        write(folder / "driver-link.json", command)
        subprocess.run(command, cwd=folder, check=True)
        (folder / "commit").write_text(commit + "\n")
        print(role, commit, flush=True)


if __name__ == "__main__":
    build()
