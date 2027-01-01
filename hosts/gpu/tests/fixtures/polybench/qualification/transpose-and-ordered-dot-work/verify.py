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
        assert a["dot_latch_executions"] == 2 * b["dot_latch_executions"]
        assert a["dot_integer_multiplies"] > 0 == b["dot_integer_multiplies"]
        assert a["function_floating_multiplies"] == b["function_floating_multiplies"]
        totals[name] = [a["dot_integer_multiplies"], b["dot_integer_multiplies"],
                        a["dot_latch_executions"], b["dot_latch_executions"]]
    return totals


def verify_transposes(raw, evidence):
    outputs = []
    observed = 0
    for role, record in evidence["deriche"].items():
        sites = [193, 194, 358, 359]
        for form in ("original", "decoded"):
            for lane in ("score", "work"):
                prefix = f"deriche/{role}/{form}-{lane}/"
                stdout = raw(prefix + "run.stdout").splitlines()
                assert sum(line.startswith(b"f64 ") for line in stdout) == 4096
                outputs.append(stdout[:-1])
                actor = record["cases"]["deriche"][form + "-" + lane]
                assert sha(raw(prefix + "entry.o")) == actor["object_sha256"]
                assert sha(raw(prefix + "worker")) == actor["worker_sha256"]
                trace = raw(prefix + "run.stderr").splitlines()
                total = [row.split()[1:] for row in trace if row.startswith(b"heap_totals ")]
                assert len(total) == 1
                assert list(map(int, total[0][:2])) == ([6, 196608] if role == "A" else [2, 65536])
                if lane == "work":
                    work = {int(row.split()[1]): list(map(int, row.split()[2:])) for row in trace
                            if row.startswith(b"work ") and row.split()[1] != b"none"}
                    for site in sites:
                        wanted = (1, 32768, 4096, 0) if role == "A" else (0, 0, 0, 1)
                        assert tuple(work[site][i] for i in (0, 1, 5, 6)) == wanted
    assert all(words == outputs[0] for words in outputs)
    for stem, forms in evidence["witness"]["A"].items():
        paths = [f"witness/{r}/{stem}/" for r in ("A", "B")]
        other = evidence["witness"]["B"][stem]
        assert other["cases"] == forms["cases"]
        assert sha(raw(paths[0] + "entry.o")) == forms["object"]
        assert sha(raw(paths[1] + "entry.o")) == other["object"]
        files = [name.removeprefix(paths[0]) for name in evidence["members"]
                 if name.startswith(paths[0]) and (name.endswith("/ordinary.stdout") or "/bounded-" in name and name.endswith(".stdout"))]
        assert files
        for name in files:
            a, b = (raw(prefix + name).splitlines() for prefix in paths)
            if name.startswith("bounded-"):
                assert a == b
            else:
                user_output = lambda rows: [row for row in rows if row.startswith((b"out ", b"status "))]
                assert user_output(a) == user_output(b)
        observed += forms["cases"]
    assert observed == 186
    return observed


def main():
    evidence = read(root/"qualification.json")
    with tarfile.open(root/"raw.tar.gz") as bundle:
        members = bundle.getmembers()
        assert len(members) == len(evidence["members"])
        assert all(member.isfile() for member in members)
        data = {member.name: bundle.extractfile(member).read() for member in members}
        assert {name: sha(value) for name, value in data.items()} == evidence["members"]
        raw = data.__getitem__
        for name, files in evidence["strict_c"].items():
            for kind, digest in files.items():
                assert sha(raw(f"strict/{name}/{kind}")) == digest
        print("Verified per-call dot multiplies and latch counts", verify_dot(raw, evidence))
        print("Verified Deriche's 4096 words, four eliminated transposes, and", verify_transposes(raw, evidence), "matched native scenarios.")


if __name__ == "__main__":
    main()
