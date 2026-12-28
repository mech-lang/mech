"""Check graph-derived CPU schedules independently of the benchmark files."""
import json
import math
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

# A two-component linear interaction with a nonzero initial carrier. This
# exercises the same scheduling class as inverse-distance interactions.
STREAM = """+> stats
field(x<[f64]:_,2>, w<[f64]:_,1>, j<u64>) => (a<[f64]>) :=
  a := stats/sum/row(w * (x - x[j,:])).

#Evolve(x<[f64]:_,2>, y<[f64]:_,2>, w<[f64]:_,1>, h<f64>, size<u64>, k<u64>) => <[f64]:_,2>
  | :Again(a<[f64]:_,2>, b<[f64]:_,2>, left<u64>)
  | :End(z<[f64]:_,2>).
#Evolve(x, y, w, h, size, k) -> :Again(x, y, k)
  :Again(a, b, left)
    | left > 0u64 -> {
        z := [field(a, w, j)' | j <- 1u64..=size]'
      } -> :Again(a - h * b, b + h * z, left - 1u64)
    | * -> :End(a)
  :End(z) => z.

data := points<[f64]:_,2>
#Evolve(data, 0.5 * data, weights<[f64]:_,1>, rate<f64>, length<u64>, runs<u64>)
"""

# Nonlinear field with an ordered sum over components.
PAIRS = "+> math\n" + STREAM.replace(
    "  a := stats/sum/row(w * (x - x[j,:])).",
    """  d := x - x[j,:]
  t := math/sqrt(stats/sum/column(d * d)) + 0.125
  den := t * t * t
  a := stats/sum/row((d * w) / den).""",
)


# Use a minimum and a different unary transform. Both contractions are
# rectangular, so the logical axes cannot be exchanged accidentally.
PRODUCTS = """+> math
+> stats
smaller(x<f64>, y<f64>) => <f64> := (x < y? | true => x | false => y).
mix(a<[f32]>, b<[f32]>, c<[f32]>) => (out<[f32]>) :=
  s := a ** b
  u<[f64]> := s
  low := sequence/fold(u, u[1u64], smaller)
  m := [low]
  t<[f32]> := m
  w := math/sqrt(s - t)
  out := (w / stats/sum/column(w)) ** c.

x := first<[f32]>
y := second<[f32]>'
z := third<[f32]>
[mix(x[i,:], y, z)' | i <- 1u64..=rows<u64>]'
"""


def main(driver):
    if not __debug__:
        raise ValueError("checks require Python assertions")
    with tempfile.TemporaryDirectory() as work:
        tmp = Path(work)
        src = tmp/"unnamed.mec"

        def emit(code, shapes, workers=3, reject=False):
            src.write_text(code)
            result = subprocess.run([driver, src, tmp, "array", json.dumps(shapes), str(workers)],
                                    capture_output=True, text=True)
            if reject:
                assert result.returncode != 0 and "panicked" not in result.stderr, result
                return
            assert result.returncode == 0, result.stderr
            meta = json.loads(result.stdout)
            args = ["rustc", "--edition=2024", "-Dwarnings", "-O", tmp/"runner.rs", "-o", tmp/"run"]
            for name in meta["objects"]:
                args += ["-C", f"link-arg={tmp / (name+'.o')}"]
            subprocess.run(args, check=True)
            return meta["layout"]

        def invoke(layout, inputs, reject=False, truncate=False, raw=False):
            buf = bytearray(layout["input_bytes"])
            fmt = {"f32": "f", "f64": "d", "u64": "Q"}
            for port in layout["inputs"]:
                words = inputs[port["name"]]
                struct.pack_into(f"<{len(words)}"+fmt[port["element"]], buf, port["offset"], *words)
            if truncate:
                buf.pop()
            run = subprocess.run([tmp/"run", str(layout["output_bytes"]), str(layout["scratch_bytes"]),
                                  str(layout["workers"]), "2"], input=buf, capture_output=True, timeout=10)
            if reject:
                assert run.returncode and not run.stdout, run
                return
            assert run.returncode == 0, run.stderr
            if raw:
                return run.stdout[16:]
            return [x for x, in struct.iter_unpack("<"+fmt[layout["element"]], run.stdout[16:])]

        n = 19
        shapes = dict(points=[n,2], weights=[n,1])
        x = list(range(-n, n))
        weights = [(i % 5 - 1)/8 for i in range(n)]
        inputs = dict(points=x, weights=weights, length=[n], rate=[0.25], runs=[4])
        layout = emit(STREAM, shapes)
        assert invoke(layout, dict(inputs, runs=[0])) == x
        a, b = x, [v*0.5 for v in x]
        for _ in range(4):
            z = [sum(w*(a[2*i+j%2]-v) for i,w in enumerate(weights)) for j,v in enumerate(a)]
            a, b = [v-0.25*w for v,w in zip(a,b)], [v+0.25*w for v,w in zip(b,z)]
        assert invoke(layout, inputs) == a
        invoke(layout, dict(inputs, length=[n-1]), reject=True)
        # The reduction overflows on a subset of workers. All workers
        # must finish without publishing a result or hanging at a barrier.
        invoke(layout, dict(inputs, points=[1e308, -1e308, -1e308] + x[3:]), reject=True)
        invoke(layout, dict(inputs, rate=[1e308]), reject=True)
        invoke(layout, dict(inputs, runs=[2**64-1]), reject=True)
        invoke(layout, inputs, reject=True, truncate=True)
        emit(STREAM, dict(shapes, weights=[n-1,1]), reject=True)
        emit(STREAM.replace("left - 1u64", "left - 2u64"), shapes, reject=True)
        emit(STREAM.replace(":End(a)", ":End(b)"), shapes, reject=True)
        emit(STREAM.replace("1u64..=", "2u64..="), shapes, reject=True)
        emit(STREAM.replace("x[j,:]", "x[1u64,:]"), shapes, reject=True)
        # Uneven last block, negative and repeated coordinates, and non-unit
        # weights. Test both a failed initial guard and a later guard failure.
        rows = 520
        vec = [((i * 17) % 73 - 36) / 16 for i in range(rows * 2)]
        vec[:4] = [0., -0., -0., 0.]
        sizes = dict(points=[rows, 2], weights=[rows, 1])
        sample = dict(points=vec, length=[rows], rate=[0.003], weights=[1.] * rows, runs=[5])
        cases = [
            dict(sample, runs=[0]),
            dict(sample, runs=[1]),
            sample,
            dict(sample, weights=[-2.5] * rows),
            dict(sample, weights=[1.] * (rows - 1) + [0.5]),
            dict(sample, points=[1e31] + vec[1:]),
            dict(sample, rate=[1e31], runs=[3]),
        ]
        # The schedule needs 64 rows per worker. Use the very same source
        # and force the ordinary stream by giving it nine workers.
        ordered = emit(PAIRS, sizes, workers=9)
        assert ordered["scratch_bytes"] == rows * 8 * 8
        controls = [invoke(ordered, case, raw=True) for case in cases]
        for workers in (1, 3, 4):
            paired = emit(PAIRS, sizes, workers=workers)
            assert paired["scratch_bytes"] > ordered["scratch_bytes"]
            for index, (case, control) in enumerate(zip(cases, controls)):
                assert invoke(paired, case, raw=True) == control, (workers, index)

        # Sharing depends on exchange parity, independent of distance,
        # exponent, spelling and column count. All formulas below go
        # through the original stream as well as the paired schedule.
        def field(expr):
            return "+> math\n" + STREAM.replace(
                "a := stats/sum/row(w * (x - x[j,:])).",
                f"d := x - x[j,:]\n  a := stats/sum/row({expr}).",
            )

        for width, expr in [
            (2, "w * d"),
            (2, "d * w * (x + x[j,:])"),
            (4, "((d * d) * d) * w"),
            (3, "(d * w) / (stats/sum/column(d * d) + 0.75)"),
        ]:
            code = field(expr).replace("_,2>", f"_,{width}>")
            geometry = dict(sizes, points=[rows, width])
            xyz = [((i * 31) % 83 - 41) / 29 for i in range(rows * width)]
            xyz[:2] = [0., -0.]
            values = dict(sample, points=xyz, weights=[-0.7] * rows, rate=[0.00001], runs=[4])
            ordinary = emit(code, geometry, workers=9)
            ref = invoke(ordinary, values, raw=True)
            paired = emit(code, geometry, workers=3)
            assert paired["scratch_bytes"] > ordinary["scratch_bytes"], expr
            assert invoke(paired, values, raw=True) == ref, expr

        # Even terms, mixed parity, unproved divisors, invalid square
        # roots and potentially nonfinite intermediates must decline.
        for expr in ["(d * d) * w", "d * w + w", "(d * w) / (d * d)",
                     "(d * w) / math/sqrt(d * d - 1.0)",
                     "(d * w) * (d * d) * (d * d) * (d * d) * (d * d) * (d * d)"]:
            code = field(expr)
            assert emit(code, sizes)["scratch_bytes"] == ordered["scratch_bytes"], expr

        shapes = dict(first=[n,2], second=[11,2], third=[11,9])
        layout = emit(PRODUCTS, shapes)
        data = dict(first=[1,2]*n, second=[j for i in range(11) for j in (i*i,1)],
                    third=list(range(99)), rows=[n])
        output = invoke(layout, data)
        assert len(output) == n*9
        for j,v in enumerate(output):
            assert math.isclose(v, sum(i*(9*i+j%9) for i in range(11))/55, rel_tol=2e-6), v
        invoke(layout, dict(data, rows=[n+1]), reject=True)
        emit(PRODUCTS, dict(shapes, second=[11,3]), reject=True)
        emit(PRODUCTS, dict(shapes, third=[10,9]), reject=True)
        emit(PRODUCTS.replace("u[1u64]", "u[2u64]"), shapes, reject=True)
        emit(PRODUCTS.replace("sum/column(w)", "sum/column(s)"), shapes, reject=True)
        emit(PRODUCTS, shapes, workers=0, reject=True)

        # The extra query in the second call forces the scalar row path.
        # All earlier queries have identical inputs. Compare their bits,
        # including across independent worker partitions and a short
        # output tile. Vary the predicate, maps and unary function.
        for predicate, transform, final in [
            ("<", "math/sqrt(s - t)", "w /"),
            (">", "math/exp(s - t)", "w /"),
            ("<=", "math/sin(s + t)", "w *"),
            (">=", "math/cos(s * t)", "w -"),
        ]:
            program = (PRODUCTS.replace("x < y", f"x {predicate} y")
                       .replace("math/sqrt(s - t)", transform)
                       .replace("w /", final))
            outputs = []
            for size in [24, 25]:
                shapes = dict(first=[size, 5], second=[16, 5], third=[16, 11])
                layout = emit(program, shapes, workers=4)
                rounded = (size + 7) // 8 * 8
                shared = (rounded + 16) * 5 + 16 * 16
                buffers = 1 if size == 24 else 2
                assert layout["scratch_bytes"] == 4 * (shared + 4 * (buffers * 8 * 16 + 64))
                data = dict(first=[(i * 37 % 43 - 21) / 16 for i in range(size * 5)],
                            second=[(i * 13 % 47 - 23) / 32 for i in range(16 * 5)],
                            third=[(i * 11 % 31 - 15) / 8 for i in range(16 * 11)],
                            rows=[size])
                result = invoke(layout, data, raw=True)
                assert len(result) == size * 11 * 4
                assert all(math.isfinite(x) for x, in struct.iter_unpack("<f", result))
                outputs.append(result[:24 * 11 * 4])
                if predicate == ">" and size == 24:
                    invoke(layout, dict(data, rows=[23]), reject=True)
                    invoke(layout, data, reject=True, truncate=True)
                if predicate == ">":
                    # A negative infinite product of finite inputs would
                    # disappear under exp. Also check a finite product whose
                    # subtraction overflows, and nonfinite final values.
                    first = [1., 0., 0., 0., 0.] * size
                    # A failed bound alone cannot reject a valid product.
                    large = dict(data, first=[x * 2**40 for x in data["first"]],
                                 second=[x / 2**40 for x in data["second"]])
                    assert invoke(layout, large, raw=True) == result
                    for x, y in ((2., 0.), (1., 3e38)):
                        second = [-3e38] + [0.] * 4 + [y] + [0.] * 74
                        invoke(layout, dict(data, first=[x] + first[1:], second=second), reject=True)
                    invoke(layout, dict(data, first=first, second=[0.] * 80,
                                        third=[float("inf")] * 176), reject=True)
            assert outputs[0] == outputs[1], predicate
        # There is no fixed number, kind or order of intermediate stages.
        # Check a bare product chain, unary composition, a sum on its own
        # and two distinct maps separated by a reduction. Compute all
        # expected cells independently, including a partial output tile.
        chain = """+> math
+> stats
mix(a<[f32]>, b<[f32]>, c<[f32]>) => (out<[f32]>) :=
  s := a ** b
  BODY
  out := w ** c.

x := first<[f32]>
y := second<[f32]>'
z := third<[f32]>
[mix(x[i,:], y, z)' | i <- 1u64..=rows<u64>]'
"""
        programs = [
            ("w := s", lambda row: row),
            ("w := math/cos(math/sin(s))", lambda row: [math.cos(math.sin(x)) for x in row]),
            ("w := s - stats/sum/column(s)", lambda row: [x - sum(row) for x in row]),
            ("u := math/sin(s)\n  w := math/cos(u + stats/sum/column(u))",
             lambda row: [math.cos(math.sin(x) + sum(map(math.sin, row))) for x in row]),
        ]
        for body, transform in programs:
            outputs = []
            for size in (16, 17):
                shape = dict(first=[size, 3], second=[24, 3], third=[24, 5])
                matrices = {k: [[((i*3 + j*7) % 19 - 9) / 64 for j in range(d)] for i in range(n)]
                            for k, (n, d) in shape.items()}
                data = {k: [x for row in a for x in row] for k, a in matrices.items()}
                layout = emit(chain.replace("BODY", body), shape, workers=4)
                actual = invoke(layout, dict(data, rows=[size]), raw=True)
                outputs.append(actual[:16*5*4])
                if body == "w := s":
                    # The first contraction is safe under the input bound.
                    # The last one can still overflow on finite third inputs.
                    overflow = dict(first=[1.] * (size*3), second=[1.] * (24*3),
                                    third=[3e38] * (24*5), rows=[size])
                    invoke(layout, overflow, reject=True)
                expected = []
                for left in matrices["first"]:
                    values = transform([sum(x*y for x, y in zip(left, r)) for r in matrices["second"]])
                    for col in zip(*matrices["third"]):
                        expected.append(sum(x*y for x, y in zip(values, col)))
                for x, y in zip(struct.unpack(f"<{size*5}f", actual), expected, strict=True):
                    assert abs(x - y) <= 2e-6, (body, size, x, y)
            assert outputs[0] == outputs[1], body
        # Same shape does not imply that the denominator reduces the value being mapped.
        other = "u := math/sin(s)\n  w := u - stats/sum/column(s)"
        emit(chain.replace("BODY", other), shape, reject=True)
        print("checked streamed recurrence, ordered pairs, packed and scalar rectangular products, multiple workers, tails and rejections")


if __name__ == "__main__":
    main(sys.argv[1])
