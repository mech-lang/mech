"""Compare the same ordinary actors with and without their pre-clock cache sweep."""
from hashlib import file_digest
from itertools import permutations
import json
from pathlib import Path
import random
import re
from statistics import median
import struct
import subprocess

HERE = Path(__file__).resolve().parent
PLAN = HERE.parents[1] / "inline-terminal-f64-pair-suite/assembled/plan.json"
ORDER = ("mech", "strict", "mech_no_sweep", "strict_no_sweep")
PATCHES = {
    "entry": {
        "B": (
            (0x1000043E8, 0x940001C6, 0xF9003BFB),  # Save destination as in normal path.
            (0x1000043EC, 0x52810000, 0xAA1A03FB),  # Restore the input register.
            (0x1000043F0, 0x72A04000, ("b", 0x100004470)),
        ),
        "C": ((0x1000035B4, 0x52802000, ("b", 0x1000035EC)),),
    },
    "whole": {
        "B": ((0x100004128, 0x97FFFB4A, 0xD503201F),),
        "C": ((0x1000034C8, 0x52802000, ("b", 0x100003520)),),
    },
}

def sha(path):
    with path.open("rb") as f:
        return file_digest(f, "sha256").hexdigest()

def file_offset(image, address):
    assert struct.unpack_from("<I", image)[0] == 0xFEEDFACF
    offset = 32
    for _ in range(struct.unpack_from("<I", image, 16)[0]):
        cmd, size = struct.unpack_from("<II", image, offset)
        if cmd == 0x19:
            vm, _, file, length = struct.unpack_from("<QQQQ", image, offset + 24)
            if vm <= address < vm + length:
                return file + address - vm
        offset += size
    raise ValueError(hex(address))

def branch(address, target):
    delta = target - address
    assert delta % 4 == 0 and -(1 << 27) <= delta < (1 << 27)
    return 0x14000000 | ((delta // 4) & 0x3FFFFFF)

def patch(original, variants, out):
    image = bytearray(original.read_bytes())
    for address, old, replacement in variants:
        offset = file_offset(image, address)
        assert struct.unpack_from("<I", image, offset)[0] == old
        if isinstance(replacement, tuple):
            replacement = branch(address, replacement[1])
        struct.pack_into("<I", image, offset, replacement)
    out.write_bytes(image)
    out.chmod(0o755)
    subprocess.run(["codesign", "--force", "--sign", "-", out], check=True,
                   capture_output=True)
    subprocess.run(["codesign", "--verify", out], check=True)

def run(argv, clock_format):
    p = subprocess.run(argv, check=True, text=True, capture_output=True)
    if clock_format == "entry_c":
        answer = json.loads(p.stdout)
        return answer["samples_seconds"][0], answer["values"]
    rows = p.stdout.splitlines()
    assert "call warm 0 0" in rows and "call actual 0 0" in rows
    values = [row for row in rows if not row.startswith("sample ")]
    sample, = (float(row.split()[1]) for row in rows if row.startswith("sample "))
    return sample, values

def report(rows, rng):
    def point(data):
        m, c, mn, cn = [median(r["seconds"][k] for r in data) for k in ORDER]
        return {
            "ordinary_mech_over_c": m / c,
            "no_sweep_mech_over_c": mn / cn,
            "mech_ordinary_over_no_sweep": m / mn,
            "strict_ordinary_over_no_sweep": c / cn,
        }
    results = point(rows)
    draws = [point(rng.choices(rows, k=len(rows))) for _ in range(12000)]
    return {key: {"ratio": ratio, "interval95": [
        sorted(row[key] for row in draws)[i] for i in (299, 11699)
    ]} for key, ratio in results.items()}

def main():
    plan = json.loads(PLAN.read_text())
    all_results = {}
    identities = {"frozen_plan_sha256": sha(PLAN), "cases": {}}
    for boundary, variants in PATCHES.items():
        pins = plan["actors"][boundary]["gramschmidt"]
        actors = {}
        for label, arm in zip(ORDER, ("B", "C", "B", "C")):
            argv = pins[arm]["argv"]
            exe = Path(argv[0])
            assert sha(exe) == pins[arm]["sha256"]
            if label.endswith("_no_sweep"):
                out = HERE / f"{boundary}-{label}"
                patch(exe, variants[arm], out)
                exe = out
            actors[label] = [str(exe), *argv[1:]]
        identities["cases"][boundary] = {
            label: {"argv": argv, "sha256": sha(Path(argv[0]))}
            for label, argv in actors.items()
        }
        def execute(label):
            fmt = "entry_c" if boundary == "entry" and label.startswith("strict") else "lines"
            return run(actors[label], fmt)
        expected = {label: execute(label)[1] for label in ORDER[:2]}
        for label in ORDER[2:]:
            assert execute(label)[1] == expected[label.removesuffix("_no_sweep")]
        rng = random.Random(f"ordinary-cache-sweep-diagnostic-{boundary}")
        blocks = list(permutations(ORDER)) * 2
        rng.shuffle(blocks)
        observations = []
        with (HERE / f"{boundary}-cache-observations.jsonl").open("w") as log:
            for index, order in enumerate(blocks):
                seconds = {}
                for label in order:
                    assert sha(Path(actors[label][0])) == identities["cases"][boundary][label]["sha256"]
                    t, value = execute(label)
                    assert value == expected[label.removesuffix("_no_sweep")] and t > 0
                    seconds[label] = t
                row = {"block": index, "order": order, "seconds": seconds}
                observations.append(row)
                print(json.dumps(row), file=log, flush=True)
        all_results[boundary] = report(observations, rng)
        print(boundary, json.dumps(all_results[boundary]), flush=True)
    (HERE / "cache-identities.json").write_text(json.dumps(identities, indent=2) + "\n")
    (HERE / "cache-results.json").write_text(json.dumps(all_results, indent=2) + "\n")

if __name__ == "__main__":
    main()
