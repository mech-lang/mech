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


def verify_diagnostics(root):
    products = root / "diagnostics/2mm"
    bodies = read(products / "bodies.json")
    for lane in ("whole", "entry"):
        path = products / lane
        roles = read(path / "actors.json")
        for name, actor in roles["production"].items():
            assert digest(path / name) == actor["sha256"]
        for name, actor in roles["relinked"].items():
            assert digest(path / name) == actor["worker_sha256"]
        base, native = text_section(path / "native")
        address, previous = text_section(path / "previous")
        assert base == address and (base, native) == text_section(path / "B")
        offset = int(roles["relinked"]["native"]["address"], 16) - base
        size = bodies["B"]["bytes"]
        assert native[:offset] == previous[:offset]
        assert native[offset + size:] == previous[offset + size:]
        for role, label, image in (("A", "previous", previous), ("B", "native", native)):
            size = bodies[role]["bytes"]
            assert roles["relinked"][label]["body"] == role
            assert sha256(image[offset:offset + size]).hexdigest() == bodies[role]["sha256"]
        rows = [json.loads(line)["seconds"] for line in (path / "raw.jsonl").read_text().splitlines()]
        controls = {key: median(row[key] for row in rows) for key in rows[0]}
        for key, score in read(path / "result.json").items():
            a, b = key.split("-")
            assert score["previous_ratio"] == controls[a] / controls["C"]
            assert score["current_ratio"] == controls[b] / controls["C"]
            assert score["speedup_percent"] == 100 * (controls[a] / controls[b] - 1)

    mvt = root / "diagnostics/mvt"
    actors = read(mvt / "actors.json")
    assert digest(mvt / "published-plan.json") == actors["published_plan_sha256"]
    assert digest(mvt / "entry.o") == actors["object_sha256"] == actors["probe_object_sha256"]
    for role, sha in actors["binaries"].items():
        assert digest(mvt / role) == sha
    rows = [json.loads(line)["phases_ns"] for line in (mvt / "observations.jsonl").read_text().splitlines()]
    strict = median(row["c"]["total"] for row in rows)
    results = read(mvt / "attribution.json")
    assert results["normal_over_C"]["ratio"] == median(row["normal"]["total"] for row in rows) / strict
    for key in ("binding", "admission", "allocation", "numerical", "publication", "cleanup"):
        assert results[f"{key}_over_C"]["ratio"] == median(row["marked"][key] for row in rows) / strict
    print("Verified the same-address 2mm and terminal-owner MVT diagnostics.")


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
        verify_diagnostics(root)


if __name__ == "__main__":
    verify(Path(__file__).resolve().parent)
