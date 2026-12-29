"""Report the packed raw-word comparison and verify its private evidence."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, verified


def report(stem, decision):
    selection = Path(stem + "-selection.json")
    chosen = selection.is_file()
    primary = Path(stem + "-matched")
    data = verified(primary, selection) if chosen else read(primary / "results.json")
    assert data["plan_sha256"] == digest(primary / "plan.json")
    assert data["observation_sha256"] == digest(primary / "observations.jsonl")

    proof = Path(stem + "-proof")
    emitted = read(proof / "emitted.json")
    reached = read(proof / "pack-trace.json")
    placed = read(proof / "timed.json")
    assert len(emitted) == len(reached) == 3
    assert len(placed["primary"]) == 6 and len(placed["alternate"]) == 12
    assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
    assert sum(read(Path(stem + "-replay/results.json")).values()) == 1544
    assert sum(r["checks"] for r in read(Path(stem + "-direct/results.json")).values()) == 576
    assert "632 passed; 0 failed" in Path(stem + "-tests.log").read_text()

    aligned = {}
    for part in ("arithmetic", "packing"):
        root = Path(stem + "-aligned-" + part)
        result = read(root / "results.json")
        assert result["plan_sha256"] == digest(root / "plan.json")
        assert result["observation_sha256"] == digest(root / "observations.jsonl")
        assert len(result["cases"]) == 6
        aligned[part] = result["cases"]

    lines = [
        "# Packed integer windows with raw-word admission", "", decision, "",
        f"Compared {data['baseline'][:10]} and {data['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",
        "Each case and boundary uses 48 balanced matched blocks. Layout diagnostics remain separate.",
        "All 30 cases match C from original and decoded Mech artifacts. The 632 focused tests, "
        "1,544 linked replay checks, and 576 direct comparisons passed.", "",
        "The fast pack loads eight consecutive I64 words at a time. Three shuffles keep their low "
        "halfwords, and the independent bitwise union of the raw words proves the nonnegative bound. "
        "It checks the first group on its own and the remaining span together. A failed check repacks "
        "the unadmitted span with the existing checked signed pack before any bank is consumed.", "",
        "The reached trace stops before the filter scan. It verifies the same byte addresses and "
        "identical packed contents in both builds. The hot arithmetic loops keep their load, "
        "multiply-accumulate and store counts. The new leaf saves and restores one additional SIMD register.",
        "",
        "| Size | Grid bytes read | Packed bytes written | Instructions through packing | Arithmetic loop | Leaf size |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    for size in ("small", "stock", "large"):
        case = "stencil2d/" + size
        before, after = (reached[case][role] for role in "AB")
        assert (before["grid_bytes"], before["pack_bytes"], before["groups"]) == (
            after["grid_bytes"], after["pack_bytes"], after["groups"])
        leaf = emitted[case]
        arith = [leaf["arithmetic"][role]["instructions"] for role in "AB"]
        leaf_sizes = [len(leaf["leaf_words"][role]) * 4 for role in "AB"]
        lines.append(f"| {size} | {after['grid_bytes']:,} | {after['pack_bytes']:,} | "
                     f"{before['instructions']:,} → {after['instructions']:,} | "
                     f"{arith[0]} → {arith[1]} | {leaf_sizes[0]:,} → {leaf_sizes[1]:,} B |")

    profiles = read(proof / "stock-profile.json")
    lines.extend(["", "## Stock samples from the verified native leaf", "",
                  "| Reached instructions | Published at both sampling periods | Trial at both sampling periods |",
                  "| --- | ---: | ---: |"])
    for name, key in (("Packing", "pack_samples"), ("Paired stores in packing", "paired_store"),
                      ("Raw-word unions", "union"), ("Signed narrowing", "narrowing"),
                      ("Main arithmetic body", "arithmetic")):
        values = []
        for role in "AB":
            rows = [profiles[f"{role}/{period}"] for period in (173, 277)]
            values.append(" / ".join(f"{row[key] / row['total']:.1%}" for row in rows))
        lines.append("| " + " | ".join((name, *values)) + " |")
    lines.extend(["", "The paired stores have the same count and byte ranges. The new loop keeps "
                  "both pairs of raw vectors live through their stores and consumes them in the OR "
                  "summary afterward. Sampling measures where execution spends time across the "
                  "linked leaf. The per-instruction shares can also reflect waits on earlier operations."])

    lines.extend(["", "## Stencil 2D timing and code placement", "",
                  "| Size | Boundary | Primary Mech/C and speedup | Entry 0x2e00 | Entry 0x2e80 | "
                  "Same arithmetic loop address | Same packing loop address |",
                  "| --- | --- | ---: | ---: | ---: | ---: | ---: |"])
    for case in sorted(emitted, key=lambda name: -data["entry"]["cases"][name]["candidate"]["ratio"]):
        for lane, boundary in (("whole", "Complete call"), ("entry", "Compiled entry")):
            results = [data[lane]["cases"][case]]
            results.extend(placed["alternate"][f"{case}/{lane}/{pad}"]["ratios"]
                           for pad in ("2e00", "2e80"))
            results.extend(aligned[part][lane + "/" + case] for part in aligned)
            lines.append("| " + " | ".join((case.split("/")[-1], boundary, *map(comparison, results))) + " |")

    lines.extend(["", "## Optimization set", "", *aggregate(data), "", *make_table(data)])
    if chosen:
        holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
        assert len(read(proof / "holdout.json")["actors"]) == 18
        lines.extend(["", "## Frozen holdout", "", *aggregate(holdout), "", *make_table(holdout)])

    output = Path.cwd().parent / (stem + ("-timings.md" if chosen else "-trial.md"))
    output.write_text("\n".join(lines) + "\n")
    bundle = output.with_name(stem + ("-evidence.tar.gz" if chosen else "-diagnostic.tar.gz"))
    files = {output.name: output}
    for path in (output.with_name(stem + "-intervals.md"), Path(stem + ".patch")):
        if path.exists():
            files[path.name] = path
    for name in (
        "pack_checked_word_planes.py", "audit_checked_word_planes.py", "trace_checked_word_planes.py",
        "report_checked_word_planes.py", "trace_batched_halfword_validation.py",
        "audit_deinterleaved_halfword_packs.py", "compare_halfword_pack_placement.py",
        "verify_checked_word_planes.py", "verify_overlapping_vector_replay.py",
        "profile_checked_word_planes.py", "profile_integer_windows.py",
    ):
        files[name] = Path(name)
    records = {"plan.json", "observations.jsonl", "results.json", "qualification.json", "emitted.json",
               "timed.json", "holdout.json", "pack-trace.json", "stock-profile.json", "driver-link.json",
               "provenance.json", "commit"}
    for root in Path.cwd().glob(stem + "-*"):
        if root.is_file() and root.suffix in (".json", ".jsonl", ".log") and not root.name.endswith("-archive.log"):
            files[root.name] = root
        if root.is_dir() and root.name.removeprefix(stem + "-").startswith((
            "compiler", "proof", "matched", "placement-", "aligned-", "direct", "replay",
            "qualified", "holdout-", "window-profile",
        )):
            for path in root.rglob("*"):
                if path.is_file() and (path.name in records or root == proof.resolve() and path.suffix == ".asm"):
                    if root.name.endswith("qualified") and path.parent != root:
                        continue
                    files[str(path.relative_to(Path.cwd()))] = path
    with tarfile.open(bundle, "w:gz", compresslevel=4) as archive:
        for name, path in sorted(files.items()):
            archive.add(path, arcname=name, recursive=False)
    with tarfile.open(bundle) as archive:
        assert len(archive.getmembers()) == len(files)
        assert all(m.isfile() and archive.extractfile(m).read() == files[m.name].read_bytes()
                   for m in archive.getmembers())
    print(bundle.name, len(files), "verified members", digest(bundle))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    args = parser.parse_args()
    report(args.stem, args.decision)
