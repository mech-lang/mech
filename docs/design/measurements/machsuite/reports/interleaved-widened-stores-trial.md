# Interleaved sign words for native window results

The broad trial is archived. Over the three matched entry placements, small complete calls gained 6.6% (+1.2% to +9.6%). Large lost 3.2% complete and 4.4% at compiled entry. The hot-loop-aligned large losses were 3.8% and 4.0%. Small's hot-loop-aligned results were inconclusive. The follow-up tests an existing cache-size threshold to retain the eligible small-window schedule. Selection used the optimization cases and the holdout stayed sealed.

Compared c41c965ef0 and d748d2f4b4 against the same strict Clang 23.1.4 workers on Apple M3. Each case and boundary uses 48 balanced matched blocks.
The 30 benchmarks match the reference in both source and decoded form. Passed 631 focused Mech tests, the AArch64 emitter tests, 1,544 linked replay checks, and 576 signed window checks. Both supported register allocators passed the 24 direct native store checks, including signed offsets, repeated values and a live output base.

Both store sequences produce eight consecutive I64 results per pair of I32 vectors. Each new structure store interleaves a vector with its sign bits, and the first store advances the base to the second vector's destination. The arithmetic and input loads agree, and the hot loop has no copies or spills in either build.

| Size | Instructions per 24 outputs | Input vector loads | Result store instructions |
| --- | ---: | ---: | ---: |
| large | 109 → 103 | 15 | 6 → 6 |
| small | 101 → 95 | 15 | 6 → 6 |
| stock | 105 → 99 | 15 | 6 → 6 |

## Stencil 2D ratios

| Size | Boundary | Primary Mech/C and speedup | Fixed 0x2e00 | Fixed 0x2e80 | Same arithmetic loop address  |
| --- | --- | --- | --- | --- | --- |
| stock | Complete call | 2.045× → 2.051×, -0.3% (-4.7% to +2.5%) | 2.205× → 2.172×, +1.5% (-3.0% to +4.3%) | 2.206× → 2.226×, -0.9% (-5.3% to +1.5%) | 2.143× → 2.188×, -2.1% (-5.0% to +2.4%) |
| stock | Compiled entry | 2.442× → 2.533×, -3.6% (-5.3% to -0.3%) | 2.453× → 2.427×, +1.1% (-0.7% to +4.3%) | 2.407× → 2.458×, -2.1% (-7.0% to +2.5%) | 2.463× → 2.562×, -3.9% (-8.2% to +1.4%) |
| large | Complete call | 1.325× → 1.361×, -2.7% (-5.3% to -0.1%) | 1.318× → 1.373×, -4.0% (-6.1% to -1.8%) | 1.325× → 1.364×, -2.9% (-5.7% to +0.3%) | 1.297× → 1.348×, -3.8% (-5.9% to -1.8%) |
| large | Compiled entry | 1.520× → 1.597×, -4.8% (-6.4% to -2.5%) | 1.554× → 1.605×, -3.2% (-6.1% to +0.1%) | 1.540× → 1.627×, -5.3% (-7.1% to -1.1%) | 1.529× → 1.592×, -4.0% (-6.1% to -2.6%) |
| small | Complete call | 1.126× → 1.039×, +8.4% (0.0% to +16.2%) | 1.107× → 1.068×, +3.6% (-3.7% to +9.2%) | 1.099× → 1.020×, +7.8% (-1.8% to +11.7%) | 1.044× → 1.079×, -3.2% (-8.9% to +4.2%) |
| small | Compiled entry | 2.389× → 2.445×, -2.3% (-8.5% to +4.5%) | 2.210× → 2.235×, -1.2% (-6.8% to +7.1%) | 2.500× → 2.444×, +2.3% (-4.3% to +7.3%) | 2.639× → 2.778×, -5.0% (-14.8% to +2.0%) |

## Equal weighting of the three measured placements

| Case and boundary | Speedup and 95% interval |
| --- | --- |
| small, complete call | +6.6% (+1.2% to +9.6%) |
| small, compiled entry | -0.4% (-4.1% to +2.8%) |
| stock, complete call | +0.1% (-2.4% to +1.6%) |
| stock, compiled entry | -1.6% (-3.3% to +0.7%) |
| large, complete call | -3.2% (-4.7% to -1.7%) |
| large, compiled entry | -4.4% (-5.7% to -2.5%) |

## Full optimization set

Complete call geometric mean 1.121× → 1.127× (-0.5%). Upper 95% bound below 1× in 7/30 → 9/30.
Compiled entry geometric mean 1.182× → 1.189× (-0.6%). Upper 95% bound below 1× in 8/30 → 8/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.045× → 2.051× | -0.3% | 2.442× → 2.533× | -3.6% |
| SpMV ELLPACK, stock | 1.811× → 1.820× | -0.5% | 1.853× → 1.794× | +3.3% |
| SpMV CRS, small | 1.612× → 1.709× | -5.7% | 1.553× → 1.500× | +3.6% |
| SpMV ELLPACK, small | 1.706× → 1.705× | 0.0% | 1.587× → 1.621× | -2.1% |
| SpMV CRS, stock | 1.571× → 1.588× | -1.1% | 1.670× → 1.651× | +1.2% |
| Radix Sort, small | 1.499× → 1.535× | -2.3% | 1.432× → 1.436× | -0.2% |
| MD KNN, small | 1.450× → 1.465× | -1.0% | 1.221× → 1.259× | -3.0% |
| SpMV ELLPACK, large | 1.411× → 1.422× | -0.8% | 1.412× → 1.442× | -2.1% |
| MD Grid, small | 1.418× → 1.379× | +2.9% | 1.456× → 1.499× | -2.8% |
| Stencil 2D, large | 1.325× → 1.361× | -2.7% | 1.520× → 1.597× | -4.8% |
| Stencil 3D, large | 1.327× → 1.324× | +0.2% | 1.324× → 1.327× | -0.2% |
| Radix Sort, large | 1.309× → 1.308× | +0.1% | 1.330× → 1.322× | +0.6% |
| MD Grid, stock | 1.230× → 1.212× | +1.5% | 1.086× → 1.175× | -7.6% |
| Radix Sort, stock | 1.204× → 1.191× | +1.1% | 1.227× → 1.227× | 0.0% |
| Merge Sort, small | 1.185× → 1.179× | +0.5% | 1.105× → 1.108× | -0.3% |
| SpMV CRS, large | 0.990× → 1.136× | -12.8% | 1.289× → 1.262× | +2.2% |
| Needleman–Wunsch, small | 1.134× → 1.132× | +0.2% | 1.365× → 1.350× | +1.1% |
| MD Grid, large | 1.040× → 1.052× | -1.2% | 1.028× → 1.091× | -5.7% |
| Stencil 2D, small | 1.126× → 1.039× | +8.4% | 2.389× → 2.445× | -2.3% |
| Backprop, small | 1.018× → 1.024× | -0.6% | 1.011× → 1.006× | +0.5% |
| Backprop, stock | 0.998× → 0.998× | 0.0% | 1.000× → 0.998× ✓ | +0.2% |
| Backprop, large | 0.999× → 0.998× ✓ | +0.2% | 0.998× → 0.998× | -0.1% |
| Stencil 3D, small | 0.977× → 0.931× ✓ | +5.0% | 1.365× → 1.351× | +1.0% |
| MD KNN, large | 0.850× → 0.873× ✓ | -2.7% | 0.764× → 0.770× ✓ | -0.8% |
| Merge Sort, stock | 0.853× → 0.853× ✓ | +0.1% | 0.832× → 0.844× ✓ | -1.4% |
| MD KNN, stock | 0.809× → 0.829× ✓ | -2.4% | 0.965× → 0.959× ✓ | +0.6% |
| Merge Sort, large | 0.779× → 0.777× ✓ | +0.2% | 0.773× → 0.773× ✓ | +0.1% |
| Stencil 3D, stock | 0.749× → 0.751× ✓ | -0.2% | 0.716× → 0.701× ✓ | +2.2% |
| Needleman–Wunsch, stock | 0.551× → 0.551× ✓ | 0.0% | 0.611× → 0.599× ✓ | +1.9% |
| Needleman–Wunsch, large | 0.441× → 0.443× ✓ | -0.6% | 0.463× → 0.458× ✓ | +1.1% |
