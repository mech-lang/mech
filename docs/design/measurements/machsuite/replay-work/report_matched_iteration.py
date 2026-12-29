"""Render and verify the 39-case report for a selected MachSuite revision."""
from argparse import ArgumentParser
from pathlib import Path
import json

from recover_workers import read, digest
from time_recovered_matrix import KEYS, geomean

NAMES = {
    "aes": "AES", "backprop": "Backprop", "bfs": "BFS Queue", "bfs-bulk": "BFS Bulk",
    "ellpack": "SpMV ELLPACK", "fft": "FFT", "fft-transpose": "FFT Transpose",
    "gemm-blocked": "GEMM Blocked", "gemm-ncubed": "GEMM Cubic", "kmp": "KMP",
    "md": "MD KNN", "md-grid": "MD Grid", "merge": "Merge Sort", "nw": "Needleman–Wunsch",
    "radix": "Radix Sort", "spmv": "SpMV CRS", "stencil2d": "Stencil 2D",
    "stencil3d": "Stencil 3D", "viterbi": "Viterbi",
}
LANES = ("whole", "entry")


def verified(folder, selection, holdout=False):
    result = read(folder / "results.json")
    assert result["plan_sha256"] == digest(folder / "plan.json")
    assert result["observation_sha256"] == digest(folder / "observations.jsonl")
    assert read(folder / "plan.json")["blocks"] == 48
    pick = read(selection)
    assert result["baseline"] == pick["baseline"] and result["candidate"] == pick["candidate"]
    if holdout:
        assert result["selection_sha256"] == digest(selection)
    else:
        assert pick["optimization_result_sha256"] == digest(folder / "results.json")
    return result


def speedup(ratio):
    gain = (ratio - 1) * 100
    return f"{gain:+.1f}%" if abs(gain) >= .05 else "0.0%"


def pair(row):
    check = " ✓" if row["candidate"]["ci95"][1] < 1 else ""
    return f"{row['baseline']['ratio']:.3f}× → {row['candidate']['ratio']:.3f}×{check}"


def render(args):
    selected = Path(args.stem + "-selection.json")
    optimization = verified(Path(args.stem + "-matched"), selected)
    holdout = verified(Path(args.stem + "-holdout-matched"), selected, holdout=True)
    sections = (("Optimization", optimization), ("Frozen holdout", holdout))
    counts = (30, 9)
    summary = {}
    lines = [
        f"# MachSuite timings for Mech `{optimization['candidate'][:10]}`", "",
        "The optimization set covers ten kernels at small, stock, and large sizes. "
        "The frozen holdout covers nine stock cases.", "",
        f"Both timing boundaries compare fresh samples of `{optimization['baseline'][:10]}` "
        f"and `{optimization['candidate'][:10]}` against strict Clang 23.1.4 C on Apple M3. "
        "Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime "
        "divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.", "",
        "| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for (section, data), count in zip(sections, counts):
        row = [section]
        for lane in LANES:
            values = data[lane]["cases"]
            assert len(values) == count
            aggregate = {key: geomean(case[key]["ratio"] for case in values.values()) for key in KEYS}
            parity = sum(case["candidate"]["ci95"][1] < 1 for case in values.values())
            summary[f"{section}/{lane}"] = dict(geometric_mean=aggregate, parity=parity, cases=count)
            row.extend((f"{aggregate['baseline']:.3f}× → {aggregate['candidate']:.3f}×",
                        speedup(aggregate["speedup"]), f"{parity}/{count}"))
        lines.append("| " + " | ".join(row) + " |")
    for section, data in sections:
        rows = make_table(data)
        lines += ["", f"## {section} cases", "", *rows]
    if "from_parent" in optimization and args.earlier:
        rows = make_table(optimization["from_parent"], prefix=args.earlier)
        lines += ["", "## Comparison against the earlier compiler in the same run", "", *rows]
    if args.note:
        lines += ["", "## Compiler evidence", ""]
        for note in args.note:
            lines += [note, ""]
    lines += ["", "[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)"]
    (Path.cwd().parent / (args.stem + "-timings.md")).write_text("\n".join(lines) + "\n")
    Path(args.stem + "-summary.json").write_text(json.dumps(summary, indent=2) + "\n")


def make_table(data, prefix=None):
    header = "| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |"
    bars = "| --- | ---: | ---: | ---: | ---: |"
    lines = [header, bars]
    for case in sorted(data["whole"]["cases"], key=lambda name: data["whole"]["cases"][name]["candidate"]["ratio"],
                       reverse=True):
        if prefix and not case.startswith(prefix):
            continue
        name, *size = case.split("/")
        row = [", ".join([NAMES[name], *size])]
        for lane in LANES:
            measurements = data[lane]["cases"][case]
            row.extend((pair(measurements), speedup(measurements["speedup"]["ratio"])))
        lines.append("| " + " | ".join(row) + " |")
    return lines


if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    cli.add_argument("stem")
    cli.add_argument("--note", action="append", default=[])
    cli.add_argument("--earlier")
    render(cli.parse_args())
