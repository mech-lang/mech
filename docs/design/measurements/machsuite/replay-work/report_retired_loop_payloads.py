"""Report and archive the frozen loop backing comparison."""
from argparse import ArgumentParser
from pathlib import Path
import tarfile

from recover_workers import digest, read
from report_even_column_bands import aggregate, comparison
from report_matched_iteration import make_table, speedup, verified


def report(stem, note):
    selection = Path(stem + "-selection.json")
    selected = selection.is_file()
    primary = Path(stem + "-matched")
    data = verified(primary, selection) if selected else read(primary / "results.json")
    assert data["plan_sha256"] == digest(primary / "plan.json")
    assert data["observation_sha256"] == digest(primary / "observations.jsonl")
    proof = read(Path(stem + "-proof/timed.json"))
    assert len(proof["primary"]) == 60 and len(proof["alternate"]) == 12
    before = read(Path("backprop-alloc-sites/census.json"))
    after = read(Path(stem + "-allocation-proof/census.json"))
    combined = read(Path(stem + "-layout-stratified.json"))
    qualified = read(Path(stem + "-qualified/qualification.json"))
    assert len(qualified) == 30
    for name in ("publication", "cached-publication"):
        verified_publication = read(Path(stem + "-"+ name + "/results.json"))
        assert len(verified_publication) == 6
        assert sum(len(k["automatic_after"]) for k in verified_publication.values()) == 114
    test = Path(stem + "-tests-summary.log").read_text()
    assert "631 passed; 0 failed" in test and "1 passed; 0 failed" in test

    lines = [
        "# Reuse of retired numeric backing inside compact loops", "", note, "",
        f"This compares compiler {data['baseline'][:10]} with {data['candidate'][:10]} "
        "against strict Clang 23.1.4 C on Apple M3. Each size and boundary uses 48 paired blocks. "
        "The primary campaign aligns the two compiled-entry addresses for all 30 cases. Each reported "
        "confidence interval treats the complete matched block as the resampling unit.",
        "", "All 30 cases matched C from original and decoded Mech artifacts. The 632 focused tests passed, "
        "including the new live-owner and exact-layout regression. Backprop publication and "
        "recovery checks passed in 114 comparisons each on automatic heaps, heaps with borrowed "
        "owner storage, and bounded workspaces.",
        "",
        ("The compiler selects the existing reuse policy for uninitialized eight-byte-aligned allocations "
         "inside register-return loops with a reachable tail carrying a fixed F64 matrix whose backing "
         "exceeds the scratch classes and fits the cache." if selected else
         "The compiler selects the existing reuse policy for uninitialized eight-byte-aligned allocations "
         "inside loops using the register return ABI.") + " For requests that miss the ordinary scratch pool, "
        "an eligible retired payload may stay in the invocation cache and satisfy a subsequent "
        "request for the exact layout. The cache holds at most eight payloads totaling 128 KiB. "
        "Each request still gets a fresh logical owner and the same accounting. Bounded workspaces "
        "use their source-order allocator.",
        "", "## Backprop allocation census", "",
        "| Size | Training examples | Logical payload requests | Individual backing-allocator calls | Retired payloads reused |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for size in ("small", "stock", "large"):
        case = "backprop/" + size
        a, b = (dataset[case] for dataset in (before, after))
        assert a["output_sha256"] == b["output_sha256"]
        assert len(a["rows"]) == len(b["rows"]) == 20
        assert a["examples"] == b["examples"]
        assert b["recycled"] == a["allocator_calls"] - b["allocator_calls"]
        lines.append(f"| {size} | {b['examples']:,} | {20 * b['examples']:,} | "
                     f"{a['allocator_calls']:,} → {b['allocator_calls']:,} | {b['recycled']:,} |")
    lines.extend(["", "The census links the same numerical Object and checks each observed allocation "
                  "caller against the linked native instructions. It distinguishes calls for individual "
                  "payloads from the existing allocations of shared scratch banks and owner records.",
                  "", "## Backprop ratios and paired intervals", "",
                  "| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |",
                  "| --- | --- | ---: | ---: | ---: |"])
    for case in sorted(after, key=lambda c: data["whole"]["cases"][c]["candidate"]["ratio"], reverse=True):
        size = case.split("/")[-1]
        alternate = read(Path(stem + "-placement-" + size + "/results.json"))
        for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
            ratios = [data[lane]["cases"][case], *(alternate[lane]["placement"][pad] for pad in ("2e00", "2e80"))]
            lines.append("| " + " | ".join((size, name, *map(comparison, ratios))) + " |")

    lines.extend(["", "## Equal-weight placement diagnostic", "",
                  "| Size | Complete call speedup and 95% interval | Compiled entry speedup and 95% interval |",
                  "| --- | ---: | ---: |"])
    for case in after:
        rows = [combined[case + "/" + lane] for lane in ("whole", "entry")]
        entries = [f"{speedup(x['ratio'])} ({speedup(x['ci95'][0])} to {speedup(x['ci95'][1])})" for x in rows]
        lines.append("| " + " | ".join((case.split("/")[-1], *entries)) + " |")

    diagnostics = sorted(result.parent for result in Path.cwd().glob(stem + "-regression-*/results.json"))
    if diagnostics:
        lines.extend(["", "## Regression placement checks", "",
                      "| Benchmark | Boundary | Fixed 0x2e00 | Fixed 0x2e80 |",
                      "| --- | --- | ---: | ---: |"])
        for folder in diagnostics:
            receipts = read(folder / "results.json")
            schedule = read(folder / "plan.json")
            assert receipts["plan_sha256"] == digest(folder / "plan.json")
            assert receipts["observations_sha256"] == digest(folder / "observations.jsonl")
            for lane, name in (("whole", "Complete call"), ("entry", "Compiled entry")):
                values = [comparison(receipts[lane]["placement"][pad]) for pad in ("2e00", "2e80")]
                lines.append("| " + " | ".join((schedule["case"], name, *values)) + " |")
    dot_alignment = Path(stem + "-aligned-dot")
    if dot_alignment.is_dir():
        receipt = read(dot_alignment / "results.json")
        assert receipt["plan_sha256"] == digest(dot_alignment / "plan.json")
        assert receipt["observation_sha256"] == digest(dot_alignment / "observations.jsonl")
        lines.extend(["", "## Aligned Backprop column-product helper", "",
                      "| Input size | Complete call Mech/C | Compiled entry Mech/C |",
                      "| --- | ---: | ---: |"])
        for size in ("small", "stock", "large"):
            cases = receipt["cases"]
            rows = [comparison(cases[lane + "/backprop/" + size]) for lane in ("whole", "entry")]
            lines.append("| " + " | ".join((size, *rows)) + " |")
    dot = [arms for subset in proof.values() for arms in subset.values() if "dot" in arms["A"]]
    same = sum(arms["A"]["dot"]["address"] == arms["B"]["dot"]["address"] for arms in dot)
    lines.extend(["", f"All {len(proof['primary']) + len(proof['alternate'])} pairs match entry addresses "
                  "and the numerical instructions in their linked Objects after relocations. "
                  f"Backprop's column product starts at the same address in {same}/{len(dot)} pairs.",
                  "", "## Optimization set", "", *aggregate(data), "", *make_table(data)])
    if selected:
        holdout = verified(Path(stem + "-holdout-matched"), selection, holdout=True)
        holdout_proof = read(Path(stem + "-proof/holdout.json"))
        assert len(holdout_proof["actors"]) == 18
        lines.extend(["", "## Frozen stock holdout", "",
                      "The optimization result and selection were recorded before holdout qualification. "
                      "All nine stock holdouts matched C from both artifact forms. "
                      "The audit verified all 864 paired triplets.", "",
                      *aggregate(holdout), "", *make_table(holdout)])

    output = Path.cwd().parent / (stem + ("-timings.md" if selected else "-trial.md"))
    output.write_text("\n".join(lines) + "\n")
    bundle = output.with_name(stem + ("-evidence.tar.gz" if selected else "-diagnostic.tar.gz"))
    files = {output.name: output}
    intervals = output.with_name(stem + "-intervals.md")
    if intervals.is_file():
        files[intervals.name] = intervals
    helpers = ("audit_retired_loop_payloads.py", "census_retired_loop_payloads.py", "trace_backprop_alloc_sites.py",
               "extend_loop_payload_reuse.py", "scope_loop_payload_reuse.py", "align_recurrent_matrix_dot.py", "verify_backprop_cached_publication.py", "verify_backprop_publication.py",
               "audit_shared_right_lane_products.py", "report_retired_loop_payloads.py", "report_intervals.py",
               "qualify_selected_holdout.py", "time_recovered_holdout.py",
               "backprop-alloc-sites/census.json", stem + ".patch")
    files.update({name: Path(name) for name in helpers})
    for f in Path.cwd().glob(stem + "-*"):
        if f.is_file() and f.suffix in (".jsonl", ".json", ".log") and not f.name.endswith("-archive.log"):
            files[f.name] = f
    records = ("plan.json", "observations.jsonl", "results.json", "emitted.json", "timed.json", "holdout.json",
               "census.json", "qualification.json", "commit", "provenance.json", "driver-link.json")
    for pattern in ("compiler", "proof", "matched", "placement-*", "regression-*", "aligned-*", "allocation-proof",
                    "qualified", "publication", "cached-publication", "holdout-matched", "holdout-qualified"):
        for root in Path.cwd().glob(stem + "-" + pattern):
            for f in root.rglob("*"):
                if f.is_file() and f.name in records and "compact_runtime" not in f.parts:
                    if root.name.endswith("qualified") and f.parent != root:
                        continue
                    files[str(f.relative_to(Path.cwd()))] = f
    with tarfile.open(bundle, "w:gz", compresslevel=4) as tar:
        for name, f in sorted(files.items()):
            tar.add(f, arcname=name, recursive=False)
    with tarfile.open(bundle) as tar:
        assert len(tar.getmembers()) == len(files)
        assert all(entry.isfile() and tar.extractfile(entry).read() == files[entry.name].read_bytes()
                   for entry in tar.getmembers())
    print(bundle.name, len(files), "verified members", digest(bundle))


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stem")
    parser.add_argument("--decision", required=True)
    options = parser.parse_args()
    report(options.stem, options.decision)
