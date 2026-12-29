# MachSuite optimization experiment 40c870a730

Processing two independent rows removed 19 instructions per pair, 136 to 117, by reusing ordered SIMD accumulation. The six primary intervals showed no supported gain. Large ELLPACK regressed 13.7% on complete calls and 28.6% at entry. The two diagnostic offsets favored stock complete by 16.4% and 48.4%, but large complete reversed from a 35.7% loss to a 40.7% gain across the same offsets. Keep the code and its placement evidence for follow-up. All 405 tests and 1,734 linked checks passed. The two profiles placed 93.5% to 98.8% of samples inside the paired loop. Its timed bytes matched, with a different profile address for large. The two kernels had equal entry and leaf addresses within every timed comparison. No holdout was measured.

Compared 36ea9d0303 and 40c870a730 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.262× → 1.273× (-0.9%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 2.057× → 2.191× | -6.1% | -13.0% to +13.8% | 1.820× to 2.365× |
| Stencil 2D, stock | 1.987× → 1.968× | +1.0% | -1.3% to +3.9% | 1.791× to 2.000× |
| MD Grid, small | 1.914× → 1.922× | -0.4% | -9.0% to +4.5% | 1.855× to 2.117× |
| SpMV CRS, small | 1.610× → 1.625× | -0.9% | -12.5% to +8.2% | 1.470× to 1.806× |
| MD KNN, small | 1.607× → 1.614× | -0.4% | -3.9% to +4.4% | 1.550× to 1.682× |
| Radix Sort, small | 1.599× → 1.613× | -0.8% | -3.8% to +0.6% | 1.591× to 1.665× |
| SpMV ELLPACK, small | 1.591× → 1.564× | +1.8% | -6.8% to +9.5% | 1.445× to 1.711× |
| MD Grid, large | 1.525× → 1.532× | -0.4% | -8.5% to +6.7% | 1.411× to 1.550× |
| SpMV ELLPACK, stock | 1.549× → 1.525× | +1.6% | -7.6% to +14.3% | 1.381× to 1.632× |
| Backprop, large | 1.479× → 1.481× | -0.1% | -0.3% to +0.1% | 1.478× to 1.483× |
| MD Grid, stock | 1.501× → 1.474× | +1.8% | -8.9% to +9.6% | 1.439× to 1.618× |
| Backprop, small | 1.446× → 1.453× | -0.5% | -1.2% to +0.9% | 1.436× to 1.459× |
| Needleman–Wunsch, small | 1.445× → 1.443× | +0.2% | -3.6% to +3.2% | 1.403× to 1.467× |
| SpMV ELLPACK, large | 1.242× → 1.440× | -13.7% | -17.9% to -8.7% | 1.390× to 1.492× |
| Backprop, stock | 1.429× → 1.429× | 0.0% | -0.2% to +0.2% | 1.427× to 1.431× |
| Radix Sort, large | 1.386× → 1.396× | -0.7% | -1.5% to +0.3% | 1.388× to 1.404× |
| Stencil 3D, large | 1.322× → 1.324× | -0.1% | -2.2% to +7.6% | 1.290× to 1.350× |
| Stencil 2D, large | 1.307× → 1.301× | +0.4% | -2.1% to +2.4% | 1.279× to 1.330× |
| Radix Sort, stock | 1.292× → 1.280× | +1.0% | -0.8% to +2.2% | 1.263× to 1.305× |
| Merge Sort, small | 1.195× → 1.195× | 0.0% | -3.0% to +3.8% | 1.170× to 1.222× |
| SpMV CRS, large | 1.147× → 1.167× | -1.7% | -12.3% to +15.1% | 1.067× to 1.267× |
| Stencil 2D, small | 1.019× → 1.085× | -6.1% | -12.3% to +1.9% | 1.000× to 1.166× |
| MD KNN, stock | 1.062× → 1.062× | 0.0% | -2.2% to +3.9% | 1.026× to 1.088× |
| MD KNN, large | 1.007× → 1.020× | -1.3% | -3.2% to +0.6% | 1.006× to 1.039× |
| Stencil 3D, small | 0.908× → 0.869× ✓ | +4.4% | -5.0% to +13.5% | 0.785× to 0.938× |
| Merge Sort, stock | 0.834× → 0.836× ✓ | -0.2% | -1.7% to +1.6% | 0.826× to 0.851× |
| Needleman–Wunsch, stock | 0.778× → 0.794× ✓ | -1.9% | -3.2% to 0.0% | 0.779× to 0.808× |
| Merge Sort, large | 0.779× → 0.779× ✓ | 0.0% | -0.7% to +1.1% | 0.774× to 0.784× |
| Stencil 3D, stock | 0.724× → 0.731× ✓ | -0.9% | -4.2% to +2.6% | 0.712× to 0.754× |
| Needleman–Wunsch, large | 0.699× → 0.699× ✓ | 0.0% | -1.4% to +1.2% | 0.686× to 0.709× |

## Compiled entry

Optimization geometric mean 1.351× → 1.361× (-0.7%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.718× → 2.621× | +3.7% | -3.9% to +34.0% | 2.020× to 2.908× |
| Stencil 2D, stock | 2.386× → 2.445× | -2.4% | -5.0% to +1.4% | 2.344× to 2.525× |
| Stencil 2D, small | 2.211× → 2.158× | +2.5% | -2.4% to +12.5% | 2.025× to 2.306× |
| MD Grid, small | 2.061× → 2.106× | -2.1% | -13.6% to +9.3% | 1.899× to 2.233× |
| Needleman–Wunsch, small | 1.774× → 1.814× | -2.2% | -7.0% to +9.2% | 1.725× to 1.893× |
| SpMV CRS, stock | 1.872× → 1.784× | +5.0% | -4.5% to +13.4% | 1.695× to 1.969× |
| SpMV ELLPACK, small | 1.656× → 1.639× | +1.0% | -6.9% to +6.5% | 1.515× to 1.885× |
| SpMV ELLPACK, large | 1.147× → 1.606× | -28.6% | -36.4% to -16.7% | 1.394× to 1.821× |
| Radix Sort, small | 1.600× → 1.568× | +2.0% | +0.6% to +4.8% | 1.552× to 1.598× |
| SpMV CRS, small | 1.501× → 1.537× | -2.3% | -9.7% to +9.7% | 1.434× to 1.661× |
| Stencil 2D, large | 1.504× → 1.500× | +0.3% | -1.7% to +2.6% | 1.477× to 1.531× |
| SpMV CRS, large | 1.518× → 1.476× | +2.8% | -2.8% to +8.7% | 1.422× to 1.551× |
| Backprop, small | 1.437× → 1.436× | +0.1% | -1.1% to +0.9% | 1.429× to 1.452× |
| Backprop, stock | 1.426× → 1.429× | -0.2% | -0.3% to +0.1% | 1.424× to 1.432× |
| MD Grid, large | 1.482× → 1.424× | +4.1% | -6.9% to +12.8% | 1.327× to 1.510× |
| Backprop, large | 1.422× → 1.421× | +0.1% | -0.2% to +0.2% | 1.419× to 1.425× |
| MD Grid, stock | 1.433× → 1.418× | +1.0% | -10.0% to +12.4% | 1.368× to 1.556× |
| Radix Sort, large | 1.393× → 1.390× | +0.2% | -0.6% to +0.7% | 1.379× to 1.401× |
| MD KNN, small | 1.402× → 1.333× | +5.1% | -1.1% to +8.6% | 1.314× to 1.375× |
| Radix Sort, stock | 1.317× → 1.308× | +0.7% | -1.3% to +2.4% | 1.280× to 1.334× |
| Stencil 3D, large | 1.293× → 1.296× | -0.2% | -1.9% to +1.7% | 1.277× to 1.318× |
| Stencil 3D, small | 1.132× → 1.184× | -4.4% | -9.7% to +3.3% | 1.129× to 1.230× |
| MD KNN, stock | 1.144× → 1.184× | -3.4% | -5.7% to -0.5% | 1.153× to 1.211× |
| Merge Sort, small | 1.090× → 1.089× | 0.0% | -1.4% to +3.8% | 1.060× to 1.108× |
| MD KNN, large | 1.019× → 1.016× | +0.3% | -1.5% to +1.7% | 1.000× to 1.034× |
| Needleman–Wunsch, stock | 0.884× → 0.882× ✓ | +0.2% | -1.7% to +1.7% | 0.872× to 0.901× |
| Merge Sort, stock | 0.814× → 0.815× ✓ | -0.1% | -1.6% to +1.0% | 0.799× to 0.832× |
| Merge Sort, large | 0.770× → 0.768× ✓ | +0.3% | -0.5% to +0.8% | 0.767× to 0.772× |
| Needleman–Wunsch, large | 0.734× → 0.734× ✓ | 0.0% | -1.1% to +0.7% | 0.728× to 0.746× |
| Stencil 3D, stock | 0.677× → 0.675× ✓ | +0.2% | -2.2% to +2.2% | 0.663× to 0.687× |

## Code placement sensitivity

The comparisons below relink the exact same measured objects at two fixed entry offsets. They do not replace the primary result.

| Case | Boundary | Offset | Mech/C | Speedup | Speedup 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| SpMV ELLPACK, large | Entry | 2e00 | 1.421× → 1.829× | -22.3% | -29.7% to -6.5% |
| SpMV ELLPACK, large | Entry | 2e80 | 1.310× → 1.380× | -5.1% | -10.9% to +3.3% |
| SpMV ELLPACK, large | Complete | 2e00 | 1.229× → 1.910× | -35.7% | -38.9% to -23.9% |
| SpMV ELLPACK, large | Complete | 2e80 | 2.017× → 1.433× | +40.7% | +34.1% to +48.4% |
| SpMV ELLPACK, small | Entry | 2e00 | 1.690× → 1.672× | +1.0% | -6.7% to +9.8% |
| SpMV ELLPACK, small | Entry | 2e80 | 1.724× → 1.638× | +5.2% | -3.1% to +12.5% |
| SpMV ELLPACK, small | Complete | 2e00 | 1.830× → 1.760× | +4.0% | -6.2% to +12.9% |
| SpMV ELLPACK, small | Complete | 2e80 | 1.708× → 1.624× | +5.1% | -5.7% to +12.3% |
| SpMV ELLPACK, stock | Entry | 2e00 | 1.522× → 1.595× | -4.5% | -17.3% to +6.2% |
| SpMV ELLPACK, stock | Entry | 2e80 | 1.750× → 1.777× | -1.5% | -10.2% to +8.2% |
| SpMV ELLPACK, stock | Complete | 2e00 | 1.857× → 1.595× | +16.4% | +6.5% to +24.7% |
| SpMV ELLPACK, stock | Complete | 2e80 | 2.408× → 1.623× | +48.4% | +33.9% to +62.9% |
