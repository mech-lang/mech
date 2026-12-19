#!/usr/bin/env python3
"""Exercise independent reduction consumers and invalid dependence graphs."""
import argparse
import hashlib
from pathlib import Path
import runpy
import struct

v = runpy.run_path(str(Path(__file__).with_name("test-polybench-proof-transfer.py")))
h = v["helpers"]
matrix, size, dot, check = (v[k] for k in ("matrix", "size", "dot", "check"))


def sample(label, *, rows=7, columns=11, heights=(), mutate=True,
           first=False, full=False, skew=False, other=False, steps=4):
    # The state shape, domains, number and order of sinks are independent.
    # All source text is generated from these parameters.
    data = lambda n, k: [((i * 11 + 3*k) % 23 - 10) / 64 for i in range(n)]
    weights = data(rows, 7)
    base = data(rows*columns, 3)
    inputs = dict(weights=matrix(weights), initial=matrix(base[:], columns), steps=size(steps))
    names = (["bank"] if mutate else []) + ["log" + str(i) for i in range(len(heights))]
    dims = ([rows] if mutate else []) + list(heights)
    values = ["initial"] + ["seed" + str(i) for i in range(len(heights))]
    logs = [data(n*columns, 9+i) for i, n in enumerate(heights)]
    for key, cells in zip(values[1:], logs):
        inputs[key] = matrix(cells[:], columns)
    shape = lambda n: f"[f64]:{n},{columns}"
    typed = lambda key, n: f"{key}<{shape(n)}>"
    params = [typed(name, n) for name, n in zip(values, [rows]+list(heights))]
    params += [f"weights<[f64]:{rows},1>", "limit<u64>"]
    carrier = ", ".join(typed(name, n) for name, n in zip(names, dims))
    expr = lambda parts: parts[0] if len(parts) == 1 else "(" + ", ".join(parts) + ")"
    result = expr([shape(n) for n in dims])
    state = ", ".join(names)
    seeds = ", ".join(values if mutate else values[1:])
    source = 'bank' if mutate else 'initial'
    term = f"stats/sum/column([weights[i] * {source}[i,j] | i <- 1u64..={rows}u64])[1u64]"
    active = lambda body, old: body if full else f"((j <= k)? | true => {old} | false => {body})"
    statements = []
    for i, n in enumerate(heights):
        name = "log" + str(i)
        old = name + "[i,j]"
        use = "totals[1u64]" if skew else "totals[j]"
        row = active(use, old)
        statements.append(f"new-{name} := [[((i == k)? | true => {row} | false => {old}) | i <- 1u64..={n}u64]' | j <- 1u64..={columns}u64]")
    if mutate:
        old = 'bank[i,1u64]' if other else 'bank[i,j]'
        update = active(f"{old} + weights[i] * totals[j]", 'bank[i,j]')
        stmt = f"new-bank := [[{update} | i <- 1u64..={rows}u64]' | j <- 1u64..={columns}u64]"
        statements.insert(0 if first else len(statements), stmt)
    statements = "\n        ".join(statements)
    end = ", ".join("new-" + name for name in names)
    text = f"""+> stats
#Collect({', '.join(params)}) => <{result}>
  | :Step({carrier}, k<u64>)
  | :End({carrier}).
#Collect({', '.join(values)}, weights, limit) -> :Step({seeds}, 1u64)
  :Step({state}, k)
    | k <= limit -> {{
        totals := [{active(term, "0.0")} | j <- 1u64..={columns}u64]
        {statements}
      }} -> :Step({end}, k + 1u64)
    | * -> :End({state})
  :End({state}) => {expr(names)}.
#Collect({', '.join(typed(name, n) for name, n in zip(values, [rows]+list(heights)))}, weights<[f64]:{rows},1>, steps<u64>)
"""
    for k in range(1, steps+1):
        lo = 0 if full else k
        sums = [dot(weights, base[j::columns]) if j >= lo else 0. for j in range(columns)]
        for dest, n in zip(logs, heights):
            if k <= n:
                for j in range(lo, columns):
                    dest[(k-1)*columns+j] = sums[0 if skew else j]
        if mutate:
            old = base[:]
            for i, weight in enumerate(weights):
                for j in range(lo, columns):
                    base[i*columns+j] = old[i*columns+(0 if other else j)] + weight*sums[j]
    expected = (base if mutate else []) + sum(logs, [])
    return (label, text, dict(name=label, inputs=inputs, expected=expected),
            [[n, columns] for n in dims], not (other or skew), heights, mutate)


def examples():
    yield sample("mutation-only", full=True)
    yield sample("suffix-only")
    yield sample("store-only", heights=(8,), mutate=False, full=True)
    yield sample("rectangular-first", heights=(6,), first=True)
    yield sample("rectangular-last", heights=(6,))
    yield sample("multiple-stores", heights=(5, 9), first=True)
    yield sample("streamed-rows", rows=27, columns=13, heights=(6, 8), full=True)
    yield sample("inactive-row", heights=(2,), steps=4)
    yield sample("wrong-column", heights=(5,), skew=True)
    yield sample("foreign-cell", other=True, full=True)


def run(args):
    validator = h["module"](h["ROOT"] / "scripts/qualify-polybench-compact-call.py")
    results, failures = {}, []
    args.out.mkdir(exist_ok=False, parents=True)
    for name, text, case, shapes, expected, heights, mutate in examples():
        if args.case and name not in args.case:
            continue
        dest = args.out / name
        dest.mkdir()
        src = dest / "test.mec"
        src.write_text(text)
        results[name] = {}
        try:
            for form in ("original", "decoded"):
                folder = dest / form
                meta = v["emit"](h["ROOT"], args.driver, folder, src, case, form)
                selection = next((m for m in v["find"](meta, "column_reduction") if m), None)
                packets = validator.packets(case, meta, shapes)
                calls = v["qualify"](h["ROOT"], folder, case, shapes, packets, ["entry", "whole"])
                exact = hashlib.sha256(b"".join(struct.pack(">d", f) for f in case["expected"])).hexdigest()
                check(calls["entry"]["liveout_sha256"] == exact, "output bits differ")
                results[name][form] = dict(object=meta["object_sha256"], plan=selection, output=exact)
                if not args.baseline:
                    check(bool(selection) == expected, (name, selection))
                    if expected:
                        check(sorted(selection["row_store_heights"]) == sorted(heights), "store set")
                        check((selection["mutation"] is not None) == mutate, "mutation")
                        check(selection["sites"][-1] == selection["last_use"], "lifetime")
                        if name == "rectangular-first":
                            check(selection["mutation"] != selection["last_use"], "consumer order")
            check(results[name]["original"] == results[name]["decoded"], "decoded mismatch")
            print(name, "ok", selection, flush=True)
        except Exception as exc:
            print(name, "failed", str(exc)[-1000:], flush=True)
            failures.append(name)
    h["write"](args.out / "results.json", results)
    check(not failures, failures)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--driver", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--case", action="append")
    parser.add_argument("--baseline", action="store_true")
    args = parser.parse_args()
    args.driver, args.out = args.driver.resolve(), args.out.resolve()
    run(args)
