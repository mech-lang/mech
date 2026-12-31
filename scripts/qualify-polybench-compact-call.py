#!/usr/bin/env python3
"""Link and validate complete compact invocations, with owners alive through inspection."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "hosts/gpu/tests/fixtures/polybench"
WORKER = ROOT / "scripts/polybench_compact/worker.rs"
RUNTIME = ROOT / "hosts/gpu/src/native_artifact/compact_runtime"


def read(path):
    return json.loads(path.read_text())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def compact_runtime_flags(obj):
    imports = subprocess.check_output(["nm", "-u", obj], text=True).splitlines()
    symbols = {row.split()[-1].lstrip("_") for row in imports if row.strip()}
    pair = ["--cfg", 'feature="compact-native-paired-outputs"']
    inline_group = "mech_compact_allocate_inline_f64_output_group" in symbols
    grouped = inline_group or "mech_compact_allocate_f64_output_group" in symbols
    inline_dense = "mech_compact_allocate_owned_dense_product_output" in symbols
    wide = inline_dense or bool(symbols & {
        "mech_compact_allocate_owned_row_product_output",
        "mech_compact_allocate_exact_borrowed_product_output",
    })
    single = wide or bool(symbols & {
        "mech_compact_allocate_owned_inline_f64_output",
        "mech_compact_allocate_checked_inline_f64_output",
        "mech_compact_writable_inline_f64",
    })
    inline = inline_group or single or bool(symbols & {"mech_compact_allocate_inline_f64_output_pair",
                             "mech_compact_allocate_owned_inline_f64_output_pair"})
    if not (grouped or inline or "mech_compact_allocate_f64_output_pair" in symbols):
        return []
    if grouped:
        pair.extend(["--cfg", 'feature="compact-native-grouped-outputs"'])
    if inline:
        pair.extend(["--cfg", 'feature="compact-native-inline-pair"'])
    if single:
        pair.extend(["--cfg", 'feature="compact-native-inline-single"'])
    if wide:
        pair.extend(["--cfg", 'feature="compact-native-inline-wide"'])
    if inline_dense:
        pair.extend(["--cfg", 'feature="compact-native-inline-dense-output"'])
    if inline_group:
        pair.extend(["--cfg", 'feature="compact-native-inline-group"'])
    return pair


def compact_runtime_link(command, obj):
    flags = compact_runtime_flags(obj)
    if flags:
        configurations = set(zip(command, command[1:]))
        exports = subprocess.check_output(["nm", "-g", obj], text=True).splitlines()
        defined = {row.split()[-1].lstrip("_") for row in exports if len(row.split()) == 3}
        if (("--cfg", "automatic_storage") in configurations
                and "mech_compact_terminal_f64_pair_lifetime_v1" in defined):
            flags.extend(["--cfg", 'feature="compact-native-terminal-pair"'])
        if (("--cfg", "automatic_storage") in configurations
                and "mech_compact_f64_group_into_v1" in defined):
            flags.extend(["--cfg", "compact_f64_group_into"])
        if (("--cfg", "automatic_storage") in configurations
                and "mech_compact_terminal_f64_group_lifetime_v1" in defined):
            flags.extend(["--cfg", 'feature="compact-native-terminal-group"'])
        if (("--cfg", "workspace_graph") not in configurations
                and "mech_compact_borrowed_f64_inputs_v1" in defined):
            flags.extend(["--cfg", "compact_borrowed_f64_inputs"])
        if ((("--cfg", "workspace_graph") not in configurations)
                and "mech_compact_borrowed_f64_packet_v1" in defined):
            flags.extend(["--cfg", "compact_borrowed_f64_packet"])
    return [command[0], *flags, *command[1:]]


def word(value):
    return struct.unpack(">Q", struct.pack(">d", value))[0]


def array_literal(words):
    return "&[" + ", ".join(f"0x{x:016x}" for x in words) + "]"


def leaves(ty, offset):
    kind = ty["kind"]
    if "product" in kind:
        for field in kind["product"]:
            yield from leaves(field["type"], offset + field["offset"])
    elif "array_element" in kind:
        scalar = kind["array_element"]["kind"]
        assert ty["words"] == 6 and scalar["scalar_bytes"] == 8
        assert scalar["float"] or not scalar["signed"]
        yield ("Matrix" if scalar["float"] else "U64Matrix"), offset
    else:
        assert ty["words"] == 1 and kind["scalar_bytes"] == 8
        yield ("F64" if kind["float"] else "I64" if kind["signed"] else "U64"), offset


def packets(case, metadata, shapes):
    matrices, scalars = [], []
    for port in metadata["inputs"]:
        name = port["name"]
        if name.startswith("mech-source-input-"):
            name = bytes.fromhex(name.removeprefix("mech-source-input-")).decode()
        value, offset = case["inputs"][name], port["input_offset"]
        kind = port["type"]["kind"]
        if "array_element" in kind:
            rows, columns = value["shape"]
            assert rows * columns == len(value["values"]) and kind["array_element"]["kind"]["float"]
            matrices.append(f"({offset}, {rows}, {columns}, {array_literal(map(word, value['values']))})")
        else:
            assert port["type"]["words"] == 1
            raw = word(value) if kind["float"] else value["u64"]
            scalars.append(f"({offset}, 0x{raw:016x})")
    if "borrowed_f64_inputs" in metadata:
        assert not scalars and 6 * len(matrices) == metadata["input_words"]
    outputs = metadata["output_types"]
    assert outputs and sum(ty["words"] for ty in outputs) == metadata["output_words"]
    # PolyBench's final source expression declares its C live-outs, including tuples.
    offset = sum(ty["words"] for ty in outputs[:-1])
    shape_iter = iter(shapes)
    declarations, count = [], 0
    expected = []
    for kind, offset in leaves(outputs[-1], offset):
        if kind in ("Matrix", "U64Matrix"):
            rows, columns = next(shape_iter)
            declarations.append(f"Output::{kind}({offset}, {rows}, {columns})")
            count += rows * columns
        else:
            declarations.append(f"Output::{kind}({offset})")
            count += 1
        values = case["expected"][len(expected):count]
        if kind == "U64Matrix":
            assert all(type(x) is int and 0 <= x < 2**64 for x in values)
            expected.extend(values)
        else:
            expected.extend(map(word, values))
    assert next(shape_iter, None) is None and count == len(case["expected"])
    return "\n".join([
        f"const INPUT_WORDS: usize = {metadata['input_words']};",
        f"const OUTPUT_WORDS: usize = {metadata['output_words']};",
        "const SCALARS: &[(usize, u64)] = &[" + ", ".join(scalars) + "];",
        "const MATRICES: &[(usize, u64, u64, &[u64])] = &[" + ", ".join(matrices) + "];",
        "const OUTPUTS: &[Output] = &[" + ", ".join(declarations) + "];",
        "const EXPECTED: &[u64] = " + array_literal(expected) + ";", "",
    ])


def validation(stdout, expected_count, measured):
    calls = {}
    for line in stdout.splitlines():
        tag, *args = line.split()
        if tag == "call":
            name, status, origin = args
            assert name not in calls and int(status) == 0
            record = calls[name] = {"status": int(status), "origin": int(origin), "words": [], "shapes": []}
        elif tag == "word":
            record["words"].append(bytes.fromhex(args[0]))
        elif tag == "shape":
            record["shapes"].append(list(map(int, args)))
        elif tag == "verified":
            record["cells"], record["max_absolute_error"] = int(args[0]), float(args[1])
            assert record["cells"] == expected_count and math.isfinite(record["max_absolute_error"])
        elif tag == "storage":
            record["storage"] = dict(zip(("requests", "requested_bytes", "copied_bytes_runtime_counter",
                                          "zeroed_bytes", "peak_payload_bytes"), map(int, args), strict=True))
        elif tag == "sample":
            assert name == "actual"
            record["seconds"] = float(args[0])
            assert math.isfinite(record["seconds"]) and record["seconds"] > 0
        else:
            raise ValueError(line)
    assert list(calls) == ["warm", "actual"] and ("seconds" in calls["actual"]) == measured
    for record in calls.values():
        words = record.pop("words")
        assert len(words) == record["cells"] == expected_count
        record["liveout_sha256"] = hashlib.sha256(b"".join(words)).hexdigest()
    for key in ("liveout_sha256", "shapes", "cells"):
        assert calls["warm"][key] == calls["actual"][key]
    return calls


def build_and_check(driver, case, shapes, folder, form, measured):
    folder.mkdir(parents=True)
    source = FIXTURE / (case["name"] + ".mec")
    assert digest(source) == case["mech_sha256"]
    inputs = folder / "inputs.json"
    inputs.write_text(json.dumps(case["inputs"]) + "\n")
    obj = folder / "entry.o"
    mode = "emit-compact" if form == "original" else "emit-compact-decoded"
    env = {k: v for k, v in os.environ.items() if not k.startswith(("MECH_", "DYLD_", "LD_"))}
    emit = subprocess.run([driver, source, inputs, "0", f"{mode}={obj}"], cwd=ROOT, env=env,
                          capture_output=True, text=True, check=True)
    (folder / "emit.log").write_text(emit.stdout + emit.stderr)
    emitted = json.loads(emit.stdout.splitlines()[-1])
    assert emitted["status"] == "ok"
    metadata_path = Path(emitted["metadata"])
    meta = read(metadata_path)
    assert meta["symbol"] == "mech_compact_closed_v2" and meta["concrete_heap_context"]
    (folder / "packets.rs").write_text(packets(case, meta, shapes))
    shutil.copyfile(WORKER, folder / "main.rs")
    shutil.copytree(RUNTIME, folder / "compact_runtime")
    cmd = ["rustc", "--edition=2024", "-C", "opt-level=3", "-C", "panic=abort", "-C",
           "link-arg=entry.o", "main.rs", "-o", "worker"]
    cmd = compact_runtime_link(cmd, obj)
    subprocess.run(cmd, cwd=folder, check=True)
    binary = folder / "worker"
    run = subprocess.run([binary, "sample" if measured else "check"], cwd=folder, env=env,
                         capture_output=True, text=True)
    (folder / "call.stdout").write_text(run.stdout)
    (folder / "call.stderr").write_text(run.stderr)
    run.check_returncode()
    checks = validation(run.stdout, len(case["expected"]), measured)
    assert checks["actual"]["shapes"] == shapes
    return {"calls": checks, "source_sha256": digest(source), "object_sha256": digest(obj),
            "worker_sha256": digest(binary), "metadata_sha256": digest(metadata_path),
            "stdout_sha256": digest(folder / "call.stdout"), "link": cmd}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--driver", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--case", action="append", dest="names")
    parser.add_argument("--exercise-timer", action="store_true",
                        help="Exercise both source forms of optimization cases once. These are validation calls.")
    args = parser.parse_args()
    split = read(FIXTURE / "optimization-protocol.json")
    shapes = read(FIXTURE / "training-experiments/r233-compact-polybench-qualification.json")["cases"]
    cases = {case["name"]: case for case in read(FIXTURE / "cases.json")["cases"]}
    names = args.names or split["optimization"] + split["holdout"]
    assert len(names) == len(set(names)) and all(n in cases for n in names)
    dest, driver = args.out.resolve(), args.driver.resolve()
    dest.mkdir(parents=True, exist_ok=False)
    report = {"lane": "compact-system-entry", "timer": "one complete v2 entry, prepared system heap",
              "purpose": "worker qualification", "compiler_sha256": digest(driver),
              "worker_source_sha256": digest(WORKER), "cases": {}}
    for name in names:
        measured = args.exercise_timer and name in split["optimization"]
        result = report["cases"][name] = {}
        for form in ("original", "decoded"):
            result[form] = build_and_check(driver, cases[name], shapes[name]["output_shapes"],
                                           dest / name / form, form, measured)
        a, b = (result[x]["calls"]["actual"] for x in ("original", "decoded"))
        assert all(a[k] == b[k] for k in ("status", "origin", "liveout_sha256", "shapes", "max_absolute_error"))
        print(name, a["cells"], a["liveout_sha256"], flush=True)
    (dest / "qualification.json").write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
