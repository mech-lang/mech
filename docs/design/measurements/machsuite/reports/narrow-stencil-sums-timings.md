# MachSuite timings for Mech `6199f33732`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `02a3f24571` and `6199f33732` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.161× → 1.157× | +0.3% | 11/30 | 1.221× → 1.219× | +0.1% | 9/30 |
| Frozen holdout | 3.115× → 3.116× | 0.0% | 1/9 | 3.082× → 3.098× | -0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.043× → 3.136× | -3.0% | 3.050× → 3.228× | -5.5% |
| Stencil 2D, stock | 2.072× → 2.097× | -1.2% | 2.439× → 2.455× | -0.7% |
| SpMV CRS, small | 1.743× → 1.879× | -7.2% | 1.571× → 1.536× | +2.3% |
| MD Grid, small | 1.747× → 1.772× | -1.4% | 1.463× → 1.430× | +2.3% |
| SpMV CRS, stock | 1.697× → 1.744× | -2.7% | 1.608× → 1.637× | -1.8% |
| SpMV ELLPACK, small | 1.605× → 1.579× | +1.7% | 1.898× → 1.728× | +9.8% |
| MD KNN, small | 1.545× → 1.574× | -1.8% | 1.261× → 1.291× | -2.3% |
| Radix Sort, small | 1.512× → 1.530× | -1.2% | 1.461× → 1.512× | -3.4% |
| Needleman–Wunsch, small | 1.379× → 1.361× | +1.4% | 1.421× → 1.436× | -1.1% |
| Stencil 2D, large | 1.325× → 1.320× | +0.4% | 1.584× → 1.556× | +1.8% |
| MD Grid, stock | 1.265× → 1.318× | -4.0% | 1.189× → 1.234× | -3.7% |
| Radix Sort, large | 1.312× → 1.308× | +0.4% | 1.317× → 1.317× | 0.0% |
| SpMV ELLPACK, large | 1.218× → 1.282× | -5.0% | 1.977× → 1.989× | -0.6% |
| SpMV CRS, large | 1.500× → 1.190× | +26.1% | 1.490× → 1.603× | -7.0% |
| Merge Sort, small | 1.163× → 1.187× | -2.0% | 1.095× → 1.110× | -1.3% |
| Radix Sort, stock | 1.177× → 1.184× | -0.6% | 1.220× → 1.211× | +0.7% |
| Stencil 3D, large | 1.326× → 1.162× | +14.1% | 1.234× → 1.122× | +10.0% |
| MD Grid, large | 1.099× → 1.104× | -0.4% | 1.087× → 1.086× | +0.1% |
| Stencil 2D, small | 0.991× → 1.037× | -4.4% | 2.125× → 2.251× | -5.6% |
| Backprop, small | 0.988× → 0.985× ✓ | +0.2% | 0.977× → 0.968× ✓ | +0.9% |
| Backprop, stock | 0.952× → 0.951× ✓ | +0.1% | 0.948× → 0.948× ✓ | 0.0% |
| Backprop, large | 0.948× → 0.947× ✓ | 0.0% | 0.946× → 0.946× ✓ | 0.0% |
| Stencil 3D, small | 0.919× → 0.911× ✓ | +0.8% | 1.291× → 1.266× | +2.0% |
| MD KNN, large | 0.815× → 0.848× ✓ | -4.0% | 0.793× → 0.789× ✓ | +0.6% |
| Merge Sort, stock | 0.843× → 0.848× ✓ | -0.5% | 0.813× → 0.820× ✓ | -0.8% |
| MD KNN, stock | 0.829× → 0.843× ✓ | -1.7% | 0.966× → 0.963× | +0.3% |
| Merge Sort, large | 0.781× → 0.779× ✓ | +0.3% | 0.775× → 0.776× ✓ | 0.0% |
| Stencil 3D, stock | 0.738× → 0.667× ✓ | +10.7% | 0.685× → 0.630× ✓ | +8.7% |
| Needleman–Wunsch, stock | 0.552× → 0.548× ✓ | +0.6% | 0.605× → 0.603× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.443× → 0.445× ✓ | -0.3% | 0.464× → 0.463× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.268× → 9.120× | +1.6% | 9.028× → 9.049× | -0.2% |
| Viterbi | 8.560× → 8.563× | 0.0% | 8.472× → 8.456× | +0.2% |
| AES | 7.728× → 7.678× | +0.6% | 8.972× → 8.973× | 0.0% |
| FFT Transpose | 6.499× → 6.563× | -1.0% | 6.397× → 6.394× | +0.1% |
| BFS Queue | 2.916× → 2.763× | +5.6% | 2.838× → 2.824× | +0.5% |
| BFS Bulk | 2.317× → 2.435× | -4.8% | 2.223× → 2.214× | +0.4% |
| GEMM Blocked | 2.209× → 2.243× | -1.5% | 2.076× → 2.127× | -2.4% |
| KMP | 1.738× → 1.732× | +0.3% | 1.684× → 1.713× | -1.7% |
| GEMM Cubic | 0.267× → 0.269× ✓ | -0.9% | 0.259× → 0.263× ✓ | -1.5% |

## Compiler evidence

After checking one tighter source-derived range, the compiler packs the immutable grid into signed halfwords. The proved sums use eight halfword lanes. Products and the final combination use signed 32-bit lanes, and public results stay I64.

The stock trace visits 137,115 → 86,406 native instructions and reads 352,800 → 201,600 packed bytes. The large trace visits 324,170 → 208,709 instructions and reads 889,504 → 485,184 packed bytes. Packed writes are halved for both inputs. Only those two numerical objects change.

At a value just outside the tighter range, the compiler tries the original word kernel with the same private allocation. The extra first scan increases reached instructions for this diagnostic. Both paths agree with the exact expected result at and across the signed limit. All 30 source and decoded qualifications, 633 tests, and 1,832 linked recovery comparisons passed.

Retained on the four matched layouts. All four placement-weighted speedup intervals favor the new compiler. All 28 other optimization cases and all nine holdout cases have byte-identical workers.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| stock | Complete call | 0.738× → 0.667× | +10.7% (+7.4% to +14.3%) | +8.0% (+3.5% to +10.4%) | +3.3% (+0.4% to +6.1%) | +6.8% (+3.6% to +12.2%) | +7.2% (+5.3% to +9.1%) |
| stock | Compiled entry | 0.685× → 0.630× | +8.7% (+4.6% to +11.6%) | +9.6% (+5.5% to +13.0%) | +8.3% (+4.5% to +11.2%) | +7.4% (+5.0% to +11.4%) | +8.5% (+6.6% to +10.0%) |
| large | Complete call | 1.326× → 1.162× | +14.1% (+9.6% to +18.1%) | +9.2% (+7.0% to +12.2%) | +9.9% (+7.5% to +11.2%) | +10.3% (+7.0% to +12.8%) | +10.9% (+9.3% to +12.2%) |
| large | Compiled entry | 1.234× → 1.122× | +10.0% (+7.4% to +14.1%) | +10.6% (+8.0% to +12.6%) | +10.2% (+8.3% to +12.9%) | +9.9% (+7.7% to +13.2%) | +10.2% (+8.9% to +11.6%) |

## Reached numerical instructions

| Size | Previous → new | Removed |
| --- | ---: | ---: |
| large | 324,170 → 208,709 | 115,461 |
| stock | 137,115 → 86,406 | 50,709 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.161× → 1.157× |
| Compiled entry | 1.221× → 1.219× |

Cases below the unrounded upper 95% bound at both boundaries went from 9/30 to 9/30.
