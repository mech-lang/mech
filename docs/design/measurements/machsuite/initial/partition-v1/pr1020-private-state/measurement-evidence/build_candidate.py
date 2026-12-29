from pathlib import Path
import json
import os
import subprocess
import sys

ROOT = Path(__file__).resolve().parent
GPU = Path("./mech") / "hosts/gpu"
FROZEN = Path("./scratch/libm/target/release")
DRIVER = Path("./scratch/partition")
FINGERPRINTS = FROZEN / ".fingerprint"

def deps_for(stamp):
    stamp = FINGERPRINTS / ("mech-gpu-" + stamp)
    result = {}
    for _, crate, _, checksum in json.loads(next(stamp.glob("*.json")).read_text())["deps"]:
        key = checksum.to_bytes(8, "little").hex()
        [dep] = [p for p in FINGERPRINTS.glob("*/lib-" + crate) if p.read_text().strip() == key]
        result[crate] = FROZEN / "deps" / f"lib{crate}-{dep.parent.name.rsplit('-', 1)[-1]}.rlib"
        assert result[crate].is_file()
    return result

def externs(deps):
    return [arg for name, path in deps.items() for arg in ("--extern", f"{name}={path}")]

def build(test=False):
    stamp = "29572f7af7226a35"
    lib = ROOT / "libmech_gpu.rlib"
    linked = json.loads((DRIVER / "driver-link.json").read_text())
    deps = deps_for("a8e2b0aa23bdff3a" if test else stamp)
    deps.pop("mech_gpu", None)
    features = json.loads(next((FINGERPRINTS / ("mech-gpu-" + stamp)).glob("*.json")).read_text())["features"]
    flags = [arg for name in json.loads(features) for arg in ("--cfg", f'feature="{name}"')]
    destination = ROOT / "compact-tests" if test else lib
    env = {**os.environ, "CARGO_PKG_VERSION": "0.3.5", "CARGO_MANIFEST_DIR": str(GPU), "RUSTC_BOOTSTRAP": "1"}
    cmd = ["rustc", "--crate-name", "mech_gpu", "--edition=2024", "-D", "warnings",
           * (["--test"] if test else ["--crate-type", "rlib"]),
           "-C", "opt-level=3", "-C", "embed-bitcode=no",
           "-C", "metadata=machsuite_tail_payload_v1", "-L", f"dependency={FROZEN / 'deps'}",
           *flags, *externs(deps), str(GPU / "src/lib.rs"), "-o", str(destination)]
    (ROOT / ("test-command.json" if test else "build-command.json")).write_text(json.dumps(cmd,indent=2)+"\n")
    subprocess.run(cmd, env=env, cwd=GPU, check=True)
    if test:
        return
    for i, arg in enumerate(linked):
        if arg.startswith("mech_gpu="):
            linked[i] = f"mech_gpu={lib}"
    linked[-1] = str(ROOT / "candidate-driver")
    (ROOT / "driver-link.json").write_text(json.dumps(linked,indent=2)+"\n")
    subprocess.run(linked, cwd=ROOT, check=True)

if __name__ == "__main__":
    build("--test" in sys.argv)
