# MachSuite timings for Mech `f07c0d6338`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `bef5b707d6` and `f07c0d6338` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.052× → 1.067× | -1.4% | 14/30 | 1.134× → 1.135× | -0.1% | 13/30 |
| Frozen holdout | 3.246× → 3.228× | +0.6% | 1/9 | 3.325× → 3.350× | -0.8% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.001× → 2.342× | -14.6% | 3.031× → 2.594× | +16.9% |
| Stencil 2D, stock | 1.976× → 1.982× | -0.3% | 2.404× → 2.420× | -0.7% |
| MD Grid, small | 1.648× → 1.767× | -6.7% | 1.542× → 1.507× | +2.4% |
| SpMV CRS, stock | 1.534× → 1.689× | -9.2% | 1.600× → 1.552× | +3.1% |
| SpMV ELLPACK, small | 1.618× → 1.605× | +0.8% | 1.491× → 1.649× | -9.6% |
| SpMV CRS, small | 1.514× → 1.588× | -4.6% | 1.518× → 1.625× | -6.6% |
| MD KNN, small | 1.538× → 1.553× | -0.9% | 1.316× → 1.271× | +3.5% |
| Radix Sort, small | 1.484× → 1.496× | -0.8% | 1.445× → 1.462× | -1.1% |
| Stencil 2D, large | 1.310× → 1.319× | -0.7% | 1.509× → 1.531× | -1.4% |
| Needleman–Wunsch, small | 1.315× → 1.289× | +2.0% | 1.375× → 1.454× | -5.4% |
| Radix Sort, large | 1.313× → 1.283× | +2.3% | 1.320× → 1.323× | -0.2% |
| SpMV ELLPACK, large | 1.273× → 1.215× | +4.8% | 2.023× → 1.965× | +3.0% |
| MD Grid, stock | 1.196× → 1.197× | -0.1% | 1.152× → 1.130× | +2.0% |
| Radix Sort, stock | 1.193× → 1.179× | +1.1% | 1.216× → 1.220× | -0.3% |
| SpMV CRS, large | 1.214× → 1.143× | +6.2% | 1.393× → 1.633× | -14.7% |
| Stencil 2D, small | 0.927× → 1.018× | -8.9% | 2.417× → 2.279× | +6.1% |
| Backprop, small | 0.985× → 0.985× ✓ | 0.0% | 0.979× → 0.974× ✓ | +0.6% |
| MD Grid, large | 0.975× → 0.975× ✓ | 0.0% | 0.969× → 0.967× ✓ | +0.2% |
| Backprop, stock | 0.950× → 0.951× ✓ | -0.1% | 0.949× → 0.948× ✓ | +0.1% |
| Backprop, large | 0.948× → 0.948× ✓ | 0.0% | 0.946× → 0.947× ✓ | -0.1% |
| Stencil 3D, large | 0.937× → 0.930× ✓ | +0.8% | 0.905× → 0.909× ✓ | -0.5% |
| Merge Sort, small | 0.932× → 0.911× ✓ | +2.3% | 0.817× → 0.811× ✓ | +0.7% |
| Stencil 3D, small | 0.819× → 0.906× ✓ | -9.6% | 1.184× → 1.105× | +7.1% |
| MD KNN, large | 0.854× → 0.864× ✓ | -1.1% | 0.816× → 0.805× ✓ | +1.3% |
| MD KNN, stock | 0.803× → 0.808× ✓ | -0.6% | 0.890× → 0.916× ✓ | -2.8% |
| Stencil 3D, stock | 0.575× → 0.581× ✓ | -1.1% | 0.517× → 0.527× ✓ | -1.9% |
| Merge Sort, stock | 0.580× → 0.573× ✓ | +1.2% | 0.560× → 0.552× ✓ | +1.6% |
| Needleman–Wunsch, stock | 0.552× → 0.556× ✓ | -0.9% | 0.590× → 0.600× ✓ | -1.7% |
| Merge Sort, large | 0.510× → 0.510× ✓ | 0.0% | 0.504× → 0.504× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.442× → 0.443× ✓ | -0.1% | 0.456× → 0.458× ✓ | -0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.328× → 10.864× | +4.3% | 15.444× → 15.776× | -2.1% |
| FFT | 9.163× → 9.153× | +0.1% | 9.006× → 9.010× | 0.0% |
| Viterbi | 8.096× → 8.098× | 0.0% | 8.143× → 8.141× | 0.0% |
| FFT Transpose | 6.856× → 6.895× | -0.6% | 6.778× → 6.801× | -0.3% |
| BFS Queue | 2.692× → 2.697× | -0.2% | 2.874× → 2.963× | -3.0% |
| BFS Bulk | 2.392× → 2.352× | +1.7% | 2.250× → 2.250× | 0.0% |
| GEMM Blocked | 2.245× → 2.244× | 0.0% | 2.125× → 2.133× | -0.4% |
| KMP | 1.765× → 1.771× | -0.3% | 1.759× → 1.759× | 0.0% |
| GEMM Cubic | 0.272× → 0.272× ✓ | +0.2% | 0.267× → 0.270× ✓ | -0.9% |

## Compiler evidence

Rows that fit one packed vector retain their original single-row loop. The restored object matches the pre-pairing compiler and the other 29 objects match the paired compiler. All input addresses, extracts and ordered arithmetic stay the same, as do the checked boundaries and scratch lifetime.

The fallback to the original word-width computation runs before publication on an out-of-range input. All 30 optimization cases passed the strict Clang check from original and decoded programs. The native shape tests cover 1,008 cases, with 1,832 linked status and recovery comparisons.

All changed cases have 48 paired blocks at each boundary in each of four matched placements. Counts below follow instruction replay on the frozen inputs.

Single-vector rows recover the exact machine object from before pairing. Every other optimization object is byte-identical to the paired compiler, including the stock and large loops. The four-placement reverse comparison supports the complete-call improvement (+3.43%, +0.35% to +8.03%). Compiled entry moves in the expected direction (+2.83%, −0.87% to +6.49%) but lacks independent confirmation and remains above parity. All three Merge Sort input sizes continue to clear both bounds in the primary experiment.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.819× → 0.906× | -9.6% (-14.1% to +0.8%) | +6.9% (+1.9% to +12.0%) | +11.1% (+3.6% to +17.9%) | +6.5% (-1.8% to +17.0%) | +3.4% (+0.4% to +8.0%) |
| stencil3d/small | Compiled entry | 1.184× → 1.105× | +7.1% (0.0% to +16.2%) | -5.6% (-14.0% to +2.4%) | +10.6% (+3.5% to +17.1%) | 0.0% (-5.6% to +6.1%) | +2.8% (-0.9% to +6.5%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) | New upper 95% Mech/C |
| --- | --- | ---: | ---: | ---: | ---: |
| stencil3d/small | Complete call | 0.854× | 0.825× | +3.4% (+0.4% to +8.0%) | 0.841× |
| stencil3d/small | Compiled entry | 1.182× | 1.149× | +2.8% (-0.9% to +6.5%) | 1.184× |

## Complete rows

| Case | Reached instructions | Arithmetic loop iterations | Result cells written | Packed bytes read |
| --- | ---: | ---: | ---: | ---: |
| stencil3d/small | 10,962 → 11,646 | 98 → 196 | 2,048 → 2,048 | 9,856 → 9,856 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.052× → 1.067× |
| Compiled entry | 1.134× → 1.135× |

Cases below the unrounded upper 95% bound at both boundaries went from 13/30 to 13/30.
