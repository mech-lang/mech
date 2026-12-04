#!/usr/bin/env python3
"""Verify the archived actors, raw process results and component statistics."""

from hashlib import file_digest, sha256
from math import prod, sqrt
from pathlib import Path
from random import Random
from statistics import median
import json
import runpy
import struct
import tarfile
import tempfile


def read(path):
    return json.loads(path.read_bytes())


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def candidate_ratio_interval(campaigns, lane, case, seed):
    phases = []
    for campaign in campaigns:
        records = [dict() for _ in range(24)]
        path = campaign / ("confirm-" + lane) / "observations.jsonl"
        for line in path.read_text().splitlines():
            row = json.loads(line)
            if row["case"] == case:
                records[row["block"]][row["actor"]] = row["seconds"]
        assert all(set(record) == set("ABC") for record in records)
        phases.append(records)

    def ratio(records):
        return median(row["B"] for row in records) / median(row["C"] for row in records)

    rng = Random(seed)
    values = []
    for _ in range(20000):
        ratios = [
            ratio([phase[i + rng.randrange(6)] for i in range(0, 24, 6) for _ in range(6)])
            for phase in phases
        ]
        values.append(sqrt(prod(ratios)) if len(phases) == 2 else prod(ratios) ** (1 / len(phases)))
    values.sort()
    return [values[499], values[19499]]


def text_section(path):
    image = path.read_bytes()
    position = 32
    assert struct.unpack_from("<I", image)[0] == 0xFEEDFACF
    for _ in range(struct.unpack_from("<I", image, 16)[0]):
        kind, size = struct.unpack_from("<II", image, position)
        if kind == 0x19:
            sections, = struct.unpack_from("<I", image, position + 64)
            for index in range(sections):
                at = position + 72 + 80 * index
                section, segment, start, length, offset = struct.unpack_from("<16s16sQQI", image, at)
                if section.rstrip(bytes(1)) == b"__text" and segment.rstrip(bytes(1)) == b"__TEXT":
                    return start, image[offset:offset + length]
        position += size
    raise ValueError(f"No Mach-O text section in {path}")


def verify_diagnostic(products):
    bodies = read(products / "bodies.json")
    for lane in ("whole", "entry"):
        path = products / lane
        roles = read(path / "actors.json")
        for name, actor in roles["production"].items():
            assert digest(path / name) == actor["sha256"]
        linked = roles["relinked"]
        images = {name: text_section(path / name) for name in linked}
        for name, actor in linked.items():
            assert digest(path / name) == actor["worker_sha256"]
        sizes = {label: bodies[actor["body"]]["bytes"] for label, actor in linked.items()}
        seat = max(sizes, key=sizes.__getitem__)
        base, original = images[seat]
        original_role = linked[seat]["seat"]
        assert (base, original) == text_section(path / original_role)
        offset = int(linked[seat]["address"], 16) - base
        for label, actor in linked.items():
            address, image = images[label]
            assert base == address and int(actor["address"], 16) - address == offset
            assert original[:offset] == image[:offset]
            assert original[offset + sizes[seat]:] == image[offset + sizes[seat]:]
            assert sha256(image[offset:offset + sizes[label]]).hexdigest() == bodies[actor["body"]]["sha256"]
        rows = [json.loads(line)["seconds"] for line in (path / "raw.jsonl").read_text().splitlines()]
        controls = {key: median(row[key] for row in rows) for key in rows[0]}
        for key, score in read(path / "result.json").items():
            a, b = key.split("-")
            assert score["previous_ratio"] == controls[a] / controls["C"]
            assert score["current_ratio"] == controls[b] / controls["C"]
            assert score["speedup_percent"] == 100 * (controls[a] / controls[b] - 1)
    print("Verified same-address 2mm comparison", products.name)


def verify(directory):
    with tempfile.TemporaryDirectory(prefix="polybench-short-products-") as tmp:
        root = Path(tmp)
        with tarfile.open(directory / "evidence.tar.gz") as archive:
            archive.extractall(root, filter="data")
        manifest = read(root / "files.json")
        assert all(digest(root / name) == expected for name, expected in manifest.items())

        for name in read(root / "trials.json"):
            trial = root / name
            pooled = read(trial / (name + "-pooled-confirmations.json"))
            baseline = read(trial / "full-scope.json")
            assert baseline["qualified_programs"] == 30
            assert baseline["changes_by_set"]["holdout"] == []
            recheck = tuple(trial / f"comparison-{i}" for i in range(1, len(pooled["whole"]["campaigns"]) + 1))
            for phase in recheck:
                runpy.run_path(str(phase / "verify.py"))["verify"](phase)
            for lane, record in pooled.items():
                for case, result in record["cases"].items():
                    if case == "geomean":
                        continue
                    candidate = candidate_ratio_interval(recheck, lane, case, f"{name}-{lane}-{case}")
                    assert result["candidate_to_c_interval95"] == candidate
            print("Verified", name)
        for comparison in sorted((root / "diagnostics").iterdir()):
            verify_diagnostic(comparison)


if __name__ == "__main__":
    verify(Path(__file__).resolve().parent)
