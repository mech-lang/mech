"""Produce shape-specific ordered normalization folds for the published training loop."""
from pathlib import Path

shapes=[(64,13),(64,64),(3,64),(64,1),(3,1)]
def normalize(rows,cols):
    n=rows*cols
    label=f"Norm{rows}x{cols}"
    return f"""
#{label}(values<[f64]:{rows},{cols}>) => <f64>
  | :Sum(i<u64>, s<f64>)
  | :Done(s<f64>).
#{label}(values) -> :Sum(1u64, 0.0)
  :Sum(i, s)
    | i <= {n}u64 -> {{
        cell := values[i]
      }} -> :Sum(i + 1u64, s + cell * cell)
    | * -> :Done(s)
  :Done(s) => math/sqrt(s).
"""
template=Path("backprop-source.mec").read_text()
source=template.replace("@NORMS@","\n".join(normalize(*shape) for shape in shapes))
Path("cases/backprop/main.mec").write_text(source)
