"""Verify exact output, heap counters, and executed dot-loop instructions."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import struct
import tarfile

root = Path(__file__).resolve().parent
read = lambda path: json.loads(path.read_bytes())
sha = lambda data: hashlib.sha256(data).hexdigest()


def native_word(image, address):
    at = 32
    for _ in range(struct.unpack_from("<I", image, 16)[0]):
        kind, size = struct.unpack_from("<II", image, at)
        if kind == 0x19:
            nsects = struct.unpack_from("<I", image, at + 64)[0]
            for number in range(nsects):
                section = at + 72 + 80 * number
                if image[section:section + 16].split(b"\0")[0] != b"__text":
                    continue
                start, length, offset = struct.unpack_from("<QQI", image, section + 32)
                if start <= address and address + 4 <= start + length:
                    return struct.unpack_from("<I", image, offset + address - start)[0]
        at += size
    raise AssertionError(f"Unmapped Object PC {address:#x}")


def verify_dot(raw, evidence):
    totals = {}
    for name, variants in evidence["dot"].items():
        scopes = {}
        for role, forms in variants.items():
            assert forms["original"] == forms["decoded"]
            for form, scout in forms.items():
                prefix = f"dot/{name}/{role}/{form}/"
                obj = raw(prefix + "entry.o")
                count = json.loads(raw(prefix + "counts.json"))
                assert sha(obj) == scout["object"] == count["object_sha256"]
                assert sha(raw(prefix + "worker")) == scout["scored_worker"] == count["unmodified_worker_sha256"]
                assert sha(raw(prefix + "counted")) == count["instrumented_worker_sha256"]
                stdout = raw(prefix + "counted.stdout")
                assert sha(stdout) == count["full_output_sha256"] == scout["output"]
                assert stdout == raw(prefix + "call.stdout")
                marks = dict((int(i), int(n)) for i, n in re.findall(rb"site (\d+) (\d+)", raw(prefix + "counted.stderr")))
                assert len(marks) == len(count["sites"])
                sites = {}
                traced = Counter()
                for i, row in enumerate(count["sites"]):
                    pc, op, hits = row["object_offset"], row["op"], row["hits_per_call"]
                    assert native_word(obj, pc) == row["word"]
                    assert marks[i] == row["hits_two_calls"] == 2 * hits
                    sites[pc] = row
                    if op in {"mul", "madd"}:
                        traced["function_integer_multiplies"] += hits
                    if op.startswith("fmul"):
                        traced["function_floating_multiplies"] += hits
                for loop in scout["reach"]:
                    hits = sites[loop["last_arithmetic"]]["hits_per_call"]
                    assert hits == loop["iterations"] and hits > 0
                    traced["dot_latch_executions"] += hits
                    for pc in loop["body_pcs"]:
                        if pc not in sites:
                            continue
                        row = sites[pc]
                        if row["op"] in {"mul", "madd"}:
                            traced["dot_integer_multiplies"] += row["hits_per_call"]
                        if row["op"].startswith("fmul"):
                            traced["dot_floating_multiplies"] += row["hits_per_call"]
                assert {key: traced[key] for key in scout["totals"]} == scout["totals"]
            scopes[role] = forms["original"]["totals"]
        a, b = scopes["A"], scopes["B"]
        assert variants["A"]["original"]["output"] == variants["B"]["original"]["output"]
        assert a["dot_latch_executions"] == b["dot_latch_executions"]
        assert a["dot_integer_multiplies"] > 0 == b["dot_integer_multiplies"]
        assert a["function_floating_multiplies"] == b["function_floating_multiplies"]
        totals[name] = [a["dot_integer_multiplies"], b["dot_integer_multiplies"],
                        a["dot_latch_executions"], b["dot_latch_executions"]]
    return totals


if __name__ == "__main__":
    evidence = read(root/"qualification.json")
    with tarfile.open(root/"raw.tar.gz") as bundle:
        members = bundle.getmembers()
        assert len(members) == len(evidence["members"]) and all(m.isfile() for m in members)
        data = {member.name: bundle.extractfile(member).read() for member in members}
        assert {name: sha(value) for name, value in data.items()} == evidence["members"]
        print("Verified full live-outs, original and decoded opcodes, and per-call dot counts", verify_dot(data.__getitem__, evidence))
