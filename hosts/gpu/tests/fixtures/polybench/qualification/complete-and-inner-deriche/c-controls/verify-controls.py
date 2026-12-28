#!/usr/bin/env python3
"""Verify the portable suite against both complete and inner strict C binaries and all recorded words."""

import argparse
import hashlib
import json
import tarfile
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def verify(base):
    data = json.loads((base / "index.json").read_bytes())
    assert data["complete"] and data["calls_timed"] == 0 and len(data["cases"]) == 30
    manifest = json.loads((base / "files.json").read_bytes())
    assert all(
        sha((base / name).read_bytes()) == digest for name, digest in manifest.items()
    )
    arc = data["actor_archive"]
    assert sha((base / arc["path"]).read_bytes()) == arc["sha256"]
    rebuilding = json.loads((base / "requalification.json").read_bytes())
    assert rebuilding["calls_timed"] == 0 and len(rebuilding["cases"]) == len(
        data["cases"]
    )
    total = 0
    with tarfile.open(base / arc["path"]) as package:
        for case, row in data["cases"].items():
            files = {}
            for key in ("control", "strict_kernel", "qualification"):
                item = row[key]
                files[key] = package.extractfile(item["path"]).read()
                assert sha(files[key]) == item["sha256"]
            dossier = json.loads(files["qualification"])
            rebuilt = rebuilding["cases"][case]
            assert dossier["source_sha256"] == rebuilt["control_source_sha256"]
            assert (
                dossier["control_sha256"]
                == rebuilt["control_sha256"]
                == row["control"]["sha256"]
            )
            assert dossier["strict_kernel_sha256"] == row["strict_kernel"]["sha256"]
            assert (
                sha(package.extractfile(case + "/control.c").read())
                == dossier["source_sha256"]
            )
            canonical = package.extractfile(case + "/reference.bits").read()
            assert (
                sha(canonical)
                == dossier["comparison"]["reference_sha256"]
                == rebuilt["reference_sha256"]
            )
            assert dossier["calls"] == row["calls"] and dossier["calls_timed"] == 0
            for log in [
                "check.stdout",
                *(["poison.stdout"] if dossier["private_poison_qualification"] else []),
            ]:
                std = package.extractfile(case + "/" + log).read().decode()
                assert "sample " not in std
                calls = std.split("call ")[1:]
                assert len(calls) == 2
                for label, text in zip(("warm", "actual"), calls, strict=True):
                    lines = text.splitlines()
                    assert lines[0] == label + " 0 0"
                    bits = b"".join(
                        bytes.fromhex(x[5:]) for x in lines if x.startswith("word ")
                    )
                    shapes = [
                        [int(v) for v in x.split()[1:]]
                        for x in lines
                        if x.startswith("shape ")
                    ]
                    assert bits == canonical and shapes == row["visible_shapes"]
                    assert (
                        sum(a * b for a, b in shapes)
                        == row["calls"][label]["cells"]
                        == len(bits) // 8
                    )
                    assert sha(bits) == row["calls"][label]["liveout_sha256"]
            total += len(canonical) // 8
    print(
        f"Verified 30 complete and 30 inner actors, rebuilt source/binary fingerprints, and {total:,} live-out cells."
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "path", nargs="?", type=Path, default=Path(__file__).resolve().parent
    )
    verify(parser.parse_args().path)
