# MachSuite timings for Mech `e7c57b3e4d`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `c0ab28bd25` and `e7c57b3e4d` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.078× → 1.062× | +1.5% | 13/30 | 1.145× → 1.125× | +1.8% | 13/30 |
| Frozen holdout | 3.170× → 3.173× | -0.1% | 1/9 | 3.155× → 3.133× | +0.7% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.719× → 2.082× | +30.6% | 2.815× → 2.611× | +7.8% |
| Stencil 2D, stock | 2.095× → 2.064× | +1.5% | 2.426× → 2.434× | -0.3% |
| SpMV ELLPACK, small | 1.750× → 1.823× | -4.0% | 1.484× → 1.483× | 0.0% |
| SpMV CRS, stock | 1.624× → 1.688× | -3.8% | 1.558× → 1.366× | +14.1% |
| SpMV CRS, small | 1.486× → 1.541× | -3.6% | 1.607× → 1.535× | +4.7% |
| MD Grid, small | 1.566× → 1.533× | +2.2% | 1.539× → 1.462× | +5.3% |
| MD KNN, small | 1.497× → 1.510× | -0.9% | 1.273× → 1.303× | -2.3% |
| Radix Sort, small | 1.497× → 1.482× | +1.0% | 1.459× → 1.427× | +2.2% |
| Stencil 2D, large | 1.305× → 1.332× | -2.1% | 1.521× → 1.534× | -0.8% |
| Radix Sort, large | 1.308× → 1.300× | +0.6% | 1.320× → 1.313× | +0.5% |
| Needleman–Wunsch, small | 1.302× → 1.277× | +2.0% | 1.382× → 1.385× | -0.2% |
| MD Grid, stock | 1.158× → 1.227× | -5.7% | 1.176× → 1.190× | -1.1% |
| Radix Sort, stock | 1.188× → 1.189× | 0.0% | 1.237× → 1.228× | +0.7% |
| SpMV ELLPACK, large | 1.170× → 1.144× | +2.2% | 1.925× → 2.011× | -4.3% |
| SpMV CRS, large | 1.172× → 1.110× | +5.6% | 1.333× → 1.585× | -15.9% |
| Stencil 2D, small | 1.000× → 1.019× | -1.8% | 2.369× → 2.290× | +3.4% |
| MD Grid, large | 0.993× → 0.993× ✓ | 0.0% | 0.977× → 0.975× ✓ | +0.2% |
| Backprop, small | 0.985× → 0.986× ✓ | -0.2% | 0.979× → 0.973× ✓ | +0.6% |
| Stencil 3D, large | 0.992× → 0.983× | +0.9% | 0.925× → 0.941× ✓ | -1.7% |
| Backprop, stock | 0.950× → 0.950× ✓ | 0.0% | 0.947× → 0.947× ✓ | +0.1% |
| Backprop, large | 0.949× → 0.949× ✓ | 0.0% | 0.947× → 0.946× ✓ | +0.1% |
| Merge Sort, small | 0.965× → 0.909× ✓ | +6.2% | 0.914× → 0.849× ✓ | +7.7% |
| MD KNN, large | 0.858× → 0.862× ✓ | -0.6% | 0.817× → 0.814× ✓ | +0.4% |
| Stencil 3D, small | 0.897× → 0.860× ✓ | +4.3% | 1.158× → 1.079× | +7.4% |
| MD KNN, stock | 0.829× → 0.827× ✓ | +0.3% | 0.983× → 0.889× ✓ | +10.5% |
| Stencil 3D, stock | 0.603× → 0.603× ✓ | 0.0% | 0.537× → 0.525× ✓ | +2.2% |
| Merge Sort, stock | 0.627× → 0.575× ✓ | +9.1% | 0.606× → 0.558× ✓ | +8.5% |
| Needleman–Wunsch, stock | 0.551× → 0.549× ✓ | +0.3% | 0.598× → 0.595× ✓ | +0.6% |
| Merge Sort, large | 0.547× → 0.512× ✓ | +6.8% | 0.542× → 0.503× ✓ | +7.8% |
| Needleman–Wunsch, large | 0.444× → 0.448× ✓ | -0.9% | 0.458× → 0.456× ✓ | +0.4% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.481× → 9.478× | 0.0% | 9.170× → 9.211× | -0.4% |
| AES | 8.833× → 8.861× | -0.3% | 9.393× → 9.295× | +1.0% |
| Viterbi | 8.107× → 8.119× | -0.1% | 8.133× → 8.126× | +0.1% |
| FFT Transpose | 6.692× → 6.601× | +1.4% | 6.495× → 6.539× | -0.7% |
| BFS Queue | 2.744× → 2.856× | -3.9% | 2.886× → 2.835× | +1.8% |
| BFS Bulk | 2.405× → 2.376× | +1.2% | 2.317× → 2.240× | +3.4% |
| GEMM Blocked | 2.250× → 2.240× | +0.5% | 2.135× → 2.129× | +0.3% |
| KMP | 1.748× → 1.742× | +0.3% | 1.765× → 1.767× | -0.1% |
| GEMM Cubic | 0.274× → 0.273× ✓ | +0.2% | 0.270× → 0.268× ✓ | +0.7% |

## Compiler evidence

For admitted forward and reflected halves, one byte offset controls both copies and an odd final cell stays in bounds on each side. The first two short widths, unproved spans, ordered comparisons, source fees and both observable banks are preserved.

All 120 combinations of optimization case, boundary and input form match the published compiler's output digest and storage trace. The four placements match the primary entry, two fixed entries and the first load in the main selection loop. Each layout receives equal weight.

The 640 focused tests, 21,120 independent span checks, 48 linked recovery checks, and all 30 original and decoded reference-output qualifications passed.

The two equal-length copies use a common backedge. Each continuing group now takes nine instructions for four copied cells. All six four-placement speedup intervals clear zero. Small complete calls improve by 7.51%, stock by 8.78% and large by 7.31%. Compiled entry gains are 7.86%, 9.66% and 7.33%. Every new upper ratio bound clears parity. The primary joint count rose by one on a byte-identical MD KNN worker. Credit only the six changed Merge Sort results.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Merge Sort placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Four-range loop matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| merge/small | Complete call | 0.965× → 0.909× | +6.2% (-1.2% to +11.0%) | +7.3% (+1.2% to +12.1%) | +8.7% (+2.1% to +12.5%) | +8.0% (+2.3% to +12.2%) | +7.5% (+4.1% to +9.6%) |
| merge/small | Compiled entry | 0.914× → 0.849× | +7.7% (+4.5% to +12.2%) | +6.8% (+2.8% to +11.1%) | +8.9% (+4.8% to +13.5%) | +8.1% (+5.1% to +15.4%) | +7.9% (+6.1% to +10.3%) |
| merge/stock | Complete call | 0.627× → 0.575× | +9.1% (+5.4% to +11.1%) | +9.3% (+6.1% to +12.0%) | +9.0% (+6.0% to +10.1%) | +7.7% (+5.4% to +11.1%) | +8.8% (+7.2% to +9.9%) |
| merge/stock | Compiled entry | 0.606× → 0.558× | +8.5% (+3.5% to +11.0%) | +9.3% (+5.9% to +12.9%) | +11.1% (+6.3% to +12.4%) | +9.8% (+7.7% to +11.6%) | +9.7% (+7.5% to +10.6%) |
| merge/large | Complete call | 0.547× → 0.512× | +6.8% (+6.1% to +7.6%) | +8.0% (+7.2% to +8.8%) | +7.1% (+5.9% to +8.0%) | +7.3% (+6.3% to +8.3%) | +7.3% (+6.8% to +7.8%) |
| merge/large | Compiled entry | 0.542× → 0.503× | +7.8% (+7.1% to +8.3%) | +7.1% (+6.3% to +8.3%) | +6.5% (+5.4% to +8.0%) | +7.9% (+7.3% to +8.7%) | +7.3% (+7.0% to +7.9%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| merge/small | Complete call | 0.988× | 0.919× | +7.5% (+4.1% to +9.6%) |
| merge/small | Compiled entry | 0.896× | 0.831× | +7.9% (+6.1% to +10.3%) |
| merge/stock | Complete call | 0.624× | 0.574× | +8.8% (+7.2% to +9.9%) |
| merge/stock | Compiled entry | 0.603× | 0.550× | +9.7% (+7.5% to +10.6%) |
| merge/large | Complete call | 0.549× | 0.512× | +7.3% (+6.8% to +7.8%) |
| merge/large | Compiled entry | 0.542× | 0.505× | +7.3% (+7.0% to +7.9%) |

## Copy loop work

Each pair of consecutive words is still copied exactly once. The table counts the forward and reflected loop bodies together, excluding the setup, scalar tails and selection loop. Every complete copy in the measured fixtures has even width. Direct checks also cover odd widths.

| Case | Copied cells | Loop iterations | Reached instructions |
| --- | ---: | ---: | ---: |
| merge/small | 3,584 | 1,792 → 896 | 18,054 → 8,064 |
| merge/stock | 18,432 | 9,216 → 4,608 | 93,702 → 41,472 |
| merge/large | 90,112 | 45,056 → 22,528 | 460,806 → 202,752 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.078× → 1.062× |
| Compiled entry | 1.145× → 1.125× |

Cases below the unrounded upper 95% bound at both boundaries went from 11/30 to 12/30.
