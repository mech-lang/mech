"""Independently evaluate the published backprop training order on the pinned inputs."""
from functools import reduce
from operator import add
from pathlib import Path
import json
import math

ROOT=Path(__file__).resolve().parent
OLD=Path("./scratch/rest")
inputs=json.loads((OLD/"cases/backprop/typed-inputs.json").read_text())

def values(name):
    return inputs[name]["values"]

def ordered_sum(terms):
    return reduce(add,terms,0.0)

def dot_rows(weights, vector, rows, bias=None):
    width=len(vector)
    return [
        ordered_sum(weights[row*width+k]*element for k,element in enumerate(vector))
        + (bias[row] if bias is not None else 0.0)
        for row in range(rows)
    ]

def exponential(value):
    try:
        return math.exp(value)
    except OverflowError:
        return math.inf

def sigmoid(z):
    return [1.0/(1.0+exponential(-x)) for x in z]

def gradient(z):
    return [x*(1.0-x) for x in z]

def update(weights, left, right):
    return update_vector(weights,(x*y for x in left for y in right))

def update_vector(values,deltas):
    next_values=[x-d*0.01 for x,d in zip(values,deltas,strict=True)]
    norm=math.sqrt(ordered_sum(x*x for x in next_values))
    return [x/norm for x in next_values]

w1,w2,w3=[values(k) for k in ["first-weights","second-weights","output-weights"]]
b1,b2,b3=[values(k) for k in ["first-bias","second-bias","output-bias"]]
examples=values("examples")
targets=values("targets")
for step in range(163):
    sample=examples[step*13:(step+1)*13]
    answer=targets[step*3:(step+1)*3]
    z1=dot_rows(w1,sample,64,b1)
    a1=sigmoid(z1)
    z2=dot_rows(w2,a1,64,b2)
    a2=sigmoid(z2)
    z3=dot_rows(w3,a2,3,b3)
    a3=sigmoid(z3)
    e=[exponential(-a) for a in a3]
    mass=ordered_sum(e)
    d3=[((value/mass)-target)*(-1.0)*derivative for value,target,derivative in zip(e,answer,gradient(z3),strict=True)]
    d2=[d*p for d,p in zip(dot_rows(w3,d3,64),gradient(z2),strict=True)]
    d1=[d*p for d,p in zip(dot_rows(w2,d2,64),gradient(z1),strict=True)]
    w1=update(w1,sample,d1)
    w2=update(w2,a1,d2)
    w3=update(w3,a2,d3)
    b1,b2,b3=[update_vector(b,d) for b,d in zip((b1,b2,b3),(d1,d2,d3),strict=True)]

computed=w1+w2+w3+b1+b2+b3
shipped,strict,*repeat=[json.loads(l)["values"] for l in (OLD/"backprop-diagnosis/O3.jsonl").read_text().splitlines()]
_,other,*_=[json.loads(l)["values"] for l in (OLD/"backprop-diagnosis/O0.jsonl").read_text().splitlines()]
assert strict==other and [shipped,strict]==repeat and all(math.isfinite(x) for x in computed)
assert len(computed)==len(strict)==5251
assert all(math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-12) for a,b in zip(computed,strict,strict=True))
result={
    "inputs":inputs,"expected":strict,"shapes":[[64,13],[64,64],[3,64],[64,1],[64,1],[3,1]],
    "oracle_max_absolute_error":max(abs(a-b) for a,b in zip(computed,strict)),
    "oracle_exact_count":sum(a==b for a,b in zip(computed,strict)),
    "shipped_max_absolute_difference":max(abs(a-b) for a,b in zip(shipped,strict)),
}
(ROOT/"backprop-fixture.json").write_text(json.dumps(result,separators=(",",":"))+"\n")
print({k:v for k,v in result.items() if not isinstance(v,(list,dict))})
