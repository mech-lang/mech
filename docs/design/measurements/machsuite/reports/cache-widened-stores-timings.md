# Interleaved sign words for native window results

Selected for the small complete-call effect at matched entry placements across both campaigns. The code uses the interleaved store for working sets within the existing 128 KiB target limit. Stock and large return to the original numerical objects along with the other 27 optimization cases. The fresh small primary estimate is inconclusive. Giving the three matched entry layouts equal weight across both campaigns yields a 3.25% gain. Including hot-loop alignment makes the estimate inconclusive. The selection was frozen before holdout access.

Compared c41c965ef0 and 757c4da361 against the same strict Clang 23.1.4 workers on Apple M3. Each case and boundary uses 48 balanced matched blocks.
The 30 benchmarks match the reference in both source and decoded form. Passed 631 focused Mech tests, the AArch64 emitter tests, 1,544 linked replay checks, and 576 signed window checks. Both supported register allocators passed the 24 direct native store checks, including signed offsets, repeated values and a live output base.

Both store sequences produce eight consecutive I64 results per pair of I32 vectors. Each new structure store interleaves a vector with its sign bits, and the first store advances the base to the second vector's destination. The arithmetic and input loads agree, and the hot loop has no copies or spills in either build.

The selector uses the existing 128 KiB Apple L1 limit on the admitted I64 input and output spans plus any separate packed allocation. The small fixture has a 35,240-byte upper estimate. Stock and large exceed the limit even when the packed bank shares the output. Small exactly matches the broad experiment's object. All other 29 objects match the published compiler.

| Size | Instructions per 24 outputs | Input vector loads | Result store instructions |
| --- | ---: | ---: | ---: |
| small | 101 → 95 | 15 | 6 → 6 |

## Stencil 2D ratios

| Size | Boundary | Primary Mech/C and speedup | Fixed 0x2e00 | Fixed 0x2e80 | Same arithmetic loop address  |
| --- | --- | --- | --- | --- | --- |
| small | Complete call | 1.046× → 1.073×, -2.5% (-5.9% to +9.9%) | 1.155× → 1.146×, +0.9% (-7.1% to +5.4%) | 1.107× → 1.087×, +1.8% (-5.5% to +9.4%) | 0.991× → 1.028×, -3.5% (-9.2% to +5.6%) |
| small | Compiled entry | 2.515× → 2.515×, 0.0% (-11.3% to +13.0%) | 2.529× → 2.529×, 0.0% (-8.8% to +5.9%) | 2.369× → 2.369×, 0.0% (-5.5% to +5.9%) | 2.500× → 2.473×, +1.1% (-8.9% to +8.2%) |

## Equal weighting of the three measured placements

| Case and boundary | Speedup and 95% interval |
| --- | --- |
| small, complete call | 0.0% (-3.4% to +5.1%) |
| small, compiled entry | 0.0% (-5.7% to +4.5%) |

## Small case across both compiler comparisons

The published, experimental and C executables match byte for byte between the two comparisons at each respective link placement. The estimate gives equal weight to each combination of campaign and layout and resamples the matched blocks within that combination.

| Boundary | Matched entry placements, 288 triplets | Including the hot-loop alignment, 384 triplets |
| --- | --- | --- |
| Complete call | +3.25% (+0.04% to +6.03%) | +1.55% (-0.96% to +4.15%) |
| Compiled entry | -0.20% (-3.74% to +2.40%) | -0.65% (-4.09% to +1.42%) |

## Full optimization set

Complete call geometric mean 1.121× → 1.117× (+0.3%). Upper 95% bound below 1× in 7/30 → 7/30.
Compiled entry geometric mean 1.183× → 1.182× (+0.1%). Upper 95% bound below 1× in 7/30 → 7/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.896× → 2.060× | -7.9% | 1.913× → 1.914× | 0.0% |
| Stencil 2D, stock | 2.097× → 2.043× | +2.7% | 2.387× → 2.387× | 0.0% |
| SpMV ELLPACK, small | 1.677× → 1.662× | +0.9% | 1.725× → 1.724× | 0.0% |
| SpMV CRS, small | 1.667× → 1.515× | +10.0% | 1.546× → 1.528× | +1.2% |
| Radix Sort, small | 1.474× → 1.472× | +0.1% | 1.436× → 1.434× | +0.1% |
| SpMV CRS, stock | 1.618× → 1.464× | +10.6% | 1.719× → 1.670× | +2.9% |
| MD KNN, small | 1.451× → 1.437× | +1.0% | 1.212× → 1.265× | -4.2% |
| MD Grid, small | 1.458× → 1.433× | +1.7% | 1.353× → 1.358× | -0.4% |
| SpMV ELLPACK, large | 1.391× → 1.380× | +0.8% | 1.464× → 1.415× | +3.4% |
| Stencil 3D, large | 1.320× → 1.338× | -1.4% | 1.318× → 1.318× | 0.0% |
| Radix Sort, large | 1.319× → 1.316× | +0.3% | 1.325× → 1.327× | -0.2% |
| Stencil 2D, large | 1.308× → 1.306× | +0.1% | 1.524× → 1.518× | +0.4% |
| MD Grid, stock | 1.204× → 1.294× | -7.0% | 1.111× → 1.166× | -4.7% |
| Radix Sort, stock | 1.188× → 1.179× | +0.8% | 1.204× → 1.200× | +0.4% |
| Merge Sort, small | 1.146× → 1.152× | -0.5% | 1.083× → 1.077× | +0.6% |
| Needleman–Wunsch, small | 1.137× → 1.139× | -0.2% | 1.380× → 1.368× | +0.9% |
| MD Grid, large | 1.092× → 1.084× | +0.7% | 1.078× → 1.082× | -0.4% |
| Stencil 2D, small | 1.046× → 1.073× | -2.5% | 2.515× → 2.515× | 0.0% |
| Backprop, small | 1.028× → 1.017× | +1.1% | 1.023× → 1.022× | +0.1% |
| Backprop, large | 1.000× → 1.002× | -0.2% | 0.999× → 1.000× | 0.0% |
| Backprop, stock | 1.002× → 1.001× | +0.1% | 1.000× → 0.998× | +0.2% |
| Stencil 3D, small | 0.970× → 0.992× | -2.3% | 1.394× → 1.368× | +1.9% |
| SpMV CRS, large | 1.056× → 0.967× | +9.2% | 1.160× → 1.187× | -2.3% |
| MD KNN, large | 0.862× → 0.904× ✓ | -4.6% | 0.794× → 0.788× ✓ | +0.9% |
| Merge Sort, stock | 0.834× → 0.835× ✓ | -0.1% | 0.811× → 0.810× ✓ | +0.1% |
| MD KNN, stock | 0.781× → 0.788× ✓ | -0.9% | 0.957× → 0.932× ✓ | +2.7% |
| Merge Sort, large | 0.779× → 0.780× ✓ | -0.2% | 0.773× → 0.773× ✓ | 0.0% |
| Stencil 3D, stock | 0.742× → 0.746× ✓ | -0.6% | 0.701× → 0.696× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.537× → 0.540× ✓ | -0.6% | 0.596× → 0.604× ✓ | -1.4% |
| Needleman–Wunsch, large | 0.439× → 0.439× ✓ | 0.0% | 0.457× → 0.454× ✓ | +0.8% |

## Frozen holdout

Complete call geometric mean 3.137× → 3.148× (-0.3%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.174× → 3.140× (+1.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.314× → 9.213× | +1.1% | 9.045× → 9.023× | +0.2% |
| Viterbi | 8.536× → 8.584× | -0.6% | 8.414× → 8.479× | -0.8% |
| AES | 7.838× → 7.917× | -1.0% | 9.684× → 9.576× | +1.1% |
| FFT Transpose | 6.907× → 6.862× | +0.7% | 6.842× → 6.701× | +2.1% |
| BFS Queue | 2.788× → 2.820× | -1.2% | 2.794× → 2.745× | +1.8% |
| BFS Bulk | 2.350× → 2.381× | -1.3% | 2.487× → 2.398× | +3.7% |
| GEMM Blocked | 2.298× → 2.296× | +0.1% | 2.173× → 2.146× | +1.3% |
| KMP | 1.729× → 1.731× | -0.2% | 1.688× → 1.688× | 0.0% |
| GEMM Cubic | 0.263× → 0.265× ✓ | -0.6% | 0.255× → 0.254× ✓ | +0.4% |
