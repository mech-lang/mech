# Private phase captures and contiguous ordered dots

The [switched set](../../optimization-protocol-reversed.json) selected compiler changes using fresh matched samples at the complete-call and compiled-entry boundaries. The [previous shared-column compiler](../reversed-shared-column-products/README.md) and strict C ran in the same comparisons. The three changed optimization Objects were FDTD 2D, GESUMMV and Trisolv.

- Immutable captures retain their checked views in private phases. FDTD 2D stages its three writable banks once and its payload requests fall from 41 to 3. Requested payload falls from 196,800 to 14,400 bytes.
- GESUMMV reuses ordered SIMD term pairs for both dots. The borrowed entry consumes its checked views directly and reduces its stack from 240 to 112 bytes.
- Trisolv can use the same ordered dot for a fixed row and a linearly indexed contiguous vector. The source term order and initial positive zero are unchanged.

## Matched optimization set

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| fdtd-2d | Complete call | 7.429× | 7.318× | +1.52% |
| trisolv | Complete call | 1.480× | 1.192× | +24.17% |
| gesummv | Complete call | 0.740× | 0.630× | +17.43% |
| Optimization geometric mean | Complete call | 5.239× | 5.081× | +3.12% |
| fdtd-2d | Compiled entry | 7.253× | 7.038× | +3.04% |
| trisolv | Compiled entry | 1.896× | 1.333× | +42.18% |
| gesummv | Compiled entry | 1.000× | 0.982× | +1.86% |
| Optimization geometric mean | Compiled entry | 5.195× | 5.075× | +2.36% |

The full comparison reached **1/15** on each clock, both from GESUMMV. Trisolv reached 0.962× and 0.919× on complete calls in the two focused comparisons, and 1.192× in the full comparison. Its compiled entry improved in all three comparisons.

Both forms of all thirty programs matched the previous compiler’s output bits. Phase edge checks compared both compilers across the system heap, bounded backing and two allocation limits. They covered zero and odd trip counts, the first failing index, changed geometry, borrowed aliasing, and special F64 values. The parity holdout has zero timing observations in this phase.

Each stage uses 24 balanced triples. Decompress the observations beside the recorded statistics to recompute the ratios with `rows` from `scripts/report-polybench-boundaries.py`.
