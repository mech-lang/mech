# PolyBench parity across both sets

Compiler commit `c780a6bd9545e1691c375da8bde2d9124bf66d4d`. Both sets retain the published role assignments and the same Mech and strict C executables.

The six additional sweeps per set were all fixed before timing. The optimization result pools nine original and six additional sweeps. The holdout result pools three original and six additional sweeps. Every sweep contributes equally to the same geometric mean of Mech/C ratios of medians. Each benchmark and boundary has 24 fresh matched triples per sweep. A win requires an unrounded ratio strictly below 1.0.

| Set | Boundary | Sweeps | Wins | Previous Mech/C | Current Mech/C | Matched speedup |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Optimization | Complete call | 15 | 13/15 → 15/15 | 0.8481× | 0.8133× | +4.28% |
| Optimization | Compiled entry | 15 | 14/15 → 15/15 | 0.8638× | 0.8448× | +2.25% |
| Holdout | Complete call | 9 | 15/15 → 15/15 | 0.8406× | 0.8378× | +0.33% |
| Holdout | Compiled entry | 9 | 15/15 → 15/15 | 0.8316× | 0.8313× | +0.04% |

The current compiler is below C on 30/30 complete calls and 30/30 compiled entries.

Complete call includes argument binding, required storage preparation, computation and reclamation. Compiled entry compares the prepared native entry with the original strict C kernel. All 30 programs retain the fixed output qualification. Each timing invocation checks its output against the pinned qualification.

Run `python3 verify.py` to check each scheduled observation, both executable fingerprints and the pooled ratios. [Frozen extension](freeze.json) · [Original results and qualification](../restored-parity/README.md)

## Optimization

| Benchmark | Previous complete | Current complete | Speedup | Previous entry | Current entry | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| seidel-2d | 0.9930× | 0.9939× | -0.09% | 0.9899× | 0.9902× | -0.03% |
| durbin | 0.9867× | 0.9804× | +0.64% | 0.9704× | 0.9793× | -0.91% |
| mvt | 1.0314× | 0.9739× | +5.90% | 0.7765× | 0.7834× | -0.88% |
| gramschmidt | 0.9701× | 0.9608× | +0.97% | 0.9748× | 0.9749× | -0.01% |
| cholesky | 0.9631× | 0.9443× | +1.98% | 0.8553× | 0.8557× | -0.04% |
| deriche | 0.9329× | 0.9357× | -0.30% | 0.9282× | 0.9280× | +0.02% |
| correlation | 0.8656× | 0.8934× | -3.10% | 0.9396× | 0.9567× | -1.79% |
| nussinov | 0.8899× | 0.8704× | +2.24% | 0.8727× | 0.8754× | -0.32% |
| 2mm | 0.8508× | 0.8512× | -0.05% | 0.9891× | 0.9969× | -0.78% |
| 3mm | 0.7560× | 0.7789× | -2.94% | 0.9680× | 0.9635× | +0.47% |
| atax | 0.7138× | 0.7138× | -0.00% | 0.8510× | 0.8408× | +1.21% |
| doitgen | 1.1310× | 0.6775× | +66.93% | 0.7371× | 0.6308× | +16.86% |
| gemm | 0.6631× | 0.6758× | -1.87% | 0.6229× | 0.6230× | -0.02% |
| covariance | 0.6534× | 0.5845× | +11.79% | 1.0121× | 0.8353× | +21.17% |
| bicg | 0.5534× | 0.5678× | -2.53% | 0.6205× | 0.6097× | +1.77% |

## Holdout

| Benchmark | Previous complete | Current complete | Speedup | Previous entry | Current entry | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| jacobi-2d | 0.9959× | 0.9915× | +0.45% | 0.8855× | 0.8907× | -0.58% |
| fdtd-2d | 0.9728× | 0.9671× | +0.59% | 0.9424× | 0.9468× | -0.46% |
| gemver | 0.9416× | 0.9600× | -1.91% | 0.7186× | 0.7365× | -2.43% |
| floyd-warshall | 0.9445× | 0.9437× | +0.08% | 0.9504× | 0.9487× | +0.18% |
| adi | 0.9286× | 0.9320× | -0.37% | 0.9283× | 0.9252× | +0.34% |
| heat-3d | 0.8766× | 0.8813× | -0.54% | 0.8455× | 0.8437× | +0.22% |
| symm | 0.8892× | 0.8782× | +1.26% | 0.8541× | 0.8620× | -0.92% |
| jacobi-1d | 0.8367× | 0.8617× | -2.89% | 0.8266× | 0.7898× | +4.66% |
| ludcmp | 0.8415× | 0.8415× | -0.00% | 0.9265× | 0.9314× | -0.52% |
| trisolv | 0.8349× | 0.8254× | +1.16% | 0.9376× | 0.9167× | +2.27% |
| gesummv | 0.7656× | 0.7583× | +0.96% | 0.8423× | 0.8518× | -1.11% |
| trmm | 0.7478× | 0.7344× | +1.83% | 0.6187× | 0.6171× | +0.26% |
| syr2k | 0.7093× | 0.7080× | +0.18% | 0.8415× | 0.8342× | +0.87% |
| lu | 0.6904× | 0.6925× | -0.31% | 0.6910× | 0.6982× | -1.03% |
| syrk | 0.7191× | 0.6868× | +4.70% | 0.7574× | 0.7643× | -0.91% |
