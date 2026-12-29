# MachSuite timings for Mech `6093e48721`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `77fcecb4f3` and `6093e48721` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.158× → 1.143× | +1.3% | 8/30 | 1.216× → 1.198× | +1.5% | 7/30 |
| Frozen holdout | 3.143× → 3.165× | -0.7% | 1/9 | 3.143× → 3.112× | +1.0% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.049× → 1.994× | +2.8% | 2.442× → 2.508× | -2.6% |
| SpMV CRS, stock | 1.750× → 1.912× | -8.4% | 1.245× → 1.226× | +1.6% |
| MD Grid, small | 1.953× → 1.876× | +4.1% | 1.709× → 1.621× | +5.5% |
| SpMV ELLPACK, stock | 1.894× → 1.837× | +3.1% | 2.203× → 2.530× | -12.9% |
| SpMV CRS, small | 1.575× → 1.635× | -3.7% | 1.611× → 1.556× | +3.6% |
| SpMV ELLPACK, small | 1.654× → 1.585× | +4.4% | 1.643× → 1.554× | +5.7% |
| MD KNN, small | 1.467× → 1.467× | 0.0% | 1.292× → 1.262× | +2.4% |
| Radix Sort, small | 1.459× → 1.464× | -0.3% | 1.434× → 1.439× | -0.4% |
| MD Grid, stock | 1.280× → 1.380× | -7.2% | 1.293× → 1.179× | +9.7% |
| SpMV ELLPACK, large | 1.282× → 1.351× | -5.1% | 1.479× → 1.449× | +2.1% |
| Stencil 3D, large | 1.323× → 1.316× | +0.5% | 1.296× → 1.292× | +0.3% |
| Stencil 2D, large | 1.307× → 1.309× | -0.1% | 1.525× → 1.547× | -1.4% |
| Radix Sort, large | 1.289× → 1.297× | -0.6% | 1.323× → 1.320× | +0.2% |
| MD Grid, large | 1.233× → 1.233× | 0.0% | 1.232× → 1.224× | +0.6% |
| Radix Sort, stock | 1.181× → 1.172× | +0.8% | 1.220× → 1.211× | +0.7% |
| Merge Sort, small | 1.139× → 1.153× | -1.3% | 1.080× → 1.053× | +2.5% |
| Needleman–Wunsch, small | 1.422× → 1.119× | +27.1% | 1.814× → 1.695× | +7.0% |
| SpMV CRS, large | 1.142× → 1.095× | +4.3% | 1.408× → 1.507× | -6.5% |
| Backprop, small | 1.077× → 1.068× | +0.8% | 1.066× → 1.063× | +0.2% |
| Backprop, stock | 1.034× → 1.034× | 0.0% | 1.033× → 1.030× | +0.3% |
| Backprop, large | 1.028× → 1.028× | 0.0% | 1.026× → 1.027× | -0.1% |
| Stencil 2D, small | 1.037× → 1.009× | +2.7% | 2.145× → 2.048× | +4.7% |
| MD KNN, stock | 0.897× → 0.907× ✓ | -1.1% | 0.977× → 0.963× ✓ | +1.5% |
| Stencil 3D, small | 0.888× → 0.903× ✓ | -1.6% | 1.162× → 1.216× | -4.4% |
| Merge Sort, stock | 0.826× → 0.835× ✓ | -1.1% | 0.807× → 0.809× ✓ | -0.1% |
| MD KNN, large | 0.836× → 0.824× ✓ | +1.4% | 0.737× → 0.743× ✓ | -0.8% |
| Merge Sort, large | 0.779× → 0.780× ✓ | -0.2% | 0.773× → 0.772× ✓ | +0.2% |
| Stencil 3D, stock | 0.722× → 0.735× ✓ | -1.7% | 0.705× → 0.685× ✓ | +2.9% |
| Needleman–Wunsch, stock | 0.602× → 0.542× ✓ | +11.1% | 0.648× → 0.582× ✓ | +11.4% |
| Needleman–Wunsch, large | 0.502× → 0.446× ✓ | +12.5% | 0.521× → 0.460× ✓ | +13.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.336× → 9.329× | +0.1% | 9.116× → 9.225× | -1.2% |
| Viterbi | 8.546× → 8.559× | -0.1% | 8.556× → 8.565× | -0.1% |
| AES | 7.897× → 8.001× | -1.3% | 9.719× → 9.373× | +3.7% |
| FFT Transpose | 6.692× → 6.812× | -1.8% | 6.636× → 6.595× | +0.6% |
| BFS Queue | 2.712× → 2.886× | -6.0% | 2.735× → 2.635× | +3.8% |
| GEMM Blocked | 2.417× → 2.401× | +0.6% | 2.287× → 2.248× | +1.7% |
| BFS Bulk | 2.320× → 2.312× | +0.4% | 2.120× → 2.120× | 0.0% |
| KMP | 1.741× → 1.729× | +0.7% | 1.719× → 1.732× | -0.7% |
| GEMM Cubic | 0.268× → 0.265× ✓ | +1.3% | 0.261× → 0.258× ✓ | +1.4% |

## Compiler evidence

The proved affine fill clears the same private buffer once and writes only nonzero regions. Each of the three canonical score loops has identical machine words before and after. Matched workers verified both the entry and initializer addresses. The original allocation, shaped output, resource guards and checked replay were preserved.

All 628 focused tests, 90 direct calls over 30 forms, 102 linked recovery checks, and exact original and decoded results for all 39 cases passed. Selection used only the optimization set. The other 27 optimization cases and all nine holdouts had identical binaries.

At both alternate placements, the small complete-call wrapper, allocator, entry and initializer had identical addresses within the pair. The small complete-call loss at 0x2e80 persisted in both order groups and all four chronological quarters. Its cause remains open.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Sparse affine initializer

Clear the same privately allocated buffer in one bulk operation. Then emit only the proved nonzero pieces. The original source-order allocation path, output body and ownership are preserved.

The output size stays fixed. The interior rows no longer execute per-cell zero stores in the emitted initializer.

| Size | Interior cells | Bulk clear bytes | Overlay cells | Initializer words |
| --- | ---: | ---: | ---: | ---: |
| Small | 4,225 | 34,848 | 131 | 43 → 33 |
| Stock | 16,384 | 133,128 | 257 | 41 → 36 |
| Large | 66,049 | 532,512 | 515 | 43 → 34 |

The two matched alternate entry placements are separate checks. All changed workers matched the corresponding nonrelocated native body and initializer words at identical addresses within each pair.

| Size | Timing boundary | Primary speedup with 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +27.1% (+21.2% to +32.6%) | +7.6% (+4.3% to +9.8%) | -14.0% (-17.6% to -9.2%) |
| Small | Compiled entry | +7.0% (+2.4% to +10.8%) | +7.2% (+4.2% to +9.8%) | +8.4% (+5.0% to +13.8%) |
| Stock | Complete call | +11.1% (+8.4% to +13.3%) | +11.5% (+9.3% to +14.1%) | +9.2% (+7.5% to +11.6%) |
| Stock | Compiled entry | +11.4% (+9.9% to +13.7%) | +11.9% (+9.0% to +13.4%) | +10.4% (+8.3% to +13.0%) |
| Large | Complete call | +12.5% (+11.0% to +13.7%) | +13.5% (+11.4% to +15.4%) | +10.3% (+8.9% to +13.2%) |
| Large | Compiled entry | +13.3% (+12.4% to +14.3%) | +13.5% (+11.1% to +15.4%) | +12.4% (+10.1% to +14.3%) |

All 628 focused release tests, 90 exact direct calls across 30 forms, 102 linked recovery checks, and exact original and decoded output checks for all 39 cases passed. Only the three Needleman–Wunsch executables changed. The public compiler change contains the lowering and its integration.

Retain the bulk clear for these proved sparse affine fills. Both alternate placements confirm the small entry gain and both stock and large gains. Small complete improves 27.1 percent in the primary comparison and 7.6 percent at 0x2e00, and loses 14.0 percent at 0x2e80. The small loss appears in all four chronological quarters and both A B order groups at that offset. The linked initializer starts at the same address within each pair. Its cause remains unresolved. Preserve the supported gains.
