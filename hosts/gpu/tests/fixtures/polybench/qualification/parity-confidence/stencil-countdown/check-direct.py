import hashlib
import json
import re
import runpy
import shutil
import struct
import subprocess
import sys
from pathlib import Path

trial, previous = (Path(arg).resolve() for arg in sys.argv[1:3])
repo = Path.cwd()
common = runpy.run_path(str(repo / "scripts/qualify-polybench-compact-call.py"))
root = trial / "direct-witnesses"
root.mkdir()
results = {}

def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def matrix_literal(values):
    return "&[" + ", ".join(f"0x{struct.unpack('=Q', struct.pack('=d', x))[0]:016x}" for x in values) + "]"

for name in ("jacobi-1d", "1x16", "1x18", "1x26", "9x1", "12x1-repeated-consumer"):
    shapes = {}
    for form, emit in (("original", "emit-compact"), ("decoded", "emit-compact-decoded")):
        output = root / name / form
        output.mkdir(parents=True)
        obj = output / "entry.o"
        if name == "jacobi-1d":
            directory = trial / ("entry" if (trial/"entry").exists() else "entry-jacobi-1d") / name / form
            for file in ("entry.o", "entry.metadata.json", "packets.rs"):
                shutil.copyfile(directory/file, output/file)
            factors = [0.33333, 0.33333]
        else:
            shape = previous / "alternate-vectors" / name
            with (output/"emit.log").open("wb") as log:
                subprocess.run([trial/"compiler", shape/"stencil.mec", shape/"inputs.json", "0",
                                f"{emit}={obj}"], stdout=log, stderr=log, check=True)
            factors = [0.25, 0.125]
        meta = json.loads((output/"entry.metadata.json").read_text())
        assert sha(obj) == meta["object_sha256"]
        direct = meta.get("shadow_entry", {}).get("ordinary_entry", {}).get("direct_results")
        if name in ("9x1", "12x1-repeated-consumer"):
            assert direct is None, (name, form)
            shapes[form] = {"object_sha256": sha(obj), "direct": False}
            print(name, form, "ordinary entry", flush=True)
            continue
        assert direct["symbol"] == "mech_compact_f64_group_into_v1", (name, form)
        if name != "jacobi-1d":
            config = json.loads((shape/"inputs.json").read_text())
            ports = {bytes.fromhex(leaf["name"].removeprefix("mech-source-input-")).decode():
                     leaf["input_offset"] for leaf in meta["inputs"]}
            arrays = []
            for key in ("A", "B"):
                matrix = config[key]
                rows, columns = matrix["shape"]
                arrays.append(f'({ports[key]}, {rows}, {columns}, {matrix_literal(matrix["values"])})')
            (output/"packets.rs").write_text(
                f'const INPUT_WORDS: usize = {meta["input_words"]};\n'
                f'const SCALARS: &[(usize, u64)] = &[({ports["n"]}, 0), ({ports["tsteps"]}, 0)];\n'
                + "const MATRICES: &[(usize, u64, u64, &[u64])] = &[" + ", ".join(arrays) + "];\n"
            )
        shutil.copyfile(trial/"direct-witness.rs", output/"main.rs")
        (output/"factors.rs").write_text(f"const FACTORS: [f64; 2] = {factors};\n")
        (output/"compact_runtime").symlink_to(repo/"hosts/gpu/src/native_artifact/compact_runtime")
        command = ["rustc", "--edition=2024", "-C", "opt-level=2", "-C", "panic=abort",
                   "-C", "link-arg=entry.o", "main.rs", "-o", "witness"]
        with (output/"link.log").open("wb") as log:
            subprocess.run(common["compact_runtime_link"](command, obj), cwd=output, stdout=log,
                           stderr=log, check=True)
        checks = subprocess.check_output([output/"witness"], text=True)
        (output/"checks.stdout").write_text(checks)
        assert checks.count("success ") == 8 and checks.count("refused ") == 15
        disassembly = subprocess.check_output(
            ["xcrun", "llvm-objdump", "--disassemble-symbols=_" + direct["symbol"],
             "--no-show-raw-insn", obj], text=True,
        )
        (output/"direct.s").write_text(disassembly)
        called = re.findall(r"^\s*[0-9a-f]+:\s+(?:bl|blr)\s+.*$", disassembly, flags=re.M)
        if name == "jacobi-1d":
            assert direct["inlined_private_phase"] and direct["forwarded_phase_input_words"] == 7
            assert not called, called
        shapes[form] = {"object_sha256": sha(obj), "direct": True, "entry": direct,
                        "native_call_instructions": len(called), "checks": checks.splitlines(),
                        "witness_sha256": sha(output/"witness")}
        print(name, form, "exact direct results and untouched rejected destinations", flush=True)
    results[name] = shapes
(root/"qualification.json").write_text(json.dumps(results, indent=2) + "\n")
