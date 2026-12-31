"""Exercise the compiler's ordered-stream and grid CPU and Metal schedules.

Run on Apple silicon with a Metal device.
The first argument is the built array_fp32 example.
"""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile


GPU = Path(__file__).resolve().parents[1] / "hosts/gpu"
FIXTURES = GPU / "tests/fixtures"
SOURCE = FIXTURES / "fp32-stream.mec"
HOST = GPU / "src/array_aot/fp32/run.mm"


def floats(values):
    return struct.pack(f"<{len(values)}f", *values)


def f32(value):
    return struct.unpack("<f", floats([value]))[0]


def build(folder, source):
    binary = folder / source.stem
    subprocess.run(["clang++", "-std=c++20", "-O3", "-ffp-contract=off", "-fobjc-arc",
                    "-I", folder, source, "-framework", "Foundation", "-framework", "Metal",
                    "-o", binary], check=True)
    return binary


def lower(driver, folder, source, mode, shapes, controls):
    fixture = folder / "fixture.mec"
    fixture.write_text(source)
    subprocess.run([driver, "--float-intermediates", mode, fixture, folder,
                    json.dumps(shapes), json.dumps(controls)], check=True)
    plan = json.loads((folder / "plan.json").read_text())
    assert plan["constants"] == controls, plan
    return plan


def frame(plan, **fields):
    data = bytearray(4 * plan["buffers"][0])
    for port in plan["inputs"]:
        values = fields.pop(port["name"])
        struct.pack_into(f"<{len(values)}f", data, port["offset"], *values)
    assert not fields
    return data


def retry(folder, cases):
    # Reuse one compiled pipeline, input storage, and publication destination.
    # The test host checks every byte and records actual device submissions
    # even for calls that failed and published nothing.
    host = build(folder, FIXTURES / "fp32-reuse.mm")
    records = b"".join(bytes([fault]) + data + result for fault, data, result in cases)
    for device in ("cpu", "metal"):
        run = subprocess.run([host, device, folder / "kernels.metal"], input=records,
                             capture_output=True, check=True, timeout=45)
        stats = json.loads(run.stdout)
        assert stats["valid"] == sum(fault == 0 for fault, _, _ in cases)
        assert stats["valid"] + stats["refused"] == len(cases)
        assert stats["submissions"] == (len(cases) if device == "metal" else 0)
        print(f"{device} same context {stats}", flush=True)


def fresh(host, device, cases, launches):
    folder = host.parent
    output = folder / "prior.bin"
    for fault, data, expected in cases:
        prior = output.read_bytes() if output.exists() else None
        result = subprocess.run([host, device, folder / "kernels.metal", "1", output],
                                input=data, capture_output=True, timeout=45)
        if fault:
            stage = "CPU" if device == "cpu" else "Metal"
            assert result.returncode == 1 and not result.stdout, result
            assert result.stderr.decode().strip() == f"nonfinite {stage} result", result.stderr
            assert prior is not None and output.read_bytes() == prior
            continue
        assert result.returncode == 0, result.stderr
        stats = json.loads(result.stdout)
        assert stats["launches"] == launches, stats
        if device == "cpu":
            assert stats["target"] == "cpu4" and stats["submissions"] == 0, stats
        else:
            assert stats["target"] != "cpu4" and stats["submissions"] > 0, stats
        assert output.read_bytes() == expected
        assert stats["sha256"] == hashlib.sha256(expected).hexdigest()
    print(f"{stats['target']} fresh processes launches={launches}", flush=True)


def mutations(folder, cases):
    # Mutate only disposable generated kernels. Each changed host must
    # actually run and publish the wrong result at zero turns.
    outputs = {p: p.read_text() for p in (folder / "kernels.hpp", folder / "kernels.metal")}
    for change in ("remove", "position", "first-step"):
        for path, text in outputs.items():
            prefix, marker, body = text.partition(" k1(")
            check = "bad |= !sane(r1);"
            assert marker and prefix.count(check) == 1
            prefix = prefix.replace(check, "bad |= !sane(r0);" if change == "position" else "")
            if change == "first-step":
                assert "bool bad=false;" in body
                body = body.replace("bool bad=false;", "bool bad=!sane(p1[3+i]);")
            path.write_text(prefix + marker + body)
        host = build(folder, HOST)
        for device in ("cpu", "metal"):
            try:
                fresh(host, device, cases[:2], 2)
            except AssertionError as error:
                # Distinguish a wrong success from a build or launch failure.
                run, = error.args
                assert run.returncode == 0 and json.loads(run.stdout)["launches"] == 2
                assert (folder / "prior.bin").read_bytes() == floats([1.8e38, 1., 2.])
                print(f"{device} rejected mutant {change}", flush=True)
            else:
                raise AssertionError(f"{device} missed {change}")


def check(driver, folder, mode, multiplier, steps):
    source = SOURCE.read_text().replace(
        "2.0<f32> * positions", f"{multiplier}.0<f32> * positions")
    plan = lower(driver, folder, source, mode, {"P": [1, 3], "M": [1, 1]},
                 {"count": 1, "iterations": steps})
    assert plan["schedule"] == "ordered-stream" and plan["output_shape"] == [1, 3], plan
    print(f"{mode} ordered-stream factor={multiplier} steps={steps}", flush=True)
    cases = []
    for position in [(1.7e38, 1., 2.), (1.8e38, 1., 2.), (2e38, 1., 2.),
                     (1., 2., -2e38), (3., 1., 2.)]:
        data = frame(plan, P=position, M=[1.], delta=[.01])
        # The public IEEE option preserves checked FP32 storage boundaries.
        if multiplier == 2 and max(map(abs, position)) > 1.7e38:
            cases.append((1, data, b""))
            continue
        # A single body has no self-acceleration. Round at each operation.
        values = [f32(x) for x in position]
        if steps:
            values = [f32(x + f32(f32(.01) * f32(multiplier * x))) for x in values]
        cases.append((0, data, floats(values)))
    host = build(folder, HOST)
    for device in ("cpu", "metal"):
        fresh(host, device, cases, 2 + steps)
    retry(folder, cases)
    if (mode, multiplier, steps) == ("checked", 2, 0):
        mutations(folder, cases)


def denominator(driver, folder):
    # The checked square of a displacement overflows, yet division by
    # the resulting infinite norm would return a finite zero contribution.
    n = 17
    plan = lower(driver, folder, SOURCE.read_text(), "checked", {"P": [n, 3], "M": [n, 1]},
                 {"count": n, "iterations": 1})
    print("checked ordered-stream denominator and partial CPU shard", flush=True)
    def sample(x):
        return frame(plan, P=[x, 0., 0.] + [0.] * (3 * n - 3), M=[1.] * n, delta=[0.])
    valid = (0, sample(0.), floats([0.] * (3 * n)))
    retry(folder, [valid, (1, sample(2e19), b""), valid])


def reduction(driver, folder):
    # Every term is finite. A checked row sum can overflow before its
    # reciprocal maps infinity back to zero.
    plan = lower(driver, folder, (FIXTURES / "fp32-reduction.mec").read_text(),
                 "checked", {"P": [2, 3], "M": [2, 1]}, {"count": 2, "iterations": 1})
    print("checked row sum before reciprocal", flush=True)
    def sample(weight):
        return frame(plan, P=[0.] * 6, M=[weight] * 2, delta=[1.])
    valid = (0, sample(1.), floats([.5] * 6))
    retry(folder, [valid, (1, sample(2e38), b""), valid])


def grid(driver, folder):
    plan = lower(driver, folder, (FIXTURES / "fp32-grid.mec").read_text(),
                 "checked", {"X": [1, 8]}, {"steps": 1})
    assert plan["schedule"] == "periodic-grid"
    print("checked periodic-grid update and RMS denominator", flush=True)
    def sample(x):
        return frame(plan, X=[x] + [1.] * 7)
    valid = (0, sample(1.), floats([2.] * 8))
    retry(folder, [valid, (1, sample(1.8e38), b""), (2, sample(1e20), b""), valid])


def filtered_grid(driver, folder):
    # The only selected cell is the eighth. An overflowing first cell in
    # the previously checked array still invalidates the invocation.
    plan = lower(driver, folder, (FIXTURES / "fp32-grid-filter.mec").read_text(),
                 "checked", {"X": [1, 8]}, {"steps": 1})
    assert plan["schedule"] == "periodic-grid"
    print("checked grid overflow before odd-cell selection", flush=True)
    valid = (0, frame(plan, X=[1.] * 8), floats([2.]))
    bad = (1, frame(plan, X=[1.8e38] + [1.] * 7), b"")
    retry(folder, [valid, bad, valid])


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: python3 scripts/test-fp32-stream.py PATH_TO_ARRAY_FP32")
    for mode, factor in (("checked", 2), ("ieee", 2), ("checked", 0)):
        for iterations in (0, 1):
            with tempfile.TemporaryDirectory() as tmp:
                check(sys.argv[1], Path(tmp), mode, factor, iterations)
    for test in (denominator, reduction, grid, filtered_grid):
        with tempfile.TemporaryDirectory() as tmp:
            test(sys.argv[1], Path(tmp))
