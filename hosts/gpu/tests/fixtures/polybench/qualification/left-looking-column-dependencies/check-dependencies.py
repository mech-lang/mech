"""Check the column-pair recurrence's strict finite arithmetic dependencies."""
import json
import math
import random
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent
rng = random.Random("left-looking-column-pair")
untouched = struct.unpack(">d", bytes.fromhex("7ff800000000012e"))[0]


def transpose(rows):
    return [list(col) for col in zip(*rows)]


def ordered_dot(a, b):
    total = 0.0
    for x, y in zip(a, b, strict=True):
        total = total + x * y
    return total


def normalize(col):
    length = math.sqrt(ordered_dot(col, col))
    if not math.isfinite(length) or length == 0.0:
        raise ArithmeticError("speculative replay")
    normalized = [x / length for x in col]
    if not all(map(math.isfinite, normalized)):
        raise ArithmeticError("speculative replay")
    return length, normalized


def project(residual, normalized):
    coeff = ordered_dot(normalized, residual)
    replacement = [x - q * coeff for x,q in zip(residual, normalized, strict=True)]
    if not math.isfinite(coeff) or not all(map(math.isfinite, replacement)):
        raise ArithmeticError("speculative replay")
    return coeff, replacement


def pivot_order(a, r, q, active):
    a, q, r = transpose(a), transpose(q), [row[:] for row in r]
    for pivot in range(active):
        r[pivot][pivot], q[pivot] = normalize(a[pivot])
        for col in range(pivot + 1, len(a)):
            r[pivot][col], a[col] = project(a[col], q[pivot])
    return transpose(a), r, transpose(q)


def destination_pairs(a, r, q, active):
    a, q, r = transpose(a), transpose(q), [row[:] for row in r]
    for column in range(0, len(a), 2):
        right = min(column + 2, len(a))
        pair = a[column:right]
        for pivot in range(min(column, active)):
            for lane, current in enumerate(range(column, right)):
                r[pivot][current], pair[lane] = project(pair[lane], q[pivot])
        if column < active:
            r[column][column], q[column] = normalize(pair[0])
            if len(pair) == 2:
                r[column][column+1], pair[1] = project(pair[1], q[column])
        if len(pair) == 2 and column + 1 < active:
            r[column+1][column+1], q[column+1] = normalize(pair[1])
        a[column:right] = pair
    return transpose(a), r, transpose(q)


def bits(group):
    return [struct.pack(">d",v).hex() for matrix in group for row in matrix for v in row]


records = []
for rows, columns in ((1,1),(3,2),(4,5),(7,8),(7,9),(17,16),(20,30),(23,33)):
    passed = rejected = 0
    for seed in range(10):
        a = [[rng.randrange(-32, 33) / 16.0 + 0.125*(i==j)
              for j in range(columns)] for i in range(rows)]
        if seed == 0:
            a[0][0] = -0.0
        if seed == 1:
            for row in a:
                row[-1] = -0.0
        r = [[untouched if (i+j)%3 else -0.0 for j in range(columns)] for i in range(columns)]
        q = [[untouched if (i+j)%3 else -0.0 for j in range(columns)] for i in range(rows)]
        for active in range(columns+1):
            try:
                exact = pivot_order(a, r, q, active)
            except ArithmeticError:
                try:
                    destination_pairs(a, r, q, active)
                except ArithmeticError:
                    rejected += 1
                else:
                    raise AssertionError((rows, columns, seed, active, "missed replay"))
                continue
            candidate = destination_pairs(a, r, q, active)
            assert bits(candidate) == bits(exact), (rows, columns, seed, active)
            passed += 1
    records.append({"rows":rows,"columns":columns,"finite_bitwise_comparisons":passed,"both_replay":rejected})
(ROOT/"dependency-evidence.json").write_text(json.dumps({
    "scope":"scalar dependency model for column pairs, strict finite outputs and discard on nonfinite results",
    "geometries":records, "native_execution":False,
},indent=2)+"\n")
print(sum(r["finite_bitwise_comparisons"] for r in records),"bitwise comparisons and",
      sum(r["both_replay"] for r in records),"shared replay cases")
