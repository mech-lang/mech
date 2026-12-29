from pathlib import Path
import json
import subprocess
import sys

stem = sys.argv[1]
build = [json.loads(line) for line in Path(stem + "-build.jsonl").open()]
deps = ("cranelift_codegen", "cranelift_frontend", "cranelift_jit", "cranelift_module")
libraries = {}
for row in build:
    target = row.get("target", {}).get("name")
    if target in deps:
        [library] = [Path(file) for file in row["filenames"] if file.endswith(".rlib")]
        libraries[target] = library
assert set(libraries) == set(deps)
parents = {str(path.parent) for path in libraries.values()}
assert len(parents) == 1
proc = Path(stem + "-store-witness").resolve()
flags = [flag for name, lib in libraries.items() for flag in ("--extern", f"{name}={lib}")]
subprocess.run(["rustc", "--edition", "2024", "-O", "-L", f"dependency={parents.pop()}",
                *flags, "interleaved-widened-stores-witness.rs", "-o", str(proc)], check=True)
subprocess.run([proc], check=True)
