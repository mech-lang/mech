"""Verify the two-stage compiler's source work and bitwise results from linked executions."""
import hashlib
import json
from pathlib import Path
import tarfile

root = Path(__file__).resolve().parent
with tarfile.open(root / "observations.tar.gz") as evidence:
    def raw(path):
        return evidence.extractfile(path).read()

    def tree(path):
        return json.loads(raw(path))

    expected = None
    for arm, requests, cumulative, peak, materialized in [
        ("base", 5, 13824, 9216, 1728),
        ("candidate", 1, 3072, 3072, 672),
    ]:
        report = tree(arm + "/report.json")["cases"]["2mm"]
        for form in ("original", "decoded"):
            for mode in ("score", "work"):
                key = form + "-" + mode
                row = report[key]
                path = arm + "/" + key + "/"
                obj = raw(path + "entry.o")
                meta = tree(path + "entry.metadata.json")
                assert hashlib.sha256(obj).hexdigest() == row["object_sha256"] == meta["object_sha256"]
                log = raw(path + "run.stderr").decode().splitlines()
                stats, = (line.split()[1:] for line in log if line.startswith("heap_totals "))
                assert list(map(int, stats)) == [requests, cumulative, 0, 0, 3072, peak]
                if mode == "work":
                    cells = sum(int(line.split()[7]) for line in log if line.startswith("work "))
                    assert cells == materialized
                actual = raw(path + "run.stdout").splitlines()
                assert actual[0] == b"shape 16 24"
                assert actual[-1].split() == [b"OK", b"3072", str(peak).encode(), str(requests).encode()]
                bits = tuple(actual[1:-1])
                assert len(bits) == 384 and all(line.startswith(b"f64 ") for line in bits)
                if expected is None:
                    expected = bits
                assert bits == expected
                route = meta["automatic_matrix_storage"]
                assert route["selected"] == (arm == "candidate")
                if arm == "candidate":
                    assert route["plan"]["scratch_slots"] == 1
                    placements = [step["storage"] for step in route["plan"]["steps"]]
                    cell = "scalar or independent SIMD lanes"
                    assert placements == [cell, {"scratch_slot": 0}, cell, cell, "result"]
                print(f"{arm:9} {key:15} {requests} requests, {cumulative} requested bytes, {len(obj)} Object bytes")
