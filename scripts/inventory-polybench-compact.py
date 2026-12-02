#!/usr/bin/env python3
"""Inventory whole-program compact object coverage; never execute or time kernels.

Exit 0 means all 30 objects were emitted, 1 means diagnostic attempts failed,
and 2 means setup or a driver contract was invalid. None of these
outcomes qualifies a bare kernel, proves correctness, or establishes C parity.
"""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "hosts/gpu/tests/fixtures/polybench"
CONTRACT = "compact-whole-program-diagnostic"
SYMBOLS = {"mech_compact_closed_v1", "mech_compact_closed_v2"}
OPTIMIZATION = (
    "2mm", "3mm", "atax", "bicg", "cholesky", "correlation", "covariance",
    "deriche", "doitgen", "durbin", "gemm", "gramschmidt", "mvt",
    "nussinov", "seidel-2d",
)
HOLDOUT = (
    "adi", "fdtd-2d", "floyd-warshall", "gemver", "gesummv", "heat-3d",
    "jacobi-1d", "jacobi-2d", "lu", "ludcmp", "symm", "syr2k", "syrk",
    "trisolv", "trmm",
)
NAMES = frozenset(OPTIMIZATION + HOLDOUT)


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def strict_json(text):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError(f"duplicate JSON key: {key}")
            result[key] = value
        return result

    def number(value):
        parsed = float(value)
        if not math.isfinite(parsed):
            raise ValueError("non-finite JSON number")
        return parsed

    def constant(value):
        raise ValueError(f"invalid JSON constant: {value}")

    return json.loads(text, object_pairs_hook=pairs, parse_float=number,
                      parse_constant=constant)


def read(path):
    return strict_json(Path(path).read_text())


def write(path, value, mode="w"):
    with Path(path).open(mode) as target:
        target.write(json.dumps(value, indent=2, sort_keys=True, allow_nan=False) + "\n")


def load_fixture(fixture):
    """Check the complete fixed suite before invoking the compiler at all."""
    manifest = read(fixture / "cases.json")
    protocol = read(fixture / "optimization-protocol.json")
    for document, schema in (
        (manifest, "mech.polybench.native-mini.v1"),
        (protocol, "mech.polybench.optimization-protocol.v1"),
    ):
        if (not isinstance(document, dict) or document.get("schema") != schema or document.get("dataset") != "MINI"
                or document.get("suite") != "PolyBench/C 4.2.1 beta"):
            raise ValueError("expected the fixed PolyBench/C MINI fixture and protocol")
    for key, expected in (("optimization", OPTIMIZATION), ("holdout", HOLDOUT)):
        actual = protocol.get(key)
        if (not isinstance(actual, list) or len(actual) != 15
                or len(set(actual)) != 15 or set(actual) != set(expected)):
            raise ValueError(f"fixed 15/15 partition changed: {key}")
    entries = manifest.get("cases", [])
    names = [entry.get("name") for entry in entries]
    if len(names) != 30 or len(set(names)) != 30 or set(names) != NAMES:
        raise ValueError("cases.json must contain exactly the fixed 30 source programs")
    result = []
    for entry in sorted(entries, key=lambda item: item["name"]):
        name = entry["name"]
        source = fixture / (name + ".mec")
        expected = entry.get("mech_sha256")
        source_bytes = source.read_bytes()
        if hashlib.sha256(source_bytes).hexdigest() != expected:
            raise ValueError(f"fixed source SHA256 mismatch: {name}")
        inputs = entry.get("inputs")
        if not isinstance(inputs, dict):
            raise ValueError(f"missing fixed inputs: {name}")
        # Validate JSON serializability before making any compiler invocation.
        json.dumps(inputs, allow_nan=False)
        result.append((entry, source_bytes))
    return result


def file_identity(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"missing regular artifact: {path}")
    return {"path": str(path), "sha256": digest(path), "bytes": path.stat().st_size}


def reject_observations(value):
    """A compile-only response may not smuggle in timings or qualification."""
    if isinstance(value, dict):
        for key, child in value.items():
            key_lower = key.lower()
            if (key_lower in {"samples", "timings", "timing_samples", "samples_seconds"}
                    or key_lower.endswith(("_samples", "_seconds"))):
                raise ValueError(f"timing/sample field forbidden in compile inventory: {key}")
            if key_lower.endswith("performance_observations"):
                if type(child) is not int or child != 0:
                    raise ValueError(f"performance observation claim forbidden: {key}")
            if key_lower == "bare_kernel_qualified" and child is not False:
                raise ValueError("compile inventory cannot qualify a bare kernel")
            reject_observations(child)
    elif isinstance(value, list):
        for child in value:
            reject_observations(child)


def validate_report(report, mode, output, returncode):
    if not isinstance(report, dict):
        raise ValueError("driver output must be a JSON object")
    reject_observations(report)
    if report.get("status") == "error":
        # The driver's ordinary error envelope has no mode or contract fields.
        if report.get("mode", mode) != mode or report.get("execution_contract", CONTRACT) != CONTRACT:
            raise ValueError("driver substituted a different execution mode or contract")
        return False
    if returncode != 0 or report.get("status") != "ok":
        raise ValueError("driver did not report a successful compile diagnostic")
    required = {"mode": mode, "execution_contract": CONTRACT}
    if any(report.get(key) != value for key, value in required.items()):
        raise ValueError("driver substituted a different execution mode or contract")
    if report.get("bare_kernel_qualified") is not False:
        raise ValueError("driver must explicitly leave bare_kernel_qualified false")
    if type(report.get("performance_observations")) is not int or report["performance_observations"] != 0:
        raise ValueError("driver must explicitly report zero performance observations")
    if mode == "emit-compact" and (
            not isinstance(report.get("path"), str) or Path(report["path"]).resolve() != output):
        raise ValueError("driver reported a different output artifact")
    return True


def attempt(driver, source, inputs, mode, output):
    """Exactly one invocation. Preserve raw diagnostics even when validation fails."""
    selection = f"{mode}={output}" if mode == "emit-compact" else mode
    argv = [str(driver), str(source), str(inputs), "0", selection]
    prefix = "emission" if mode == "emit-compact" else "inventory"
    stdout = output.parent / (prefix + ".stdout")
    stderr = output.parent / (prefix + ".stderr")
    row = {"argv": argv, "status": "invalid-driver-result", "performance_observations": 0}
    try:
        with stdout.open("xb") as out, stderr.open("xb") as err:
            process = subprocess.run(argv, stdout=out, stderr=err, check=False)
        row["returncode"] = process.returncode
        report = read(stdout)
        row["driver_report"] = ({key: value for key, value in report.items() if key != "inventory"}
                                if isinstance(report, dict) else report)
        if not validate_report(report, mode, output, process.returncode):
            row["status"] = "diagnostic-failed"
            row["failure_classification"] = "unclassified-driver-error"
            row["error"] = str(report.get("error", "compiler reported failure"))
            return row
        if mode == "emit-compact":
            artifact = file_identity(output)
            if artifact["bytes"] == 0:
                raise ValueError("empty compiler artifact")
            metadata_path = output.with_suffix(".metadata.json")
            if (not isinstance(report.get("metadata"), str)
                    or Path(report["metadata"]).resolve() != metadata_path):
                raise ValueError("driver reported a different metadata artifact")
            metadata_identity = file_identity(metadata_path)
            metadata = read(metadata_path)
            if not isinstance(metadata, dict) or metadata.get("symbol") not in SYMBOLS:
                raise ValueError("metadata lacks the whole-program compact entry symbol")
            if "physical_unit" in metadata and metadata["physical_unit"].get("kind") != "root":
                raise ValueError("regional metadata cannot replace the whole-program root")
            reject_observations(metadata)
            row.update(status="object-emitted", object=artifact,
                       metadata=metadata_identity, symbol=metadata["symbol"])
        else:
            inventory = report.get("inventory")
            if not isinstance(inventory, dict) or not isinstance(inventory.get("recipes"), dict):
                raise ValueError("compact inventory lacks structural recipe information")
            reject_observations(inventory)
            write(output, inventory, "x")
            row.update(status="inventory-available", inventory=file_identity(output),
                       pending_recipes={key: value for key, value in inventory["recipes"].items()
                                        if key.startswith("pending:")})
    except (OSError, ValueError, TypeError, AttributeError) as error:
        row["error"] = str(error)
    finally:
        for key, path in (("stdout", stdout), ("stderr", stderr), ("artifact", output),
                          ("metadata_artifact", output.with_suffix(".metadata.json"))):
            if path.is_file() and not path.is_symlink():
                row[key] = file_identity(path)
    return row


def summarize(receipt):
    cases = receipt["cases"]
    receipt["attempted_cases"] = len(cases)
    receipt["inventory_complete"] = len(cases) == 30
    receipt["emitted_objects"] = sum(row["emission"]["status"] == "object-emitted" for row in cases)
    receipt["object_coverage_complete"] = (receipt["emitted_objects"] == 30
                                           and receipt["driver_unchanged"])
    receipt["invalid_driver_results"] = sum(
        attempt["status"] == "invalid-driver-result"
        for row in cases for attempt in (row["emission"], row.get("inventory", {}))
        if attempt
    )
    receipt["coverage_by_partition"] = {
        partition: {
            "attempted": sum(row["partition"] == partition for row in cases),
            "objects_emitted": sum(row["partition"] == partition and
                                   row["emission"]["status"] == "object-emitted" for row in cases),
        }
        for partition in ("optimization", "holdout")
    }
    receipt["exit_code"] = (2 if receipt["invalid_driver_results"] or not receipt["driver_unchanged"]
                            else 0 if receipt["object_coverage_complete"] else 1)


def run(args):
    fixture = Path(args.fixture).resolve()
    entries = load_fixture(fixture)
    driver = Path(args.driver).resolve(strict=True)
    if not driver.is_file() or not os.access(driver, os.X_OK):
        raise ValueError("--driver must identify an executable file")
    output = Path(args.output).resolve()
    artifacts = output.with_name(output.name + ".artifacts")
    if output.exists() or artifacts.exists():
        raise ValueError("inventory output and artifacts must be new; existing runs cannot be overwritten")
    output.parent.mkdir(parents=True, exist_ok=True)
    artifacts.mkdir()
    receipt = {
        "schema": "mech.polybench.compact-compile-inventory.v1",
        "execution_contract": CONTRACT,
        "scope": "Whole-program object emission only; no native execution, output validation, or performance qualification.",
        "bare_kernel_qualified": False,
        "correctness_verified": False,
        "performance_observations": 0,
        "holdout_performance_observations": 0,
        "driver": file_identity(driver),
        "driver_unchanged": True,
        "script": file_identity(Path(__file__).resolve()),
        "fixture": str(fixture),
        "cases_manifest": file_identity(fixture / "cases.json"),
        "optimization_protocol": file_identity(fixture / "optimization-protocol.json"),
        "optimization": list(OPTIMIZATION),
        "holdout": list(HOLDOUT),
        "cases": [],
    }
    summarize(receipt)
    write(output, receipt, "x")
    for entry, source_bytes in entries:
        name = entry["name"]
        folder = artifacts / name
        folder.mkdir()
        source = folder / (name + ".mec")
        source.write_bytes(source_bytes)
        inputs = folder / "inputs.json"
        write(inputs, entry["inputs"], "x")
        row = {
            "name": name,
            "partition": "optimization" if name in OPTIMIZATION else "holdout",
            "source": file_identity(source),
            "inputs": file_identity(inputs),
            "bare_kernel_qualified": False,
            "emission": attempt(driver, source, inputs, "emit-compact", folder / "kernel.o"),
        }
        if row["emission"]["status"] != "object-emitted":
            row["inventory"] = attempt(driver, source, inputs, "compact-layout", folder / "layout.json")
        receipt["cases"].append(row)
        receipt["driver_unchanged"] = (receipt["driver_unchanged"]
                                       and digest(driver) == receipt["driver"]["sha256"])
        summarize(receipt)
        write(output, receipt)
    return receipt


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--driver", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--fixture", default=FIXTURE, type=Path)
    args = parser.parse_args(argv)
    try:
        receipt = run(args)
    except (OSError, ValueError, TypeError, KeyError) as error:
        print(f"compact inventory setup failed: {error}", file=sys.stderr)
        return 2
    print(json.dumps({key: receipt[key] for key in (
        "inventory_complete", "attempted_cases", "emitted_objects", "object_coverage_complete",
        "invalid_driver_results", "bare_kernel_qualified", "performance_observations", "exit_code",
    )}, sort_keys=True))
    return receipt["exit_code"]


if __name__ == "__main__":
    sys.exit(main())
