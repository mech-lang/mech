"""Build both checked entries with schema defaults and run the public C tests."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile


LIB = Path(__file__).resolve().parents[1]


def run_consumer(package, root):
    """Run the C checks and identify which entries supplied an independent terminal lease."""
    caller = root / "consumer"
    subprocess.run([
        "cc", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror",
        "-I" + str(package / "include"), LIB / "tests/production-consumer.c",
        package / "lib/libmechdeflate.a", "-liconv", "-lresolv", "-lz", "-pthread",
        "-o", caller,
    ], check=True)
    levels = json.loads((package / "manifest.json").read_text())["levels"]
    stacks = [levels[level]["module"]["native_stack_bytes"] for level in ("6", "12")]
    output = subprocess.check_output([caller, *map(str, stacks)], text=True)
    print(output, end="")
    return {level for level in (6, 12) if f"level {level} terminal lease verified" in output.splitlines()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compiler", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        config = root / "default.mcfg"
        config.write_text('config := {\n  schema: "mech.compact-compiler-config.v1"\n}\n')
        assembled = root / "mechdeflate_level6.mec"
        assembled.write_bytes(subprocess.check_output([sys.executable, LIB / "assemble-level6.py"]))
        package = root / "package"
        # Neither module may inherit a tuning flag, generated routine name
        # or value selection. Both still use the release compile limits.
        subprocess.run([
            args.compiler.resolve(), "--no-config", "build", LIB / "mechdeflate.mec",
            "--backend", "cranelift", "--emit", "compact-library",
            "--compiler-config", config,
            "--native-compile-limits", LIB / "native-compile-limits.json",
            "--library-docs", LIB / "SOURCE-NOTICES.md", LIB / "CONSUMER.md",
            "--library-default", "12", "--library-entry", "6", assembled,
            config, LIB / "level6-native-compile-limits.json", "--out", package,
        ], check=True)
        if run_consumer(package, root):
            raise ValueError("schema defaults unexpectedly enabled a terminal projection")


if __name__ == "__main__":
    main()
