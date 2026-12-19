#!/usr/bin/env python3
"""Exercise the compact compiler on generated variants. No source fixture is edited."""
import argparse
import hashlib
import math
from pathlib import Path
import runpy
import struct

helpers = runpy.run_path(str(Path(__file__).with_name("qualify-polybench-proofs.py")))
FIXTURE = helpers["FIXTURE"]
ROOT = helpers["ROOT"]
emit, qualify, module, check = (helpers[k] for k in ("emit", "qualify", "module", "check"))

MARKERS = {
    "trisolv": "unseeded_ordered_solve",
    "gramschmidt": "register_projection",
    "gemver": "connected_outer_products",
    "durbin": "reflected_maps",
    "jacobi-1d": "stencil_seeds",
    "nussinov": "ordered_conditional_folds",
}


def matrix(values, columns=1):
    return {"shape": [len(values) // columns, columns], "values": values}


def size(n):
    return {"u64": n}


def dot(a, b):
    acc = 0.0
    for x, y in zip(a, b, strict=True):
        acc += x * y
    return acc


def rewrites():
    # Real lexical/structural variations on the immutable suite. On the finite
    # fixture inputs these preserve the entire output, including signed zero.
    sources = {
        "trisolv": ("a[row,j] * values[j]", "values[j] * a[row,j]"),
        "gramschmidt": ("column[i] * projection[j]", "projection[j] * column[i]"),
        "gemver": ("beta<f64> * (updated' ** y<[f64]>)", "(updated' ** y<[f64]>) * beta<f64>"),
        "durbin": ("((i < k)? | true => y[i] + next-alpha * y[k - i] | false => ((i == k)? | true => next-alpha | false => y[i]))",
                   "((i == k)? | true => next-alpha | false => ((i < k)? | true => y[i] + next-alpha * y[k - i] | false => y[i]))"),
        "jacobi-1d": ("i == 1u64 || i == size", "i == size || i == 1u64"),
        "nussinov": ("a >= b?", "b <= a?"),
    }
    for case in helpers["read"](ROOT / FIXTURE / "cases.json")["cases"]:
        name = case["name"]
        if name in sources:
            old, new = sources[name]
            text = source(name)
            check(old in text, "missing rewrite site")
            yield name, text.replace(old, new), case


def independent():
    # No fixture source or inputs are used to construct these programs.
    # Three low-rank corrections feed one adjoint product. Both the number
    # of updates and the number of consumers differ from the original case.
    m, n = 17, 11
    data = lambda length, k: [((i * 11 + k) % 23 - 11) / 32 for i in range(length)]
    inputs = {"basis": matrix(data(m*n, 7), n), "sample": matrix(data(m, 8)),
              "prior": matrix(data(n, 11)), "gain": 0.75}
    weights = inputs["basis"]["values"][:]
    for k, (row, column) in enumerate([("p", "s"), ("q", "t"), ("r", "u")]):
        left, right = data(m, 3*k), data(n, 5*k+1)
        inputs[row], inputs[column] = matrix(left), matrix(right)
        for i, a in enumerate(left):
            for j, b in enumerate(right):
                weights[i*n+j] += a * b
    expected = [inputs["gain"] * dot(weights[j::n], inputs["sample"]["values"]) -
                inputs["prior"]["values"][j] for j in range(n)]
    text = """bank := basis<[f64]:17,11> + p<[f64]:17,1> ** s<[f64]:11,1>' + q<[f64]:17,1> ** t<[f64]:11,1>' + r<[f64]:17,1> ** u<[f64]:11,1>'
gain<f64> * (bank' ** sample<[f64]:17,1>) - prior<[f64]:11,1>
"""
    yield "adjoint-calibration", "gemver", text, inputs, expected, [[n, 1]], True

    # A causal energy detector. The output feeds the next filter window.
    # Its nonlinear epilogue uses the mixture twice and never divides.
    n = 23
    taps, signal = data(n*n, 4), data(n, 13)
    outputs = []
    for i in range(n):
        power = dot(taps[i*n:i*n+i], outputs) + signal[i]
        outputs.append((power * power) * taps[i*n+i])
    text = """+> stats
#Energy(taps<[f64]:23,23>, signal<[f64]:23,1>, seed<[f64]:23,1>, stop<u64>) => <[f64]:23,1>
  | :Step(history<[f64]:23,1>, at<u64>)
  | :End(history<[f64]:23,1>).
#Energy(taps, signal, seed, stop) -> :Step(seed, 1u64)
  :Step(history, at)
    | at <= stop -> {
        prior := (at == 1u64? | true => 0.0 | false => stats/sum/column([history[t] * taps[at,t] | t <- 1u64..at])[1u64])
        mixed := prior + signal[at]
        energy := (mixed * mixed) * taps[at,at]
        ~out := history
        out[at] = energy
      } -> :Step(out, at + 1u64)
    | * -> :End(history)
  :End(history) => history.
#Energy(filter<[f64]:23,23>, waveform<[f64]:23,1>, initial<[f64]:23,1>, length<u64>)
"""
    inputs = dict(filter=matrix(taps, n), waveform=matrix(signal), initial=matrix([0.]*n), length=size(n))
    yield "causal-energy", "trisolv", text, inputs, outputs, [[n, 1]], True

    # The next prefix is mixed with its mirror. This has no dot product,
    # coefficient recurrence, or read-only weighting vector.
    n = 33
    values = data(n, 5)
    inputs = dict(signal=matrix(values[:]), length=size(n), anchor=0.125)
    values[0] = inputs["anchor"]
    for k in range(1, n):
        values[:k+1] = [(values[i] - values[k-i-1])*0.5 for i in range(k)] + [0.125]
    text = """#Mirror(v<[f64]:33,1>, span<u64>, edge<f64>) => <[f64]:33,1>
  | :Begin(v<[f64]:33,1>)
  | :Mix(v<[f64]:33,1>, width<u64>)
  | :Finish(v<[f64]:33,1>).
#Mirror(v, span, edge) -> :Begin(v)
  :Begin(v) -> {
        ~first := v
        first[1u64] = edge
      } -> :Mix(first, 2u64)
  :Mix(v, width)
    | width <= span -> {
        mixed := [((i == width)? | true => edge | false => ((i < width)? | true => (v[i] - v[width - i]) * 0.5 | false => v[i])) | i <- 1u64..=33u64]'
      } -> :Mix(mixed, width + 1u64)
    | * -> :Finish(v)
  :Finish(v) => v.
#Mirror(signal<[f64]:33,1>, length<u64>, anchor<f64>)
"""
    yield "mirror-contrast", "durbin", text, inputs, values, [[n, 1]], True
    # An extra unit on the reverse index crosses component boundaries.
    # The endpoint is still a valid old cell, so generic execution must work.
    shifted = inputs["signal"]["values"][:]
    shifted[0] = inputs["anchor"]
    for k in range(1, n):
        shifted[:k+1] = [(shifted[i] - shifted[k-i])*0.5 for i in range(k)] + [0.125]
    yield ("cross-pair-read", "durbin", text.replace("width - i]", "width - i + 1u64]"),
           inputs, shifted, [[n, 1]], False)


def cases():
    yield from independent()
    # A row-dependent linear filter, including both parities beyond the former
    # fixed extent cutoff. Feeding a neighboring row must defeat the proof.
    for n, neighbor in [(137, False), (138, False), (9, True)]:
        data = [1 + i / 1024 if i == j else ((i + 3*j) % 7 - 3) / 512
                for i in range(n) for j in range(n)]
        b = [(i % 13 - 4) / 64 for i in range(n)]
        output = []
        for i in range(n):
            acc = dot(data[i*n:i*n+i], output)
            output.append((b[0 if neighbor else i] + acc) * data[i*n+i])
        text = source("trisolv").replace("40", str(n)).replace(
            "(rhs[row] - total) / a[row,row]", "(rhs[row] + total) * a[row,row]")
        if neighbor:
            text = text.replace("rhs[row]", "rhs[1u64]")
        inputs = {"n": size(n), "L": matrix(data, n), "b": matrix(b), "x": matrix([0.] * n)}
        yield f"linear-filter-{n}", "trisolv", text, inputs, output, [[n, 1]], not neighbor

    # Three products on a rectangular bank. The final product reads its
    # transposed view again. Each expression is evaluated in source order.
    m, n = 13, 9
    v = lambda length, seed: [((seed + 7*i) % 17 - 8) / 16 for i in range(length)]
    inputs = {k: matrix(v(length, seed)) for seed, (k, length) in enumerate([
        ("u1", m), ("v1", n), ("u2", m), ("v2", n), ("y", m), ("x", n), ("z", n), ("w", m)])}
    inputs.update(A=matrix(v(m*n, 2), n), alpha=-0.25, beta=0.125)
    col = lambda k: inputs[k]["values"]
    a = [[col("A")[i*n+j] + col("u1")[i]*col("v1")[j] + col("u2")[i]*col("v2")[j]
          for j in range(n)] for i in range(m)]
    x = [col("x")[j] + inputs["beta"]*dot(c, col("y")) + col("z")[j] for j, c in enumerate(zip(*a))]
    y = [col("w")[i] + inputs["alpha"]*dot(r, x) for i, r in enumerate(a)]
    z = [col("z")[j] - inputs["beta"]*dot(c, y) for j, c in enumerate(zip(*a))]
    prefix, last = source("gemver").strip().rsplit("\n", 1)
    yield "rectangular-feedback", "gemver", (prefix + "\nnext-w := " + last +
        "\nz - beta * (updated' ** next-w)\n"), inputs, z, [[n, 1]], True
    # Five stages force reuse of both ping-pong banks on a non-square
    # matrix. The final output has the opposite extent from stage four.
    fourth = [col("w")[i] + inputs["alpha"]*dot(r, z) for i, r in enumerate(a)]
    fifth = [col("x")[j] - inputs["beta"]*dot(c, fourth) for j, c in enumerate(zip(*a))]
    chain = (prefix + "\nnext-w := " + last +
             "\nresidual := z - beta * (updated' ** next-w)" +
             "\nresponse := w + alpha * (updated ** residual)" +
             "\nx - beta * (updated' ** response)\n")
    yield "feedback-five", "gemver", chain, inputs, fifth, [[n, 1]], True
    yield "escaping-feedback", "gemver", (prefix + "\nnext-w := " + last +
        "\n(next-x, next-w)\n"), inputs, x+y, [[n, 1], [m, 1]], False

    # Residual amplification in place of orthogonalization. Reverse both
    # factor operands and use one additional dependent arithmetic node.
    m, n = 12, 7
    data = [float(i == j) + ((i*11+j*5) % 13 - 6)/128 for i in range(m) for j in range(n)]
    r, q = [0.]*(n*n), [0.]*(m*n)
    inputs = dict(A=matrix(data[:], n), R=matrix(r[:], n), Q=matrix(q[:], n), n=size(n), m=size(m))
    for j in range(n):
        column = data[j::n]
        norm = math.sqrt(dot(column, column))
        r[j*n+j] = norm
        unit = [x/norm for x in column]
        q[j::n] = unit
        for k in range(j+1, n):
            coeff = dot(unit, data[k::n])
            r[j*n+k] = coeff
            for i in range(m):
                old = data[i*n+k]
                data[i*n+k] = coeff*unit[i] + old*old
    text = source("gramschmidt").replace("20", str(m)).replace("30", str(n)).replace(
        "a[i,j] - column[i] * projection[j]", "projection[j] * column[i] + a[i,j] * a[i,j]")
    yield "amplification", "gramschmidt", text, inputs, data+r+q, [[m, n], [n, n], [m, n]], True
    # Reading the pivot instead of the residual cell invalidates the binding.
    data, r, q = (inputs[k]["values"][:] for k in ["A", "R", "Q"])
    for j in range(n):
        column = data[j::n]
        norm = math.sqrt(dot(column, column))
        r[j*n+j] = norm
        unit = [x/norm for x in column]
        q[j::n] = unit
        for k in range(j+1, n):
            coeff = dot(unit, data[k::n])
            r[j*n+k] = coeff
            for i in range(m):
                data[i*n+k] = coeff*unit[i] + data[i*n+j]*data[i*n+k]
    cross = text.replace("a[i,j] * a[i,j]", "a[i,k] * a[i,j]")
    yield "cross-column-read", "gramschmidt", cross, inputs, data+r+q, [[m, n], [n, n], [m, n]], False

    # A different stencil, with distinct boundary values and a width that
    # was previously outside the supported range.
    n = 42
    for label, weight in [("transport", 0.5), ("unbounded-growth", 1.0)]:
        a, b = v(n, 0), v(n, 3)
        inputs = dict(A=matrix(a[:]), B=matrix(b[:]), n=size(n), tsteps=size(5))
        text = source("jacobi-1d").replace("30", str(n))
        for k in ["a", "b"]:
            text = text.replace(f"0.33333 * ({k}[i - 1u64] + {k}[i] + {k}[i + 1u64])",
                                f"{weight} * {k}[i] + 0.125 * ({k}[i + 1u64] - {k}[i - 1u64])")
        for _ in range(5):
            for old, new in [(a, b), (b, a)]:
                new[1:-1] = [weight*old[i] + 0.125*(old[i+1] - old[i-1]) for i in range(1, n-1)]
        yield label, "jacobi-1d", text, inputs, a, [[n, 1]], weight == 0.5

    n = 57
    r, y = [x/16 for x in v(n, 7)], [0.]*n
    inputs = dict(r=matrix(r), y=matrix(y[:]), n=size(n))
    y[0] = alpha = -r[0]
    beta = 1.
    for k in range(1, n):
        beta = (1. - alpha*alpha)*beta
        alpha = -(r[k] + dot(r[:k][::-1], y[:k])) / beta
        y[:k+1] = [(y[k-i-1] - y[i])*alpha + y[i] for i in range(k)] + [alpha]
    text = source("durbin").replace("40", str(n)).replace(
        "y[i] + next-alpha * y[k - i]", "(y[k - i] - y[i]) * next-alpha + y[i]")
    yield "reflected-mixing", "durbin", text, inputs, y, [[n, 1]], True

    # A min-product interval recurrence. The term is on the left of the
    # comparison, and equality selects the previous value.
    n = 19
    a = [0.5 + abs(x) for x in v(n*n, 4)]
    inputs = dict(table=matrix(a[:], n), seq=matrix([0.]*n), n=size(n))
    for i in reversed(range(n)):
        for j in range(i+1, n):
            best = max(a[i*n+j], a[i*n+j-1], a[(i+1)*n+j], a[(i+1)*n+j-1])
            for k in range(i+1, j):
                term = a[i*n+k]*a[(k+1)*n+j]
                best = term if term < best else best
            a[i*n+j] = best
    text = "least(a<f64>, b<f64>) => <f64> := (b < a? | true => b | false => a).\n" + source("nussinov")
    text = text.replace("60", str(n)).replace("most(best, table[i,k] +", "least(best, table[i,k] *")
    yield "min-product", "nussinov", text, inputs, a, [[n, n]], True
    # Equal signed zeros compare alike, but the selected operand is observable.
    # The previous value wins equality. A hardware min can lose its sign.
    a = [-0.0 if i % 2 else 0.0 for i in range(n*n)]
    inputs = dict(table=matrix(a[:], n), seq=matrix([0.]*n), n=size(n))
    for i in reversed(range(n)):
        for j in range(i+1, n):
            best = max(a[i*n+j], a[i*n+j-1], a[(i+1)*n+j], a[(i+1)*n+j-1] + 0.0)
            for k in range(i+1, j):
                term = a[i*n+k]*a[(k+1)*n+j]
                best = term if term < best else best
            a[i*n+j] = best
    yield "signed-zero-ties", "nussinov", text, inputs, a, [[n, n]], True
    # A match returning only its term has no selected recurrence variable.
    a = inputs["table"]["values"][:]
    for i in reversed(range(n)):
        for j in range(i+1, n):
            best = max(a[i*n+j], a[i*n+j-1], a[(i+1)*n+j], a[(i+1)*n+j-1] + 0.0)
            for k in range(i+1, j):
                best = a[i*n+k]*a[(k+1)*n+j]
            a[i*n+j] = best
    yield ("no-carried-selection", "nussinov", text.replace("b < a? | true => b | false => a",
           "b < a? | true => b | false => b"), inputs, a, [[n, n]], False)


def source(name):
    return (ROOT / FIXTURE / (name + ".mec")).read_text()


def find(obj, key):
    if isinstance(obj, list):
        for child in obj:
            yield from find(child, key)
    elif isinstance(obj, dict):
        if key in obj:
            yield obj[key]
        for child in obj.values():
            yield from find(child, key)


def run(args):
    args.out.mkdir(parents=True, exist_ok=True)
    validator = module(args.repo / "scripts/qualify-polybench-compact-call.py")
    records, failed = {}, []
    variants = list(cases())
    reference = {}
    if args.reference:
        controls = helpers["read"](args.reference / "objects.json")["cases"]
        for name, text, case in rewrites():
            base = controls[name]["enabled"]["original"]["calls"]["entry"]
            label = "rewrite-" + name
            reference[label] = base["liveout_sha256"]
            variants.append((label, name, text, case["inputs"], case["expected"], base["shapes"], True))
    for label, name, text, inputs, expected, shapes, eligible in variants:
        if args.case and label not in args.case:
            continue
        dest = args.out / label
        dest.mkdir(exist_ok=True)
        src = dest / "variant.mec"
        src.write_text(text)
        case = dict(name=label, inputs=inputs, expected=expected)
        record = records[label] = {}
        try:
            for form in ("original", "decoded"):
                folder = dest / form
                meta = emit(args.repo, args.driver, folder, src, case, form)
                key = MARKERS[name]
                selected = any(find(meta, key))
                packets = validator.packets(case, meta, shapes)
                actual = qualify(args.repo, folder, case, shapes, packets, ["entry"])["entry"]
                exact = hashlib.sha256(b"".join(struct.pack(">d", v) for v in expected)).hexdigest()
                exact = reference.get(label, exact)
                record[form] = dict(object=meta["object_sha256"], selected=selected, marker=key,
                                    exact=actual["liveout_sha256"] == exact, cells=actual["cells"],
                                    max_absolute_error=actual["max_absolute_error"])
                print(label, form, record[form], flush=True)
                check(record[form]["exact"], "output bits differ from oracle")
                if not args.baseline:
                    check(selected == eligible, "unexpected schedule selection")
            check(record["original"]["object"] == record["decoded"]["object"], "decode changed object")
        except Exception as exc:
            failed.append(label)
            print(label, str(exc)[-1100:], flush=True)
    helpers["write"](args.out / "results.json", records)
    check(not failed, failed)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo", type=Path, default=ROOT)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--driver", type=Path, required=True)
    p.add_argument("--case", action="append")
    p.add_argument("--reference", type=Path, help="also check six rewrites against these qualified live outputs")
    p.add_argument("--baseline", action="store_true")
    args = p.parse_args()
    args.repo, args.out, args.driver = (v.resolve() for v in (args.repo, args.out, args.driver))
    run(args)
