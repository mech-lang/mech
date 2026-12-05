import argparse
import hashlib
import json
from pathlib import Path
from runpy import run_path
import shutil
import struct
import subprocess

HERE = Path(__file__).resolve().parent
repository = next((parent for parent in HERE.parents if (parent/"scripts/qualify-polybench-compact-call.py").is_file()), None)
inputs = json.loads((HERE/"inputs.json").read_text())
parser = argparse.ArgumentParser()
parser.add_argument("driver", type=Path)
parser.add_argument("destination", type=Path)
parser.add_argument("--expected", choices=("reference", "mismatch", "correct"), required=True)
parser.add_argument("--repo", type=Path, default=repository)
args = parser.parse_args()
if args.repo is None:
    parser.error("--repo is required outside the Mech checkout")
REPO = args.repo.resolve()
RUNTIME = REPO/"hosts/gpu/src/native_artifact/compact_runtime"
link = run_path(str(REPO/"scripts/qualify-polybench-compact-call.py"))["compact_runtime_link"]
dest = args.destination.resolve()
dest.mkdir()

def words(values):
    return [struct.unpack("=Q", struct.pack("=d", x))[0] for x in values]

def matrix(port):
    data = inputs[port]
    _, columns = data["shape"]
    cells = data["values"]
    return [cells[at:at+columns] for at in range(0, len(cells), columns)]

def product(a, c):
    result = []
    for row in a:
        output = []
        for column in zip(*c):
            value = 0.0
            for left, right in zip(row, column):
                value += left * right
            output.append(value)
        result.append(output)
    return result

alpha, beta = inputs["alpha"], inputs["beta"]
scratch = [[alpha * cell + extra for cell, extra in zip(a, c)]
    for a, c in zip(product(matrix("A"), matrix("B")), matrix("E"))]
expected = words([cell + beta * bias
    for a, c in zip(product(scratch, matrix("C")), matrix("D"))
    for cell, bias in zip(a, c)])
report = {}

for form, mode in (("original", "emit-compact"), ("decoded", "emit-compact-decoded")):
    work = dest/form
    work.mkdir()
    obj = work/"entry.o"
    subprocess.run([args.driver.resolve(), HERE/"bias.mec", HERE/"inputs.json","0", f"{mode}={obj}"], check=True)
    metadata = json.loads((work/"entry.metadata.json").read_text())
    selected = metadata["automatic_matrix_storage"]
    assert selected["selected"]
    if args.expected != "reference":
        assert selected.get("specialized_matrix_shapes"), (form, selected.keys())
    fields = []
    arguments = ["matrix-bias"]
    for entry in metadata["inputs"]:
        name = entry["name"]
        if name.startswith("mech-source-input-"):
            name = bytes.fromhex(name.removeprefix("mech-source-input-")).decode()
        value = inputs[name]
        matrix_field = isinstance(value, dict)
        fields.append(f"({entry['input_offset']}, {str(matrix_field).lower()})")
        if matrix_field:
            arguments.extend(map(str, value["shape"]))
            arguments.extend(f"{word:016x}" for word in words(value["values"]))
        else:
            arguments.append(f"{words([value])[0]:016x}")
    (work/"layout.rs").write_text(
        f"const INPUT_WORDS: usize = {metadata['input_words']};\n"
        f"const INPUTS: [(usize, bool); {len(fields)}] = [{', '.join(fields)}];\n")
    shutil.copyfile(HERE/"edge-host.rs", work/"main.rs")
    shutil.copytree(RUNTIME, work/"compact_runtime")
    cmd = ["rustc", "--edition=2024", "-C","opt-level=2","-C","panic=abort",
        "-C","link-arg=entry.o","main.rs","-o","worker"]
    subprocess.run(link(cmd, obj), cwd=work, check=True)
    data = (" ".join(arguments)+"\n").encode()
    modes = {}
    for label, limits in (("system", []), ("bounded", ["32768","12"]), ("denied", ["64","1"])):
        result = subprocess.run([work/"worker", *limits], input=data, cwd=work, capture_output=True)
        (work/f"{label}.stdout").write_bytes(result.stdout)
        (work/f"{label}.stderr").write_bytes(result.stderr)
        output = [line.split() for line in result.stdout.decode().splitlines()]
        status = next(row[2:] for row in output if row[0] == "status")
        returned = [row[4:] for row in output if row[0] == "out"]
        if label == "denied":
            assert not returned and int(status[0]) != 0 and result.returncode == 0
            difference = None
        else:
            assert int(status[0]) == 0 and len(returned) == 1, (form, label, status)
            actual = [int(word, 16) for word in returned[0]]
            assert len(actual) == len(expected)
            difference = sum(a != c for a, c in zip(actual, expected))
            if args.expected == "mismatch":
                assert difference > 0 and (result.returncode != 0) == (label == "system"), (form, label, difference)
            else:
                assert difference == 0 and result.returncode == 0, (form, label, difference)
        modes[label] = {
            "status": list(map(int,status)), "different_output_words": difference,
            "stdout_sha256": hashlib.sha256(result.stdout).hexdigest(),
        }
    report[form] = {
        "specialized": bool(selected.get("specialized_matrix_shapes")),
        "object_sha256": metadata["object_sha256"], "modes": modes,
    }
(dest/"receipt.json").write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps(report))
