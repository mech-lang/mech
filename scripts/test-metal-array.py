"""Run unrelated rectangular programs on Metal. Compare every result with Python."""
import json
import math
import random
import runpy
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
HOST = SCRIPTS.parent / "hosts/gpu/src/array_aot/metal/MetalArray.swift"
PRODUCTS = runpy.run_path(str(SCRIPTS / "test-array-aot.py"))["PRODUCTS"]

SINGLE = """x := samples<[f32]>
y := projection<[f32]>
[(x[i,:] ** y)' | i <- 1u64..=rows<u64>]'
"""
ARITHMETIC = """x := samples<[f32]>
[(x[i,:] * x[i,:] - x[i,:])' | i <- 1u64..=rows<u64>]'
"""
SINE = """+> math
x := first<[f32]>
y := second<[f32]>'
z := third<[f32]>
[(math/sin(x[i,:] ** y) ** z)' | i <- 1u64..=rows<u64>]'
"""
NORMALIZE = PRODUCTS.replace("x < y", "x > y").replace("math/sqrt", "math/exp")


def matmul(a, b):
    return [[sum(x*y for x, y in zip(row, col, strict=True))
             for col in zip(*b, strict=True)] for row in a]


def main(driver):
    if not __debug__:
        raise ValueError("checks require Python assertions")
    with tempfile.TemporaryDirectory() as work:
        tmp = Path(work)
        host = tmp / "host"
        subprocess.run(["swiftc", HOST, SCRIPTS / "metal-array-test/main.swift", "-o", host],
                       check=True)

        def check(code, inputs, expected=None, *, schedule=None, fault=False):
            with tempfile.TemporaryDirectory(dir=tmp) as directory:
                folder = Path(directory)
                source = folder / "unnamed.mec"
                source.write_text(code)
                shapes = {k: [len(v), len(v[0])] for k, v in inputs.items()}
                result = subprocess.run([driver, source, folder, "metal", json.dumps(shapes)],
                                        text=True, capture_output=True, timeout=30)
                plan = folder / "plan.json"
                if expected is None:
                    assert result.returncode > 0 and "panicked" not in result.stderr, result
                    assert not plan.exists(), "rejected program produced a GPU plan"
                    return
                assert result.returncode == 0, result.stderr
                meta = json.loads(plan.read_text())
                assert meta == json.loads(result.stdout) and meta["profile"] == "metal"
                if schedule:
                    assert meta["schedule"]["kind"] == schedule, meta["schedule"]["kind"]
                assert meta["layout"]["element"] == "f32"
                rows, columns = len(expected), len(expected[0])
                assert meta["layout"]["output_shape"] == [rows, columns]
                data = {k: [x for row in v for x in row] for k, v in inputs.items()}
                (folder / "inputs.json").write_text(json.dumps(data, allow_nan=False))
                run = subprocess.run([host, folder, str(rows), str(rows * columns)],
                                     timeout=60, capture_output=True)
                if fault:
                    assert run.returncode == 1 and b"nonfinite" in run.stderr, run
                    assert not (folder / "result.bin").exists()
                    return
                assert run.returncode == 0, run.stderr
                output = struct.unpack(f"<{rows * columns}f", (folder / "result.bin").read_bytes())
                for i, actual in enumerate(output):
                    reference = expected[i // columns][i % columns]
                    assert math.isfinite(actual) and abs(actual - reference) <= 2e-6, (i, actual, reference)

        # Distinct row widths and dyadic inputs expose transposition and
        # argument-order mistakes without conflating them with FP32 input casts.
        x = [[(3*i - 5*j + 1) / 16 for j in range(3)] for i in range(7)]
        y = [[(7*i + 2*j - 8) / 16 for j in range(5)] for i in range(3)]
        single = dict(samples=x, projection=y)
        check(SINGLE, single, matmul(x, y))
        check(ARITHMETIC, dict(samples=x), [[a*a - a for a in row] for row in x])

        # Two products with a minimum, square root and row normalization.
        b = [[((3*i + 5*j) % 17 - 8) / 16 for j in range(3)] for i in range(11)]
        c = [[((9*i + 7*j) % 23 - 11) / 16 for j in range(5)] for i in range(11)]
        mixed = dict(first=x, second=b, third=c)
        weights = []
        for row in matmul(x, list(zip(*b))):
            w = [math.sqrt(t - min(row)) for t in row]
            weights.append([v / sum(w) for v in w])
        check(PRODUCTS, mixed, matmul(weights, c))

        # Exercise fusion across multiple tiles with four different extents.
        # The reduction-free sine program uses the same streamed contractions.
        rng = random.Random(42)

        def matrix(rows, cols, scale):
            return [[rng.randrange(-32, 33) / scale for _ in range(cols)] for _ in range(rows)]

        a, b, c = matrix(64, 32, 64), matrix(256, 32, 64), matrix(256, 48, 1024)
        tensors = dict(first=a, second=b, third=c)
        scores = matmul(a, list(zip(*b)))
        sine = [[math.sin(t) for t in row] for row in scores]
        check(SINE, tensors, matmul(sine, c), schedule="stream")

        normalized, alternate = [], []
        for row in scores:
            peak = max(row)
            w = [math.exp(t - peak) for t in row]
            total, squares = sum(w), sum(t*t for t in w)
            normalized.append([t / total for t in w])
            alternate.append([t / squares for t in w])
        check(NORMALIZE, tensors, matmul(normalized, c), schedule="stream")
        # A maximum has to consume the mapped value. Push a change of
        # reference through exp, then through sqrt. Omitting the sum
        # keeps an incorrect maximum from cancelling during division.
        prefix = NORMALIZE.replace("s := a ** b", "s := math/sin(a ** b)")
        unscaled = prefix.replace("(w / stats/sum/column(w))", "w")
        roots = unscaled.replace("math/exp(s - t)", "math/sqrt(math/exp(s - t))")
        terms = [[math.exp(t - max(row)) for t in row] for row in sine]
        check(roots, tensors, matmul([[math.sqrt(t) for t in row] for row in terms], c),
              schedule="stream")
        # cos of a rescaled term cannot be recovered with a common multiplier.
        cosine = unscaled.replace("math/exp(s - t)", "math/cos(math/exp(s - t))")
        check(cosine, tensors, matmul([[math.cos(t) for t in row] for row in terms], c),
              schedule="elementary")
        # The denominator consumes a different tensor. Fusing it as a sum of
        # the numerator would silently change the program.
        different = NORMALIZE.replace("sum/column(w)", "sum/column(w * w)")
        check(different, tensors, matmul(alternate, c), schedule="elementary")

        # An initially very large score forbids unstabilized exp. A second
        # increase in the next stripe must rescale both accumulators. Use
        # an odd number of row blocks, an uncached panel, and unequal widths.
        left = [[1.] + [0.] * 15 for _ in range(96)]
        right = [[(128. if j == 3 else 130. if j == 48 else -128.)] + [0.] * 15
                 for j in range(64)]
        last = matrix(64, 24, 128)
        ratio = math.exp(-2)
        expected = [(v + ratio * u) / (1 + ratio) for u, v in zip(last[3], last[48])]
        check(NORMALIZE, dict(first=left, second=right, third=last),
              [expected] * 96, schedule="stream")

        # A conservative bound may fail on a perfectly valid product.
        # The conditional kernel must then compute the result with checks.
        large = [[v[0] * 2**40] + v[1:] for v in left]
        tiny = [[v[0] / 2**40] + v[1:] for v in right]
        check(NORMALIZE, dict(first=large, second=tiny, third=last),
              [expected] * 96, schedule="stream")

        # Exp can hide -infinity. Exercise both a failed product and a
        # failed shift with otherwise finite inputs on both schedules.
        for n, schedule in [(96, "stream"), (95, "elementary")]:
            for scale, peak in [(2., 0.), (1., 3e38)]:
                first = [[scale] + [0.] * 15] + left[1:n]
                second = [row[:] for row in right]
                second[0][0], second[63][0] = -3e38, peak
                check(NORMALIZE, dict(first=first, second=second, third=last),
                      [expected] * n, schedule=schedule, fault=True)

        # A safe first contraction says nothing about the final matrix.
        bare = SINE.replace("math/sin(x[i,:] ** y)", "(x[i,:] ** y)")
        overflow = dict(first=left, second=[[1.] * 16] * 64, third=[[3e38] * 24] * 64)
        check(bare, overflow, [expected] * 96, schedule="stream", fault=True)

        # A common row factor can multiply the result too. Exercise this
        # independently of the exponential shift and max-fold proof.
        scaled = SINE.replace("[(math/sin(x[i,:] ** y) ** z)'", """scale(q<[f32]>, kt<[f32]>, v<[f32]>) => (out<[f32]>) :=
  w := math/sin(q ** kt)
  out := (w * stats/sum/column(w)) ** v.
[scale(x[i,:], y, z)'""")
        scaled = "+> stats\n" + scaled
        smaller = [[t/256 for t in row] for row in c]
        check(scaled, dict(tensors, third=smaller),
              matmul([[t * sum(row) for t in row] for row in sine], smaller), schedule="stream")

        # A row sum of arbitrary signs might vanish. A working test
        # input cannot serve as a static proof that division is valid.
        positive = dict(first=[[1.] * 16 for _ in range(32)],
                        second=[[1./16] * 16 for _ in range(64)], third=last)
        divided = scaled.replace("w * stats", "w / stats")
        check(divided, positive, [[sum(col)/64 for col in zip(*last)]] * 32,
              schedule="elementary")
        check(SINGLE.replace("1u64..=", "2u64..="), single)
        check(SINGLE.replace("x[i,:]", "x[1u64,:]"), single)
        check(SINGLE, dict(single, projection=y[:-1]))
        check(PRODUCTS, dict(mixed, third=c[:-1]))
        check(PRODUCTS.replace("u[1u64]", "u[2u64]"), mixed)
        check(PRODUCTS.replace("true => x", "true => x + y"), mixed)
        print("checked elementary and streamed Metal products, row arithmetic, reductions and rejections")


if __name__ == "__main__":
    main(sys.argv[1])
