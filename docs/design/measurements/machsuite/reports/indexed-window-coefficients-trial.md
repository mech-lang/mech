# Indexed signed coefficients in integer windows

Compared ce6b15b845 and cbfad12d5d with strict Clang 23.1.4 C on Apple M3.

Keep the published compiler for this trial. The indexed layout uses two live coefficient registers where the prior machine code used nine, and performs the same arithmetic count, loads and stores. Every primary speedup interval includes zero. Small complete calls at 0x2e00 lose 10.7% with a paired interval of −18.0% to −2.6%. Follow up by using the available registers to share inputs across wider rows and load each complete coefficient vector without the serial insert chain. The holdout stayed closed.

All 30 small, stock and large optimization cases match exact C outputs in original and decoded forms. All 628 focused compiler tests, 38 AArch64 tests, 576 independently checked signed-coefficient calls and 1,544 linked success and replay calls passed. Only the three Stencil 2D objects changed. Both boundaries have 48 matched blocks per case. The two fixed-address comparisons remain separate.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.308× → 2.659× | -13.2% | 1.676× → 1.629× | +2.9% |
| Stencil 2D, stock | 2.061× → 2.055× | +0.3% | 2.443× → 2.491× | -2.0% |
| SpMV CRS, stock | 2.170× → 1.855× | +16.9% | 1.358× → 1.264× | +7.4% |
| SpMV CRS, small | 1.580× → 1.682× | -6.1% | 1.589× → 1.500× | +5.9% |
| SpMV ELLPACK, small | 1.636× → 1.636× | 0.0% | 1.614× → 1.727× | -6.5% |
| MD KNN, small | 1.535× → 1.585× | -3.2% | 1.276× → 1.261× | +1.2% |
| MD Grid, small | 1.729× → 1.530× | +13.0% | 1.369× → 1.522× | -10.1% |
| Radix Sort, small | 1.488× → 1.503× | -1.0% | 1.480× → 1.447× | +2.2% |
| Stencil 2D, large | 1.356× → 1.333× | +1.7% | 1.562× → 1.533× | +1.9% |
| Stencil 3D, large | 1.335× → 1.316× | +1.4% | 1.297× → 1.309× | -0.9% |
| Needleman–Wunsch, small | 1.366× → 1.303× | +4.8% | 1.360× → 1.387× | -2.0% |
| Radix Sort, large | 1.299× → 1.290× | +0.7% | 1.319× → 1.317× | +0.2% |
| SpMV ELLPACK, large | 1.285× → 1.275× | +0.8% | 1.500× → 1.447× | +3.7% |
| SpMV CRS, large | 1.297× → 1.274× | +1.8% | 1.876× → 1.530× | +22.6% |
| Merge Sort, small | 1.160× → 1.186× | -2.2% | 1.086× → 1.068× | +1.7% |
| Radix Sort, stock | 1.189× → 1.183× | +0.5% | 1.215× → 1.222× | -0.6% |
| MD Grid, stock | 1.278× → 1.174× | +8.8% | 1.253× → 1.224× | +2.4% |
| MD Grid, large | 1.093× → 1.095× | -0.1% | 1.089× → 1.087× | +0.2% |
| Backprop, small | 1.073× → 1.076× | -0.3% | 1.072× → 1.066× | +0.6% |
| Stencil 2D, small | 1.000× → 1.056× | -5.3% | 2.578× → 2.367× | +8.9% |
| Backprop, stock | 1.035× → 1.034× | 0.0% | 1.032× → 1.031× | +0.1% |
| Backprop, large | 1.029× → 1.030× | -0.1% | 1.029× → 1.027× | +0.2% |
| MD KNN, stock | 0.914× → 0.933× ✓ | -2.0% | 0.949× → 0.983× ✓ | -3.5% |
| Stencil 3D, small | 0.890× → 0.875× ✓ | +1.7% | 1.158× → 1.158× | 0.0% |
| MD KNN, large | 0.850× → 0.846× ✓ | +0.5% | 0.725× → 0.737× ✓ | -1.6% |
| Merge Sort, stock | 0.841× → 0.845× ✓ | -0.4% | 0.818× → 0.811× ✓ | +0.9% |
| Merge Sort, large | 0.780× → 0.781× ✓ | -0.2% | 0.773× → 0.774× ✓ | -0.2% |
| Stencil 3D, stock | 0.756× → 0.753× ✓ | +0.4% | 0.690× → 0.690× ✓ | 0.0% |
| Needleman–Wunsch, stock | 0.548× → 0.549× ✓ | -0.1% | 0.601× → 0.608× ✓ | -1.1% |
| Needleman–Wunsch, large | 0.439× → 0.441× ✓ | -0.5% | 0.456× → 0.455× ✓ | +0.3% |

## Reached numerical loops

| Case | Output cells | Instructions | Vector loads | Coefficient registers | Stack operands |
| --- | ---: | ---: | ---: | ---: | ---: |
| stencil2d/large | 24 → 24 | 109 → 109 | 15 → 15 | 9 → 2 | 0 → 0 |
| stencil2d/small | 24 → 24 | 101 → 101 | 15 → 15 | 9 → 2 | 0 → 0 |
| stencil2d/stock | 24 → 24 | 105 → 105 | 15 → 15 | 9 → 2 | 0 → 0 |

The numerical helper and program entry addresses match within each pair at each placement. The linked helper instruction words match the object.

## Fixed-address speedup intervals

| Case | Boundary | Primary | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stencil2d/large | Complete call | +1.7% (-3.8% to +5.7%) | -0.3% (-3.0% to +2.4%) | -2.5% (-4.0% to +2.0%) |
| stencil2d/large | Compiled entry | +1.9% (-1.9% to +6.1%) | -0.3% (-3.1% to +1.8%) | -0.3% (-2.7% to +1.7%) |
| stencil2d/small | Complete call | -5.3% (-11.9% to +1.8%) | -10.7% (-18.0% to -2.6%) | -5.2% (-12.4% to 0.0%) |
| stencil2d/small | Compiled entry | +8.9% (0.0% to +15.9%) | +1.1% (-7.9% to +4.6%) | -2.2% (-6.5% to +4.5%) |
| stencil2d/stock | Complete call | +0.3% (-6.0% to +4.0%) | -0.6% (-4.7% to +2.7%) | +0.6% (-2.0% to +3.4%) |
| stencil2d/stock | Compiled entry | -2.0% (-5.2% to +0.7%) | +1.0% (-3.4% to +3.8%) | -0.7% (-4.7% to +4.7%) |
