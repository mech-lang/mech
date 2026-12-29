"""Verify and package the matched ordered-update experiment."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, verified


def report(stem, decision):
    selection = Path(stem + "-selection.json")
    selected = selection.is_file()
    primary = Path(stem + "-matched")
    data = verified(primary, selection) if selected else read(primary / "results.json")
    assert data["plan_sha256"] == digest(primary / "plan.json")
    assert data["observation_sha256"] == digest(primary / "observations.jsonl")
    proof = Path(stem + "-proof")
    emitted = read(proof / "emitted.json")
    layouts = read(proof / "timed.json")
    assert len(emitted) == 3 and len(layouts["primary"]) == 6 and len(layouts["alternate"]) == 12
    hot = Path(stem + "-aligned-arithmetic")
    aligned = read(hot / "results.json")
    assert aligned["plan_sha256"] == digest(hot / "plan.json")
    assert aligned["observation_sha256"] == digest(hot / "observations.jsonl")
    assert len(aligned["cases"]) == 6
    assert len(read(Path(stem + "-primitive/results.json"))["cases"]) == 9
    for suffix in ("publication", "cached-publication"):
        runs = read(Path(stem + "-" + suffix + "/results.json")).values()
        assert sum(len(row["automatic_after"]) for row in runs) == 114
    assert len(read(Path(stem + "-qualified/qualification.json"))) == 30
    assert "632 passed; 0 failed" in Path(stem + "-tests.log").read_text()
    assert "46 passed; 0 failed" in Path(stem + "-cranelift-tests.log").read_text()

    lines = [
        "# Paired stream advances in ordered map folds", "", decision, "",
        f"Compared {data['baseline'][:10]} and {data['candidate'][:10]} against strict Clang 23.1.4 C on Apple M3.",
        "Each size and boundary uses 48 balanced matched blocks. The fixed-entry and fixed-loop comparisons "
        "have separate schedules and intervals.", "",
        "The little-endian AArch64 ordered map keeps the existing four-cell prefix. Each varying input "
        "uses a paired load and the output uses a paired store. Those instructions advance their I64 "
        "stream pointers and carry the new values through the backedge. The remaining group count "
        "replaces the shared byte offset. The admitted layout, loads before same-cell stores, original "
        "ordered floating-point operations, and pair and scalar tails stay in force.",
        "",
        "Both affected leaves go from 23 to 19 issued instructions per full group. The three effective "
        "address additions and separate byte-offset advance disappear into paired writeback and the changed "
        "loop condition. The floating operations, two paired reads, and one paired write remain. "
        "The hottest update keeps the exact floating-point instruction words.",
        "",
        "The checked objects changed for the three Backprop sizes only. The linked placement audit "
        "verifies both reached native leaves and every primary and alternate schedule. The nine "
        "direct native probes cover negative, zero, in-range and unencodable advances with both "
        "original pointers still live, guarding the four moved words and both address results.",
        "",
        "Passed 632 focused tests, 46 Cranelift AArch64 tests, and 114 exact publication and "
        "recovery comparisons on each tested heap setup. All 30 cases matched C from original "
        "and decoded Mech artifacts.",
        "",
        "## Backprop measured ratios and layout checks", "",
        "| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | Fixed entry 0x2e80 | Aligned hot update |",
        "| --- | --- | ---: | ---: | ---: | ---: |",
    ]
    for case in sorted(emitted, key=lambda key: -data["whole"]["cases"][key]["candidate"]["ratio"]):
        for lane, title in (("whole", "Complete call"), ("entry", "Compiled entry")):
            values = [data[lane]["cases"][case]]
            values.extend(layouts["alternate"][f"{case}/{lane}/{pad}"]["ratios"] for pad in ("2e00", "2e80"))
            values.append(aligned["cases"][lane + "/" + case])
            lines.append("| " + " | ".join((case.split("/")[-1], title, *map(comparison, values))) + " |")
    samples = read(Path(stem + "-backprop-warm/sampled-update.json"))
    lines.extend(["", "## Paired-memory sites in the hottest update", "",
                  "The profiled loop words match the timed executables. These shares count sampled PCs "
                  "at the two paired loads or paired store during compiled execution.", "",
                  "| Size | Published at both periods | Trial at both periods |",
                  "| --- | ---: | ---: |"])
    for size in ("small", "stock"):
        sides = []
        for role in "AB":
            ratios = []
            for period in (173, 277):
                row = samples[f"{size}/{role}/{period}"]
                counts = row["counts"]
                ratios.append(f"{(counts['ldp'] + counts['stp']) / row['total']:.2%}")
            sides.append(" / ".join(ratios))
        lines.append("| " + " | ".join((size, *sides)) + " |")
    lines.extend(["", "The entry's recorded frame grows from 4,240 to 4,304 bytes. The sample shares "
                  "locate the shift around memory operations, while individual instruction latency and "
                  "the contribution of the surrounding entry remain unresolved."])
    lines.extend(["", "## Optimization set", "", *aggregate(data), "", *make_table(data)])
    if selected:
        held = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
        assert len(read(proof / "holdout.json")["actors"]) == 18
        lines.extend(["", "## Frozen stock holdout", "", *aggregate(held), "", *make_table(held)])

    doc = Path.cwd().parent / (stem + ("-timings.md" if selected else "-trial.md"))
    doc.write_text("\n".join(lines) + "\n")
    targets = [doc, doc.with_name(stem + "-intervals.md"), Path(stem + ".patch")]
    files = {file.name: file for file in targets if file.exists()}
    for name in ("advance_paired_weight_streams.py", "audit_advancing_weight_streams.py",
                 "report_advancing_weight_streams.py", "verify_paired_advance.rs", "audit_deinterleaved_halfword_packs.py",
                 "compare_halfword_pack_placement.py", "verify_backprop_publication.py", "verify_backprop_cached_publication.py",
                 "profile_backprop_regression.py", "audit_backprop_warm_update.py"):
        files[name] = Path(name)
    keep = {"emitted.json", "timed.json", "holdout.json", "plan.json", "results.json", "observations.jsonl",
            "qualification.json", "provenance.json", "driver-link.json", "commit",
            "fused-update-before.json", "fused-update-proof.json", "sampled-update.json"}
    for root in Path.cwd().glob(stem + "-*"):
        if root.is_file() and root.suffix in (".json", ".jsonl", ".log") and not root.name.endswith("-archive.log"):
            files[root.name] = root
        if root.is_dir() and root.name.removeprefix(stem + "-").startswith((
            "proof", "compiler", "qualified", "matched", "placement-", "aligned-",
            "holdout-", "publication", "cached-publication", "primitive", "backprop-warm",
        )):
            for file in root.rglob("*"):
                if not file.is_file() or not (file.name in keep or root == proof.resolve() and file.suffix == ".asm"):
                    continue
                if root.name.endswith("qualified") and file.parent != root:
                    continue
                files[str(file.relative_to(Path.cwd()))] = file
    bundle = doc.with_name(stem + ("-evidence.tar.gz" if selected else "-diagnostic.tar.gz"))
    with tarfile.open(bundle, "w:gz", compresslevel=4) as tar:
        for name, file in sorted(files.items()):
            tar.add(file, arcname=name, recursive=False)
    with tarfile.open(bundle) as tar:
        assert len(tar.getmembers()) == len(files)
        assert all(m.isfile() and tar.extractfile(m).read() == files[m.name].read_bytes()
                   for m in tar.getmembers())
    print(bundle.name, len(files), "verified members", digest(bundle), flush=True)


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("stem")
    cli.add_argument("--decision", required=True)
    args = cli.parse_args()
    report(args.stem, args.decision)
