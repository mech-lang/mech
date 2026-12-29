# MachSuite timings for Mech `8ea848cc3d`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `6199f33732` and `8ea848cc3d` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.151× → 1.152× | -0.2% | 11/30 | 1.213× → 1.221× | -0.6% | 9/30 |
| Frozen holdout | 3.226× → 3.228× | -0.1% | 1/9 | 3.298× → 3.301× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.155× → 3.147× | +0.3% | 2.913× → 2.962× | -1.6% |
| Stencil 2D, stock | 2.012× → 2.029× | -0.9% | 2.436× → 2.436× | 0.0% |
| MD Grid, small | 1.795× → 1.789× | +0.3% | 1.505× → 1.519× | -0.9% |
| SpMV CRS, stock | 1.577× → 1.701× | -7.3% | 1.491× → 1.648× | -9.6% |
| SpMV ELLPACK, small | 1.763× → 1.658× | +6.3% | 1.964× → 1.844× | +6.6% |
| SpMV CRS, small | 1.555× → 1.555× | 0.0% | 1.607× → 1.607× | 0.0% |
| Radix Sort, small | 1.492× → 1.490× | +0.1% | 1.453× → 1.456× | -0.2% |
| MD KNN, small | 1.497× → 1.457× | +2.7% | 1.283× → 1.306× | -1.7% |
| SpMV CRS, large | 1.410× → 1.420× | -0.7% | 1.407× → 1.620× | -13.2% |
| Needleman–Wunsch, small | 1.372× → 1.361× | +0.8% | 1.557× → 1.437× | +8.3% |
| Stencil 2D, large | 1.306× → 1.338× | -2.4% | 1.548× → 1.542× | +0.4% |
| Radix Sort, large | 1.316× → 1.313× | +0.2% | 1.318× → 1.315× | +0.2% |
| MD Grid, stock | 1.269× → 1.280× | -0.9% | 1.193× → 1.175× | +1.5% |
| Radix Sort, stock | 1.186× → 1.207× | -1.7% | 1.225× → 1.217× | +0.6% |
| SpMV ELLPACK, large | 1.300× → 1.205× | +7.9% | 2.023× → 1.925× | +5.1% |
| Merge Sort, small | 1.178× → 1.170× | +0.7% | 1.095× → 1.107× | -1.1% |
| Stencil 3D, large | 1.157× → 1.164× | -0.6% | 1.135× → 1.162× | -2.4% |
| MD Grid, large | 1.069× → 1.096× | -2.4% | 1.085× → 1.086× | 0.0% |
| Stencil 2D, small | 1.047× → 1.093× | -4.3% | 2.263× → 2.367× | -4.4% |
| Backprop, small | 0.985× → 0.986× ✓ | -0.1% | 0.977× → 0.980× ✓ | -0.3% |
| Backprop, stock | 0.950× → 0.951× ✓ | -0.2% | 0.948× → 0.948× ✓ | 0.0% |
| Backprop, large | 0.950× → 0.948× ✓ | +0.2% | 0.947× → 0.947× ✓ | 0.0% |
| Stencil 3D, small | 0.854× → 0.891× ✓ | -4.1% | 1.212× → 1.237× | -2.0% |
| Merge Sort, stock | 0.852× → 0.854× ✓ | -0.3% | 0.835× → 0.824× ✓ | +1.4% |
| MD KNN, large | 0.852× → 0.830× ✓ | +2.6% | 0.792× → 0.800× ✓ | -1.0% |
| MD KNN, stock | 0.814× → 0.814× ✓ | 0.0% | 0.956× → 0.981× | -2.5% |
| Merge Sort, large | 0.787× → 0.786× ✓ | +0.2% | 0.776× → 0.775× ✓ | +0.1% |
| Stencil 3D, stock | 0.703× → 0.715× ✓ | -1.8% | 0.623× → 0.608× ✓ | +2.4% |
| Needleman–Wunsch, stock | 0.555× → 0.552× ✓ | +0.7% | 0.590× → 0.601× ✓ | -1.8% |
| Needleman–Wunsch, large | 0.447× → 0.443× ✓ | +0.9% | 0.459× → 0.454× ✓ | +1.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 10.934× → 10.613× | +3.0% | 15.611× → 15.444× | +1.1% |
| FFT | 9.223× → 9.279× | -0.6% | 9.050× → 9.004× | +0.5% |
| Viterbi | 8.353× → 8.334× | +0.2% | 8.430× → 8.418× | +0.1% |
| FFT Transpose | 6.855× → 6.781× | +1.1% | 6.608× → 6.750× | -2.1% |
| BFS Queue | 2.756× → 2.775× | -0.7% | 2.966× → 2.951× | +0.5% |
| BFS Bulk | 2.341× → 2.471× | -5.3% | 2.176× → 2.206× | -1.4% |
| GEMM Blocked | 2.193× → 2.202× | -0.4% | 2.073× → 2.060× | +0.6% |
| KMP | 1.723× → 1.722× | 0.0% | 1.718× → 1.715× | +0.2% |
| GEMM Cubic | 0.269× → 0.263× ✓ | +2.2% | 0.255× → 0.256× ✓ | -0.4% |

## Compiler evidence

Strict Clang's reached small Stencil 3D loop forms three independent pairs in each six-term neighbor sum. The published Mech compiler emits five consecutive dependent vector adds in every Stencil 3D size.

The new compiler balances proved integer addition subtrees. It preserves shared results and rejects a regrouping whose partial sums miss the original signed bound. The emitted dependency depth falls from five to three for the four-lane word and eight-lane halfword schedules.

The three Stencil 3D numerical bodies have identical byte lengths and reached instruction counts. The checked packing and result bytes are identical. The other 27 optimization Objects are byte-identical.

All 30 original and decoded cases match the strict Clang C reference. The 634 native tests, 720 independent native shape checks and 1,832 linked recovery comparisons pass.

Selected before holdout access for a 3.59% small Stencil 3D complete-call gain across the four preplanned placements (95% interval +0.22% to +7.77%). Its complete-call upper bound stays below 1× at every placement. The other five effects are inconclusive.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 0.854× → 0.891× | -4.1% (-8.0% to +6.6%) | +7.8% (0.0% to +15.3%) | +5.5% (-1.7% to +17.0%) | +5.6% (-2.3% to +11.4%) | +3.6% (+0.2% to +7.8%) |
| small | Compiled entry | 1.212× → 1.237× | -2.0% (-11.5% to +6.4%) | -1.2% (-12.1% to +7.0%) | +2.5% (-4.5% to +7.7%) | +3.3% (-2.1% to +9.1%) | +0.6% (-3.9% to +3.7%) |
| stock | Complete call | 0.703× → 0.715× | -1.8% (-13.5% to +10.2%) | -0.9% (-5.0% to +1.9%) | -0.2% (-8.2% to +4.1%) | +1.3% (-3.1% to +6.1%) | -0.4% (-4.2% to +2.8%) |
| stock | Compiled entry | 0.623× → 0.608× | +2.4% (-0.6% to +9.9%) | -0.5% (-3.4% to +1.4%) | -0.3% (-2.2% to +2.8%) | +0.3% (-1.9% to +2.9%) | +0.5% (-0.7% to +2.7%) |
| large | Complete call | 1.157× → 1.164× | -0.6% (-6.1% to +4.6%) | +0.6% (-1.3% to +2.2%) | +0.5% (-2.0% to +3.0%) | -0.6% (-2.8% to +1.2%) | 0.0% (-1.7% to +1.5%) |
| large | Compiled entry | 1.135× → 1.162× | -2.4% (-5.4% to +1.4%) | -0.7% (-2.7% to +1.3%) | +0.7% (-1.1% to +1.9%) | +0.7% (-1.0% to +2.4%) | -0.4% (-1.6% to +0.8%) |

### Ratios across four matched placements

| Size | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 0.913× | 0.881× | +3.6% (+0.2% to +7.8%) |
| small | Compiled entry | 1.171× | 1.164× | +0.6% (-3.9% to +3.7%) |
| stock | Complete call | 0.698× | 0.701× | -0.4% (-4.2% to +2.8%) |
| stock | Compiled entry | 0.616× | 0.613× | +0.5% (-0.7% to +2.7%) |
| large | Complete call | 1.167× | 1.167× | 0.0% (-1.7% to +1.5%) |
| large | Compiled entry | 1.126× | 1.131× | -0.4% (-1.6% to +0.8%) |

## Reached numerical instructions

| Size | Previous → new | Removed |
| --- | ---: | ---: |
| large | 208,709 → 208,709 | 0 |
| small | 15,487 → 15,487 | 0 |
| stock | 86,406 → 86,406 | 0 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.151× → 1.152× |
| Compiled entry | 1.213× → 1.221× |

Cases below the unrounded upper 95% bound at both boundaries went from 9/30 to 9/30.
