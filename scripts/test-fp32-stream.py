"""Run the experimental array_fp32 example's generated CPU and Metal schedules.

Pass the path to the built array_fp32 example on an Apple silicon Mac.
The hardware test requires both devices and a Metal SDK with precise math options.
"""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile


GPU = Path(__file__).resolve().parents[1] / "hosts/gpu"
SOURCE = GPU / "tests/fixtures/fp32-stream.mec"
HOST = GPU / "src/array_aot/fp32/run.mm"


def f32(value):
    return struct.unpack("<f", struct.pack("<f", value))[0]


def check(driver, folder, multiplier, steps):
    source = folder / "stream.mec"
    source.write_text(SOURCE.read_text().replace(
        "2.0<f32> * positions", f"{multiplier}.0<f32> * positions"))
    controls = {"count": 1, "iterations": steps}
    subprocess.run([driver, "--float-intermediates", "checked", source, folder,
                    '{"P":[1,3],"M":[1,1]}', json.dumps(controls)], check=True)
    plan = json.loads((folder / "plan.json").read_text())
    assert plan["schedule"] == "ordered-stream" and plan["constants"] == controls, plan
    assert plan["output_shape"] == [1, 3]
    host = folder / "run"
    subprocess.run(["clang++", "-std=c++20", "-O3", "-ffp-contract=off", "-fobjc-arc",
                    "-I", folder, HOST, "-framework", "Foundation", "-framework", "Metal",
                    "-o", host], check=True)
    output = folder / "prior.bin"

    def run(device, position, overflow):
        frame = bytearray(4 * plan["buffers"][0])
        fields = {"P": position, "M": (1.,), "delta": (0.01,)}
        for port in plan["inputs"]:
            values = fields.pop(port["name"])
            struct.pack_into(f"<{len(values)}f", frame, port["offset"], *values)
        assert not fields
        prior = output.read_bytes() if output.exists() else None
        result = subprocess.run([host, device, folder / "kernels.metal", "1", output],
                                input=frame, capture_output=True, timeout=45)
        if overflow:
            stage = "CPU" if device == "cpu" else "Metal"
            assert result.returncode == 1 and not result.stdout, result
            assert result.stderr.decode().strip() == f"nonfinite {stage} result", result.stderr
            assert prior is not None and output.read_bytes() == prior
            return
        assert result.returncode == 0, result.stderr
        stats = json.loads(result.stdout)
        assert stats["launches"] == 2 + steps, stats
        if device == "cpu":
            assert stats["target"] == "cpu4" and stats["submissions"] == 0, stats
        else:
            assert stats["target"] != "cpu4" and stats["submissions"] > 0, stats
        # A single body has no self-acceleration. Round each operation separately.
        values = [f32(x) for x in position]
        if steps:
            values = [f32(x + f32(f32(0.01) * f32(multiplier * x))) for x in values]
        expected = struct.pack("<3f", *values)
        assert output.read_bytes() == expected
        assert stats["sha256"] == hashlib.sha256(expected).hexdigest()
        return stats

    for device in ("cpu", "metal"):
        stats = run(device, (1.7e38, 1., 2.), False)
        run(device, (1.8e38, 1., 2.), multiplier == 2)
        run(device, (2e38, 1., 2.), multiplier == 2)
        run(device, (1., 2., -2e38), multiplier == 2)
        run(device, (3., 1., 2.), False)
        print(f"{stats['target']} checked ordered-stream multiplier={multiplier} "
              f"steps={steps} launches={stats['launches']} passed")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: python3 scripts/test-fp32-stream.py PATH_TO_ARRAY_FP32")
    for factor in (2, 0):
        for iterations in (0, 1):
            with tempfile.TemporaryDirectory() as tmp:
                check(sys.argv[1], Path(tmp), factor, iterations)
