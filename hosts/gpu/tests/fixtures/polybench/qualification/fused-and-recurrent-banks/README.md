# Fused matrix epilogues and recurrent matrix updates

This experiment compares the combined compiler changes to a freshly measured baseline, using the same compact entry and pinned strict C MINI kernels in both stages. Each program uses 24 balanced triples. The aggregate is the equal-weight geometric mean across its 15 programs. A speedup of 10% means that previous Mech time divided by new Mech time is 1.10.

| Set | Previous Mech / C | New Mech / C | Speedup | 95% interval for speedup |
| --- | ---: | ---: | ---: | ---: |
| Optimization 15 | 2.317× | 2.107× | +9.99% | +8.36% to +12.53% |
| Holdout 15 | 6.773× | 6.707× | +0.98% | −0.82% to +2.05% |

The optimization gain is resolved. The holdout result is inconclusive. The integration choice and holdout actor hashes were frozen before the first holdout observation.

The Mech timer covers one call to `mech_compact_closed_v2` with input/output descriptors and the system heap prepared. Private allocations, output construction and all work the entry performs before returning are charged. Input restoration, cache preparation, result checking and final cleanup are outside the timer. The denominator for each case is the strict upstream C kernel operating on prepared arrays. The ordinary complete-call comparisons for individual kernels use a separate boundary.

## Individual optimization measurements

| Program | Previous Mech / C | New Mech / C | Speedup |
| --- | ---: | ---: | ---: |
| deriche | 5.724× | 5.769× | -0.78% |
| gramschmidt | 9.290× | 5.634× | +64.91% |
| 2mm | 3.118× | 3.153× | -1.11% |
| cholesky | 2.932× | 2.976× | -1.45% |
| correlation | 3.005× | 2.897× | +3.71% |
| seidel-2d | 2.450× | 2.462× | -0.46% |
| mvt | 2.150× | 2.067× | +4.05% |
| 3mm | 1.783× | 1.950× | -8.53% |
| atax | 1.760× | 1.863× | -5.53% |
| durbin | 5.260× | 1.823× | +188.45% |
| nussinov | 1.742× | 1.735× | +0.42% |
| bicg | 1.453× | 1.480× | -1.79% |
| covariance | 1.239× | 1.243× | -0.37% |
| gemm | 1.010× | 1.025× | -1.44% |
| doitgen | 0.742× | 0.735× | +0.91% |

The two stages contain 2,160 process observations. The source and decoded qualification manifests cover all 30 programs on both compilers. Run `python3 verify-study.py` in this directory to reproduce every recorded estimate and interval and verify the holdout freeze from the included receipts.
