#!/usr/bin/env python3
"""Build a diagnostic driver in a disposable checkout of the published revision.

No switch is installed in the shipping compiler. The guards are evaluated
while deriving plans, before emitting object code. A no-disable control must
match the unmodified driver for every emitted object.
"""
import argparse
from pathlib import Path
import subprocess
import os

FROZEN = "38373ecb6ea23a8856168c5e5904cca962b362b3"
PROGRAM = Path("hosts/gpu/src/native_artifact/program")
GATES = {
    "row": ("codegen/numeric_phase_paired_solve.rs", "impl Solve {", "None"),
    "projection": ("prepare/numeric_phase/projection_consumers.rs", "impl ProjectionConsumers {", "None"),
    "connected": ("compact/connected_outer_products.rs", "fn derive_all(", "Vec::new()"),
    "reflected": ("prepare/numeric_phase/paired_maps.rs", "impl Recipe {", "None"),
    "stencil": ("codegen/numeric_map_dots/cells/stencil_pair.rs", "impl StencilPair {", "None"),
    "selection": ("codegen/numeric_conditional_folds.rs", "fn derive(", "Vec::new()"),
}


def build(checkout, output, target):
    git = lambda *args: subprocess.check_output(["git", *args], cwd=checkout, text=True).strip()
    if git("rev-parse", "HEAD") != FROZEN or git("status", "--porcelain", "--untracked-files=no"):
        raise ValueError("expected clean tracked files at " + FROZEN)
    if subprocess.run(["git", "symbolic-ref", "-q", "HEAD"], cwd=checkout).returncode == 0:
        raise ValueError("use a detached checkout")
    originals = {}
    try:
        for feature, (relative, marker, empty) in GATES.items():
            path = checkout / PROGRAM / relative
            source = originals[path] = path.read_text()
            if source.count(marker) != 1:
                raise ValueError(marker)
            start = source.index(marker)
            signature = "-> " + ("Option<Self>" if empty == "None" else "Vec<Self>") + " {"
            site = source.index(signature, start) + len(signature)
            guard = ('\n        if std::env::var("ABLATE_PROOF").is_ok_and(|s| '
                     f's == "all" || s == "{feature}") {{ return {empty}; }}')
            path.write_text(source[:site] + guard + source[site:])
        subprocess.run(["cargo", "build", "--release", "-p", "mech-gpu", "--features",
                        "canonical-native-program,jit", "--example", "polybench_qualification"],
                       cwd=checkout, env=dict(os.environ, CARGO_TARGET_DIR=str(target)), check=True)
        import shutil
        shutil.copy2(target / "release/examples/polybench_qualification", output)
    finally:
        for path, original in originals.items():
            path.write_text(original)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("checkout", "output", "target"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    build(args.checkout.resolve(), args.output.resolve(), args.target.resolve())
