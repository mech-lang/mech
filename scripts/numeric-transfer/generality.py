#!/usr/bin/env python3
"""Source-level checks. Each case specifies its own output and proof obligation."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import struct

v = runpy.run_path(str(Path(__file__).resolve().parents[1] / "test-polybench-proof-transfer.py"))
h = v["helpers"]
root = h["ROOT"]
matrix, size, dot, find = (v[k] for k in ("matrix", "size", "dot", "find"))
check = h["check"]
variants = {
    "cholesky": ("paired_row_updates", "a[i,k] * a[j,k]", "a[j,k] * a[i,k]"),
    "lu": ("ordered-prefix-row", "a[i,k] * a[k,col]", "a[k,col] * a[i,k]"),
    "ludcmp": ("ordered-prefix-row", "a[i,k] * a[k,col]", "a[k,col] * a[i,k]"),
    "heat-3d": ("guarded-fixed-windows", "k == 1u64 || k == size", "k == size || k == 1u64"),
    "adi": ("first_visit_rectangles", "left * p[j - 1u64]", "p[j - 1u64] * left"),
    "correlation": ("fused_ordered_sums", "value <= 0.1?", "0.1 >= value?"),
    "fdtd-2d": ("fixed-windows", "i == 20u64 || j == 30u64", "j == 30u64 || i == 20u64"),
    "jacobi-2d": ("stencil_seeds", "i == 1u64 || j == 1u64", "j == 1u64 || i == 1u64"),
    "seidel-2d": ("row_runs", "j >= size", "size <= j"),
    "symm": ("triangular_products", "i >= j", "j <= i"),
    "syr2k": ("selected_gram_epilogues", "i >= j", "j <= i"),
    "syrk": ("selected_gram_epilogues", "i >= j", "j <= i"),
    "trmm": ("triangular_products", "i < j", "j > i"),
}


def samples(count, seed=3):
    return [((i * 7 + seed) % 19 - 9) / 64 for i in range(count)]


def bits(values):
    return hashlib.sha256(b"".join(struct.pack(">d", x) for x in values)).hexdigest()


def rewrites(reference):
    for case in h["read"](root / h["FIXTURE"] / "cases.json")["cases"]:
        name = case["name"]
        if name not in variants:
            continue
        marker, old, new = variants[name]
        text = v["source"](name)
        check(old in text, name)
        item = reference[name]["enabled"]["original"]["calls"]["entry"]
        yield ("rewrite-" + name, marker, True, text.replace(old, new),
               case["inputs"], case["expected"], item["shapes"], item["liveout_sha256"])


def row_updates(n, deny):
    # A triangular response sweep with diagonal gain, no division, and
    # reversed subtraction. Reaching a future column changes the dependency.
    a = samples(n*n)
    initial = a[:]
    gain = "j" if not deny else "i"
    for r in range(n):
        for c in range(r):
            total = dot(a[r*n:r*n+c], a[c*n:c*n+c])
            a[r*n+c] = (total - a[r*n+c]) * a[c*n+(r if deny else c)]
    t = f"[f64]:{n},{n}"
    src = f"""+> stats
#Gain(x<{t}>, count<u64>) => <{t}>
  | :Step(signal<{t}>, i<u64>, j<u64>)
  | :End(signal<{t}>).
#Gain(x, count) -> :Step(x, 1u64, 1u64)
  :Step(signal, i, j)
    | i > count -> :End(signal)
    | j < i -> {{
        accum := (j == 1u64? | true => 0.0 | false => stats/sum/column([signal[i,h] * signal[j,h] | h <- 1u64..j])[1u64])
        ~out := signal
        out[i,j] = (accum - signal[i,j]) * signal[j,{gain}]
      }} -> :Step(out, i, j + 1u64)
    | * -> :Step(signal, i + 1u64, 1u64)
  :End(signal) => signal.
#Gain(input<{t}>, height<u64>)
"""
    return "paired_row_updates", src, dict(input=matrix(initial,n),height=size(n)), a, [[n,n]]


def row_folds(n, deny):
    # Accumulate signed column contrasts over the causal part of a table.
    # The negative test brings in a different output column.
    a = samples(n*n, 4)
    initial = a[:]
    for i in range(n):
        old = a[:]
        for j in range(i, n):
            total = 0.0
            for k in range(i):
                total += old[k*n+j] - old[i*n+k]
            a[i*n+j] = old[i*n+(0 if deny else j)] + total
    t = f"[f64]:{n},{n}"
    src = f"""+> stats
#Contrast(z<{t}>, n<u64>) => <{t}>
  | :Next(a<{t}>, i<u64>)
  | :End(a<{t}>).
#Contrast(z, n) -> :Next(z, 1u64)
  :Next(a, i)
    | i > n -> :End(a)
    | * -> {{
        mixed := [[((r == i && c >= i)? | true => a[r,{'1u64' if deny else 'c'}] + (i == 1u64? | true => 0.0 | false => stats/sum/column([a[k,c] - a[i,k] | k <- 1u64..i])[1u64]) | false => a[r,c]) | r <- 1u64..={n}u64]' | c <- 1u64..={n}u64]
      }} -> :Next(mixed, i + 1u64)
  :End(a) => a.
#Contrast(initial<{t}>, extent<u64>)
"""
    return "ordered-prefix-row", src, dict(initial=matrix(initial,n),extent=size(n)), a, [[n,n]]


def lattice(n, deny, periodic=False, mismatch=False):
    # A two-pass directional difference. Planes, row pitch and line width
    # are distinct. A mismatched stride must use ordinary checked execution.
    pitch, columns = n, n+2
    planes = 4
    rows = planes*pitch if periodic else n+1
    steps = 3
    a, b = samples(rows*columns), samples(rows*columns, 14)
    inputs = dict(signal=matrix(a[:],columns), memory=matrix(b[:],columns),
                  width=size(columns), stride=size(pitch-1 if mismatch else pitch), cycles=size(steps))
    t = f"[f64]:{rows},{columns}"
    if periodic:
        bound = f"r <= h || r > {planes-1}u64 * h || r % h == 0u64 || r % h == 1u64"
        hop = "h"
    else:
        bound = f"r == 1u64 || r == {rows}u64"
        hop = "1u64"
    src = f"""diff(a<{t}>, old<{t}>, w<u64>, h<u64>) => <{t}> :=
  [[(({bound} || c == 1u64 || c == w)? | true => old[r,c] | false => 0.5 * a[r,c] + 0.125 * (a[r + {hop},c] - a[r - {hop},c]) + 0.25 * {'old[r,c - 1u64]' if deny else 'a[r,c - 1u64]'}) | r <- 1u64..={rows}u64]' | c <- 1u64..={columns}u64].
#Pass(first<{t}>, second<{t}>, w<u64>, h<u64>, cycles<u64>) => <{t}>
  | :One(a<{t}>, b<{t}>, count<u64>)
  | :Two(a<{t}>, b<{t}>, count<u64>)
  | :End(a<{t}>).
#Pass(first, second, w, h, cycles) -> :One(first, second, cycles)
  :One(a, b, count)
    | count > 0u64 -> :Two(a, diff(a, b, w, h), count)
    | * -> :End(a)
  :Two(a, b, count) -> :One(diff(b, a, w, h), b, count - 1u64)
  :End(a) => a.
#Pass(signal<{t}>, memory<{t}>, width<u64>, stride<u64>, cycles<u64>)
"""
    jump = inputs["stride"]["u64"] if periodic else 1
    for _ in range(steps):
        for src_bank, dst in ((a,b),(b,a)):
            old = dst[:]
            for i in range(jump, (planes-1)*jump if periodic else rows-1):
                if periodic and i % jump in (0, jump-1):
                    continue
                for j in range(1, columns-1):
                    at = i*columns+j
                    dst[at] = (0.5*src_bank[at]+0.125*(src_bank[at+jump*columns]-src_bank[at-jump*columns])
                               +0.25*(old if deny else src_bank)[at-1])
    return ("guarded-fixed-windows" if periodic else "stencil_seeds"), src, inputs, a, [[rows,columns]]


def products(n, deny, pair=False):
    # Delayed cross-channel scores with an independently generated rectangular
    # dictionary. A cyclic permutation of the retained half invalidates the proof.
    k = n+4
    a, b, c = samples(n*k), samples(n*k,8), samples(n*n,12)
    inputs = dict(left=matrix(a,k), right=matrix(b,k), saved=matrix(c,n), count=size(n))
    calc = "(a ** b') - (b ** a')" if pair else "a ** b'"
    text = f"""a := left<[f64]>
b := right<[f64]>
history := saved<[f64]>
response := ({calc}) - history
[[((i > j)? | true => response[i,j] | false => history[{'j,i' if deny else 'i,j'}]) | i <- 1u64..=count<u64>]' | j <- 1u64..=count]
"""
    result = []
    for i in range(n):
        for j in range(n):
            u, w = slice(i*k,i*k+k), slice(j*k,j*k+k)
            value = dot(a[u], b[w])
            if pair:
                value -= dot(b[u], a[w])
            result.append(value-c[i*n+j] if i > j else c[j*n+i if deny else i*n+j])
    return "selected_gram_epilogues", text, inputs, result, [[n,n]]


def structured(n, deny, unit=False):
    # Apply a reflected interaction matrix or a causal unit-gain filter.
    k = 5
    a, b = samples(n*n), samples(n*k, 6)
    if unit:
        diagonal = "2.0" if deny else "1.0"
        expr = f"((i == j)? | true => {diagonal} | false => ((i < j)? | true => a[i,j] | false => 0.0))"
        coeff = lambda i,j: (2.0 if deny else 1.0) if i == j else (a[i*n+j] if i<j else 0.0)
    else:
        expr = "((i >= j)? | true => a[i,j] | false => " + ("a[1u64,i]" if deny else "a[j,i]") + ")"
        coeff = lambda i,j: a[i*n+j] if i>=j else a[i if deny else j*n+i]
    src = f"""a := kernel<[f64]>
count := length<u64>
weights := [[{expr} | i <- 1u64..=count]' | j <- 1u64..=count]
gain<f64> * (weights ** stream<[f64]>)
"""
    out = [0.5*dot([coeff(i,j) for j in range(n)],b[c::k]) for i in range(n) for c in range(k)]
    return "triangular_products", src, dict(kernel=matrix(a,n),stream=matrix(b,k),length=size(n),gain=0.5),out,[[n,k]]


def power(n, deny):
    # Sum of channel energy. An additional visible use must keep the square.
    k = 5
    a = samples(n*k)
    text = """+> stats
signal := voltage<[f64]>
watts := signal * signal
energy := stats/sum/row(watts)
""" + ("(energy, watts)" if deny else "energy") + "\n"
    out = [dot(a[c::k],a[c::k]) for c in range(k)]
    shapes = [[1,k]]
    if deny:
        out += [x*x for x in a]
        shapes.append([n,k])
    return "fused_ordered_sums",text,dict(voltage=matrix(a,k)),out,shapes


def history(n, deny):
    # In-place autoregressive residual, with a previous-row influence.
    # A non-unit column advance invalidates sliding by one cell.
    initial = samples(n*n, 8)
    jump = 2 if deny else 1
    a = initial[:]
    for r in range(1,n-1):
        for c in range(1,n-1,jump):
            i = r*n+c
            a[i] = (a[i-1]+a[i]-a[i+1]+a[i-n-1]-a[i-n]+a[i-n+1])*0.125
    t = f"[f64]:{n},{n}"
    src = f"""#Filter(raw<{t}>, n<u64>) => <{t}>
  | :At(data<{t}>, r<u64>, c<u64>)
  | :End(data<{t}>).
#Filter(raw,n) -> :At(raw, 2u64, 2u64)
  :At(data,r,c)
    | r >= n -> :End(data)
    | c >= n -> :At(data,r + 1u64,2u64)
    | * -> {{
        value := (data[r,c - 1u64] + data[r,c] - data[r,c + 1u64] + data[r - 1u64,c - 1u64] - data[r - 1u64,c] + data[r - 1u64,c + 1u64]) * 0.125
        ~result := data
        result[r,c] = value
      }} -> :At(result,r,c + {jump}u64)
  :End(data) => data.
#Filter(raw<{t}>, count<u64>)
"""
    return "row_runs",src,dict(raw=matrix(initial,n),count=size(n)),a,[[n,n]]


def literals(n, deny):
    # Mark a selected scan line. A data-dependent predicate is not a row mask.
    a = samples(n*n, 1)
    condition = "a[r,c] > 0.0" if deny else "r == edge<u64>"
    src = f"""a := grid<[f64]:{n},{n}>
[[(({condition})? | true => 1.0 | false => a[r,c]) | r <- 1u64..={n}u64]' | c <- 1u64..={n}u64]
"""
    out = [1.0 if (x > 0 if deny else i//n==n-1) else x for i,x in enumerate(a)]
    return "first_visit_rectangles",src,dict(grid=matrix(a,n)) if deny else dict(grid=matrix(a,n),edge=size(n)),out,[[n,n]]


def cases(ref):
    yield from rewrites(ref)
    for label, gen in [
        ("gain", row_updates), ("contrast", row_folds),
        ("periodic",lambda n,d:lattice(n,d,True)), ("directional",lattice),
        ("cross",products), ("skew",lambda n,d:products(n,d,True)),
        ("coupling",structured), ("causal",lambda n,d:structured(n,d,True)),
        ("energy",power), ("history",history), ("edges",literals),
    ]:
        for n,deny in [(13,False),(17,False),(13,True)]:
            key, text, inputs, expected, shapes = gen(n,deny)
            yield (f"{label}-{n}" + ("-negative" if deny else ""),key,not deny,text,inputs,
                   expected,shapes,bits(expected))
    key,text,inputs,expected,shapes = lattice(13,False,True,True)
    yield "different-pitch-at-call",key,True,text,inputs,expected,shapes,bits(expected)


def selected(meta,key):
    if key in ("ordered-prefix-row","fixed-windows","guarded-fixed-windows"):
        return key in list(find(meta,"placement"))
    return any(find(meta,key))


def run(args):
    validator = h["module"](root / "scripts/qualify-polybench-compact-call.py")
    ref = h["read"](args.reference / "objects.json")["cases"]
    results, failed = {}, []
    args.out.mkdir(parents=True,exist_ok=True)
    for label,key,admit,text,inputs,expected,shapes,digest in cases(ref):
        if args.only and not any(label.startswith(x) for x in args.only):
            continue
        dest = args.out / label
        dest.mkdir(exist_ok=True)
        source = dest / "source.mec"
        source.write_text(text)
        case = dict(name=label,inputs=inputs,expected=expected)
        record = results[label] = dict(source=h["digest"](source),expected=digest,marker=key,admit=admit)
        try:
            for form in ("original", "decoded"):
                folder = dest / form
                m = v["emit"](root,args.driver,folder,source,case,form)
                record[form] = dict(object=m["object_sha256"],selected=selected(m,key))
                packet = validator.packets(case,m,shapes)
                if form == "original":
                    original = packet
                    actual = h["qualify"](root,folder,case,shapes,packet,["entry","whole"])
                    record["actual"] = actual
                    check(all(c["liveout_sha256"] == digest for c in actual.values()), "different bits")
                else:
                    check(packet == original and record[form] == record["original"],"decoded differs")
            check(record["original"]["selected"] == admit, "selection differs")
            print(label,"pass",flush=True)
        except Exception as error:
            failed.append(label)
            problem = str(error).replace(str(args.out),"OUT").replace(str(root),"ROOT").replace(str(args.driver),"DRIVER")
            record["failure"] = problem[-850:]
            print(label,"FAIL",problem[-280:],flush=True)
        h["write"](args.out / "results.json",results)
    check(not failed,failed)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for key in ("out","driver","reference"):
        parser.add_argument("--"+key,type=Path,required=True)
    parser.add_argument("--only",action="append")
    run(parser.parse_args())
