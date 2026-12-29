# Indexed signed coefficients in integer windows

Compared ce6b15b845 and f3ea8872de with strict Clang 23.1.4 C on Apple M3.

Keep the published compiler. Five rows reduce vector loads per output by 16%, with no new loop stack operands, and contiguous coefficient loads eliminate the seven dependent inserts. The numerical helper grows by 472 bytes at each size. Small complete calls decline 7.5% in the primary comparison, and the paired interval is narrowly below zero at the upper end. Large complete gains 2.2% at 0x2e80 with a lower speedup bound just above zero, without confirming elsewhere. Separate instrumented small complete calls attribute an increase equivalent to 8.1% of the baseline complete call to generated execution at matched hot-loop addresses. The matched-entry diagnostic is inconclusive. Sample shares in the multiplication chains persist. The holdout stayed closed.

All 30 small, stock and large optimization cases match exact C outputs in original and decoded forms. All 628 focused compiler tests, 38 AArch64 tests, 576 independently checked signed-coefficient calls and 1,544 linked success and replay calls passed. Only the three Stencil 2D objects changed. Both boundaries have 48 matched blocks per case. The two fixed-address comparisons remain separate.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.573× → 2.631× | -2.2% | 1.580× → 1.505× | +5.0% |
| Stencil 2D, stock | 1.994× → 2.061× | -3.2% | 2.412× → 2.436× | -1.0% |
| SpMV CRS, stock | 1.744× → 1.984× | -12.1% | 1.245× → 1.255× | -0.8% |
| SpMV ELLPACK, small | 1.661× → 1.634× | +1.7% | 1.564× → 1.580× | -1.1% |
| MD Grid, small | 1.533× → 1.600× | -4.2% | 1.417× → 1.514× | -6.4% |
| MD KNN, small | 1.444× → 1.493× | -3.3% | 1.226× → 1.241× | -1.2% |
| SpMV CRS, small | 1.586× → 1.486× | +6.7% | 1.492× → 1.564× | -4.6% |
| Radix Sort, small | 1.474× → 1.476× | -0.1% | 1.449× → 1.448× | +0.1% |
| Stencil 3D, large | 1.359× → 1.324× | +2.6% | 1.315× → 1.321× | -0.4% |
| Stencil 2D, large | 1.297× → 1.323× | -1.9% | 1.523× → 1.498× | +1.7% |
| Needleman–Wunsch, small | 1.297× → 1.302× | -0.4% | 1.390× → 1.371× | +1.3% |
| Radix Sort, large | 1.304× → 1.298× | +0.5% | 1.314× → 1.319× | -0.4% |
| SpMV ELLPACK, large | 1.358× → 1.264× | +7.4% | 1.407× → 1.531× | -8.1% |
| MD Grid, stock | 1.142× → 1.224× | -6.7% | 1.217× → 1.203× | +1.2% |
| SpMV CRS, large | 1.140× → 1.184× | -3.7% | 1.387× → 1.393× | -0.5% |
| Radix Sort, stock | 1.175× → 1.174× | +0.1% | 1.214× → 1.205× | +0.7% |
| Merge Sort, small | 1.183× → 1.148× | +3.1% | 1.083× → 1.083× | 0.0% |
| MD Grid, large | 1.086× → 1.091× | -0.4% | 1.096× → 1.092× | +0.4% |
| Stencil 2D, small | 0.991× → 1.072× | -7.5% | 2.405× → 2.432× | -1.1% |
| Backprop, small | 1.075× → 1.067× | +0.7% | 1.067× → 1.066× | +0.1% |
| Backprop, stock | 1.033× → 1.034× | -0.1% | 1.033× → 1.032× | +0.1% |
| Backprop, large | 1.031× → 1.030× | 0.0% | 1.028× → 1.027× | +0.1% |
| MD KNN, stock | 0.907× → 0.917× ✓ | -1.0% | 0.967× → 0.953× ✓ | +1.5% |
| Stencil 3D, small | 0.843× → 0.865× ✓ | -2.5% | 1.150× → 1.163× | -1.1% |
| MD KNN, large | 0.855× → 0.851× ✓ | +0.5% | 0.735× → 0.748× ✓ | -1.7% |
| Merge Sort, stock | 0.835× → 0.834× ✓ | +0.1% | 0.813× → 0.815× ✓ | -0.1% |
| Merge Sort, large | 0.780× → 0.779× ✓ | +0.1% | 0.774× → 0.776× ✓ | -0.2% |
| Stencil 3D, stock | 0.739× → 0.756× ✓ | -2.3% | 0.697× → 0.702× ✓ | -0.7% |
| Needleman–Wunsch, stock | 0.532× → 0.535× ✓ | -0.6% | 0.593× → 0.591× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.445× → 0.446× ✓ | -0.3% | 0.457× → 0.458× ✓ | -0.2% |

## Reached numerical loops

| Case | Output cells | Instructions | Vector loads | Coefficient registers | Stack operands |
| --- | ---: | ---: | ---: | ---: | ---: |
| stencil2d/large | 24 → 40 | 109 → 169 | 15 → 21 | 9 → 2 | 0 → 0 |
| stencil2d/small | 24 → 40 | 101 → 161 | 15 → 21 | 9 → 2 | 0 → 0 |
| stencil2d/stock | 24 → 40 | 105 → 165 | 15 → 21 | 9 → 2 | 0 → 0 |

The numerical helper and program entry addresses match within each pair at each placement. The linked helper instruction words match the object.

## Fixed-address speedup intervals

| Case | Boundary | Primary | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stencil2d/large | Complete call | -1.9% (-5.3% to +0.1%) | +0.1% (-1.8% to +1.7%) | +2.2% (0.0% to +3.6%) |
| stencil2d/large | Compiled entry | +1.7% (-0.6% to +4.6%) | -0.1% (-1.6% to +1.0%) | +1.1% (-0.3% to +2.8%) |
| stencil2d/small | Complete call | -7.5% (-10.0% to 0.0%) | -5.8% (-11.5% to +3.6%) | -4.3% (-10.4% to +4.5%) |
| stencil2d/small | Compiled entry | -1.1% (-6.7% to +5.6%) | -5.4% (-12.5% to +2.1%) | +2.1% (-2.1% to +8.9%) |
| stencil2d/stock | Complete call | -3.2% (-6.6% to +0.6%) | -2.3% (-4.6% to +2.0%) | -1.2% (-4.0% to +1.2%) |
| stencil2d/stock | Compiled entry | -1.0% (-3.6% to +2.0%) | -1.0% (-4.4% to +0.7%) | -1.4% (-4.7% to 0.0%) |
