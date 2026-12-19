#!/usr/bin/env python3
"""Instrument only a disposable source copy. Compare its on-state to the untouched driver."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "hosts/gpu/src"
GATES = {
    "paired": ("codegen/numeric_phase_paired_cells.rs", "impl Run {", "None"),
    "prefix": ("prepare/numeric_map_dots/row_prefix.rs", "impl RowPrefix {", "None"),
    "windows": ("prepare/numeric_map_dots/cells.rs", "impl FixedCellWindows {", "None"),
    "row_run": ("codegen/numeric_row_runs.rs", "impl RowRun {", "None"),
    "reduction": ("prepare/numeric_phase/projection_consumers.rs", "impl ReductionGroup {", "None"),
    "stencil": ("codegen/numeric_map_dots/cells/stencil_pair.rs", "impl StencilPair {", "None"),
    "selection": ("codegen/numeric_conditional_folds.rs", "fn derive(", "Vec::new()"),
}


def prepare(directory):
    tree = directory / "src"
    shutil.copytree(SOURCE, tree)
    for name, (relative, marker, empty) in GATES.items():
        path = tree / "native_artifact/program" / relative
        source = path.read_text()
        if source.count(marker) != 1:
            raise ValueError(marker)
        signature = "-> " + ("Option<Self>" if empty == "None" else "Vec<Self>") + " {"
        site = source.index(signature, source.index(marker)) + len(signature)
        condition = ('\n        if std::env::var("ABLATE_PROOF").as_deref() == Ok("'
                     + name + '") { return ' + empty + '; }')
        path.write_text(source[:site] + condition + source[site:])
    for file, marker in (
        ("codegen/numeric_product_gram.rs", 'let wide = cfg!(target_arch = "aarch64")'),
        ("compact/selected_gram.rs", 'if cfg!(target_arch = "aarch64") { 4 }'),
    ):
        path = tree / "native_artifact/program" / file
        source = path.read_text()
        if source.count(marker) != 1:
            raise ValueError(marker)
        expr = 'cfg!(target_arch = "aarch64")'
        path.write_text(source.replace(marker,marker.replace(expr,
            expr + ' && std::env::var("ABLATE_PROOF").as_deref() != Ok("wide")')))
    return tree


def wrap_rustc(args):
    # Other units and all host code are compiled unchanged. Cargo checks
    # dependencies against the actual filenames in the temporary source.
    if "--crate-name" in args and args[args.index("--crate-name")+1] == "mech_gpu":
        i, = (i for i, arg in enumerate(args)
              if arg.endswith("lib.rs") and Path(arg).resolve() == SOURCE / "lib.rs")
        args[i] = str(Path(os.environ["TRANSFER_GPU_TREE"]) / "lib.rs")
    os.execvp(args[0], args)


def build(output, target):
    # Use a dedicated local target. Remove the GPU build at both edges so
    # neither cached ordinary code nor a diagnostic can leak into the other.
    if output.exists() or target == ROOT / "target":
        raise ValueError("supply a new driver path and an isolated target directory")
    with tempfile.TemporaryDirectory() as temp:
        tree = prepare(Path(temp))
        env = dict(os.environ, CARGO_TARGET_DIR=str(target), TRANSFER_GPU_TREE=str(tree),
                   RUSTC_WRAPPER=str(Path(__file__).resolve()))
        clean = ["cargo", "clean", "--release", "-p", "mech-gpu"]
        subprocess.run(clean, cwd=ROOT, env=env, check=True)
        try:
            subprocess.run(["cargo", "build", "--release", "-p", "mech-gpu", "--features",
                            "canonical-native-program,jit", "--example", "polybench_qualification"],
                           cwd=ROOT, env=env, check=True)
            shutil.copy2(target / "release/examples/polybench_qualification", output)
        finally:
            subprocess.run(clean, cwd=ROOT, env=env, check=True)


if __name__ == "__main__":
    if "TRANSFER_GPU_TREE" in os.environ:
        wrap_rustc(sys.argv[1:])
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("target", type=Path)
    args = parser.parse_args()
    build(args.output.resolve(), args.target.resolve())
