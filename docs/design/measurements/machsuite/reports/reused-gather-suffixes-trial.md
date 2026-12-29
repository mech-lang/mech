# ELLPACK row-local padding

Compared compiler commits ce6b15b845 and 9ae982844c
against strict Clang 23.1.4 C on Apple M3.

Reusing loaded suffixes saves indirect reads in every size. The primary and exact-loop timings show regressions especially at small and large sizes. The row code has more extent checks and two extra steady jumps. Test the same checked prefix with the replay separated and a direct row backedge.

All 30 original and decoded cases matched C, and only the three ELLPACK objects changed. All 628 focused tests, 190,512 direct cases, and 3,090 linked checks passed. The compiler keeps suffix records in SIMD registers. Each remaining suffix check proves that all omitted weights are canonical positive zero and all omitted keys are zero. The shortened row executes the first signed-zero addition and checks its result before publication. The previous row implementation replays an unordered result.

| Optimization set | Previous ratio | New ratio | Speedup | Below C at upper 95% bound |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.139× | 1.161× | -1.9% | 8/30 → 8/30 |
| Compiled entry | 1.170× | 1.206× | -3.0% | 7/30 → 7/30 |

7/30 → 7/30 pass both boundaries.

## ELLPACK at matched addresses

| Size | Boundary | Placement | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| Small | Complete call | Primary | 1.633× | 2.014× | -18.9% (-23.8% to -12.5%) |
| Small | Complete call | 2e00 | 1.698× | 2.053× | -17.3% (-24.1% to -10.9%) |
| Small | Complete call | 2e80 | 1.729× | 2.229× | -22.4% (-28.4% to -13.7%) |
| Small | Compiled entry | Primary | 1.715× | 2.269× | -24.4% (-29.2% to -16.7%) |
| Small | Compiled entry | 2e00 | 1.836× | 2.131× | -13.8% (-18.4% to -9.1%) |
| Small | Compiled entry | 2e80 | 1.797× | 2.221× | -19.1% (-27.0% to -12.2%) |
| Stock | Complete call | Primary | 1.843× | 1.810× | +1.8% (-5.3% to +12.1%) |
| Stock | Complete call | 2e00 | 1.926× | 2.777× | -30.6% (-39.9% to -18.2%) |
| Stock | Complete call | 2e80 | 1.678× | 3.026× | -44.5% (-52.3% to -32.6%) |
| Stock | Compiled entry | Primary | 1.941× | 2.275× | -14.7% (-23.8% to -9.8%) |
| Stock | Compiled entry | 2e00 | 2.176× | 2.846× | -23.5% (-41.1% to +7.1%) |
| Stock | Compiled entry | 2e80 | 1.481× | 2.311× | -35.9% (-43.6% to -28.0%) |
| Large | Complete call | Primary | 1.335× | 1.846× | -27.7% (-36.7% to -20.3%) |
| Large | Complete call | 2e00 | 1.637× | 1.791× | -8.6% (-20.2% to +0.3%) |
| Large | Complete call | 2e80 | 1.508× | 2.458× | -38.6% (-46.1% to -35.1%) |
| Large | Compiled entry | Primary | 1.432× | 1.923× | -25.5% (-35.7% to -19.2%) |
| Large | Compiled entry | 2e00 | 1.429× | 1.762× | -18.9% (-25.0% to -14.4%) |
| Large | Compiled entry | 2e80 | 1.939× | 2.115× | -8.3% (-22.4% to +12.3%) |

## Exact loop address

| Size | Boundary | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | ---: | ---: | ---: |
| Large | Compiled entry | 1.457× | 1.889× | -22.9% (-31.8% to -15.1%) |
| Large | Complete call | 1.418× | 1.876× | -24.4% (-32.6% to -14.8%) |
| Small | Compiled entry | 1.704× | 2.204× | -22.7% (-29.4% to -15.8%) |
| Small | Complete call | 1.608× | 2.014× | -20.1% (-24.6% to -11.6%) |
| Stock | Compiled entry | 1.891× | 2.495× | -24.2% (-31.4% to -16.2%) |
| Stock | Complete call | 1.932× | 1.873× | +3.2% (-0.9% to +9.2%) |

## Verified instructions

Every linked numerical instruction matches the emitted object. Public entries and leaf starts were placed at the same addresses within each comparison. The loop offsets within those leaves differ.

| Size | Row instructions | Gathers | Output stores | Leaf bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 11,032 → 12,480 | 932 → 744 | 124 → 247 | 1,700 → 820 |
| Stock | 24,513 → 27,941 | 2,322 → 1,886 | 247 → 494 | 1,328 → 820 |
| Large | 59,512 → 55,898 | 4,852 → 3,772 | 988 → 988 | 512 → 876 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, small | 1.633× → 2.014× | -18.9% | 1.715× → 2.269× | -24.4% |
| Stencil 2D, stock | 2.037× → 1.994× | +2.2% | 2.395× → 2.363× | +1.4% |
| SpMV ELLPACK, large | 1.335× → 1.846× | -27.7% | 1.432× → 1.923× | -25.5% |
| SpMV ELLPACK, stock | 1.843× → 1.810× | +1.8% | 1.941× → 2.275× | -14.7% |
| SpMV CRS, small | 1.652× → 1.728× | -4.4% | 1.483× → 1.573× | -5.7% |
| SpMV CRS, stock | 1.805× → 1.692× | +6.7% | 1.235× → 1.490× | -17.1% |
| MD Grid, small | 1.592× → 1.603× | -0.7% | 1.344× → 1.411× | -4.7% |
| MD KNN, small | 1.451× → 1.493× | -2.8% | 1.220× → 1.227× | -0.6% |
| Radix Sort, small | 1.479× → 1.468× | +0.8% | 1.461× → 1.450× | +0.7% |
| Stencil 2D, large | 1.337× → 1.337× | 0.0% | 1.521× → 1.517× | +0.3% |
| Stencil 3D, large | 1.351× → 1.333× | +1.4% | 1.302× → 1.312× | -0.8% |
| Radix Sort, large | 1.296× → 1.325× | -2.2% | 1.327× → 1.324× | +0.2% |
| Needleman–Wunsch, small | 1.322× → 1.317× | +0.4% | 1.368× → 1.362× | +0.4% |
| MD Grid, stock | 1.294× → 1.242× | +4.2% | 1.233× → 1.152× | +7.0% |
| SpMV CRS, large | 1.129× → 1.235× | -8.5% | 1.402× → 1.421× | -1.4% |
| Merge Sort, small | 1.159× → 1.168× | -0.8% | 1.095× → 1.068× | +2.5% |
| Radix Sort, stock | 1.155× → 1.162× | -0.6% | 1.228× → 1.213× | +1.2% |
| MD Grid, large | 1.095× → 1.099× | -0.4% | 1.093× → 1.091× | +0.1% |
| Backprop, small | 1.055× → 1.062× | -0.6% | 1.066× → 1.058× | +0.8% |
| Backprop, stock | 1.033× → 1.030× | +0.3% | 1.029× → 1.028× | +0.1% |
| Stencil 2D, small | 1.028× → 1.028× | 0.0% | 2.250× → 2.250× | 0.0% |
| Backprop, large | 1.027× → 1.028× | 0.0% | 1.027× → 1.026× | +0.1% |
| MD KNN, stock | 0.917× → 0.902× ✓ | +1.6% | 0.960× → 0.954× ✓ | +0.6% |
| Stencil 3D, small | 0.888× → 0.902× ✓ | -1.6% | 1.211× → 1.210× | +0.1% |
| Merge Sort, stock | 0.837× → 0.843× ✓ | -0.7% | 0.804× → 0.797× ✓ | +0.9% |
| MD KNN, large | 0.826× → 0.832× ✓ | -0.8% | 0.726× → 0.729× ✓ | -0.4% |
| Merge Sort, large | 0.778× → 0.779× ✓ | -0.1% | 0.775× → 0.774× ✓ | 0.0% |
| Stencil 3D, stock | 0.735× → 0.740× ✓ | -0.6% | 0.673× → 0.685× ✓ | -1.7% |
| Needleman–Wunsch, stock | 0.544× → 0.545× ✓ | 0.0% | 0.597× → 0.595× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.440× → 0.436× ✓ | +1.0% | 0.454× → 0.454× ✓ | 0.0% |
