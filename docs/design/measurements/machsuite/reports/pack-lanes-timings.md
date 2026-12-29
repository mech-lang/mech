# MachSuite timings for Mech `fd726ea401`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `84e788fe10` and `fd726ea401` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.377× → 1.333× | +3.3% | 6/30 | 1.445× → 1.444× | +0.1% | 5/30 |
| Frozen holdout | 3.698× → 3.694× | +0.1% | 1/9 | 3.666× → 3.661× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.313× → 2.275× | +1.6% | 2.716× → 2.725× | -0.3% |
| MD Grid, small | 2.145× → 2.067× | +3.8% | 2.076× → 2.034× | +2.1% |
| Radix Sort, small | 2.002× → 2.003× | -0.1% | 2.009× → 1.993× | +0.8% |
| Radix Sort, large | 1.845× → 1.845× | 0.0% | 1.865× → 1.866× | -0.1% |
| MD Grid, stock | 1.739× → 1.821× | -4.5% | 1.631× → 1.723× | -5.3% |
| SpMV CRS, stock | 1.687× → 1.746× | -3.4% | 1.363× → 1.471× | -7.4% |
| Radix Sort, stock | 1.694× → 1.702× | -0.5% | 1.789× → 1.793× | -0.3% |
| Backprop, small | 1.655× → 1.651× | +0.3% | 1.653× → 1.648× | +0.3% |
| Backprop, stock | 1.639× → 1.639× | 0.0% | 1.646× → 1.645× | +0.1% |
| Backprop, large | 1.634× → 1.634× | 0.0% | 1.633× → 1.635× | -0.1% |
| MD KNN, small | 1.648× → 1.577× | +4.5% | 1.566× → 1.457× | +7.4% |
| MD Grid, large | 1.601× → 1.573× | +1.7% | 1.671× → 1.578× | +5.9% |
| SpMV CRS, small | 1.577× → 1.561× | +1.0% | 1.519× → 1.629× | -6.8% |
| SpMV ELLPACK, stock | 2.725× → 1.517× | +79.7% | 1.863× → 2.774× | -32.9% |
| SpMV ELLPACK, small | 1.486× → 1.514× | -1.9% | 1.587× → 1.569× | +1.1% |
| Needleman–Wunsch, small | 1.385× → 1.399× | -1.0% | 1.779× → 1.779× | 0.0% |
| Stencil 2D, large | 1.368× → 1.378× | -0.7% | 1.624× → 1.596× | +1.7% |
| Stencil 3D, large | 1.314× → 1.321× | -0.5% | 1.298× → 1.315× | -1.3% |
| SpMV ELLPACK, large | 1.447× → 1.275× | +13.5% | 1.476× → 1.164× | +26.7% |
| SpMV CRS, large | 1.394× → 1.231× | +13.3% | 1.627× → 1.571× | +3.6% |
| Merge Sort, small | 1.164× → 1.167× | -0.3% | 1.102× → 1.072× | +2.8% |
| MD KNN, large | 1.202× → 1.159× | +3.7% | 1.167× → 1.087× | +7.4% |
| MD KNN, stock | 1.204× → 1.147× | +5.0% | 1.307× → 1.230× | +6.3% |
| Stencil 2D, small | 1.047× → 1.065× | -1.8% | 2.500× → 2.500× | 0.0% |
| Stencil 3D, small | 0.941× → 0.881× ✓ | +6.8% | 1.338× → 1.324× | +1.0% |
| Merge Sort, stock | 0.828× → 0.827× ✓ | +0.1% | 0.823× → 0.807× ✓ | +2.0% |
| Needleman–Wunsch, stock | 0.793× → 0.799× ✓ | -0.8% | 0.894× → 0.903× ✓ | -0.9% |
| Merge Sort, large | 0.775× → 0.774× ✓ | +0.2% | 0.769× → 0.768× ✓ | +0.2% |
| Stencil 3D, stock | 0.727× → 0.725× ✓ | +0.2% | 0.681× → 0.676× ✓ | +0.7% |
| Needleman–Wunsch, large | 0.701× → 0.701× ✓ | 0.0% | 0.735× → 0.735× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 12.322× → 12.528× | -1.7% | 15.389× → 15.111× | +1.8% |
| FFT | 9.123× → 9.197× | -0.8% | 9.075× → 9.126× | -0.6% |
| Viterbi | 8.633× → 8.627× | +0.1% | 8.647× → 8.674× | -0.3% |
| FFT Transpose | 6.584× → 6.496× | +1.4% | 6.387× → 6.397× | -0.2% |
| BFS Queue | 3.690× → 3.708× | -0.5% | 3.477× → 3.473× | +0.1% |
| BFS Bulk | 3.047× → 2.991× | +1.9% | 2.706× → 2.732× | -1.0% |
| GEMM Blocked | 2.948× → 2.958× | -0.3% | 2.786× → 2.776× | +0.4% |
| KMP | 2.251× → 2.238× | +0.6% | 2.239× → 2.206× | +1.5% |
| GEMM Cubic | 0.271× → 0.270× ✓ | +0.3% | 0.264× → 0.266× ✓ | -0.5% |

## Compiler evidence

On AArch64, building a two-lane F64 vector by replacing the zero upper lane now uses ZIP1.2D. It reads only the low doublewords. Other users still observe the zero extension. One instruction replaces the register move followed by a lane insert. This applies across operators and source programs.

ELLPACK drops from 73 to 68 instructions per row and MD KNN from 48 to 45 per pair. All term checks, ordered scalar additions and uncontracted products remain. No stack references appear in either hot loop. The timed code matched the sampled loop bytes. ELLPACK rows accounted for 95.2–98.8% of samples and MD KNN pairs for 64.0–66.6%.

The six changed cases moved from 1.552× to 1.353× C (+14.7%) complete and from 1.478× to 1.465× (+0.9%) on entry. MD KNN had positive speedup intervals on every size and boundary. Its complete ratio moved from 1.336× to 1.280× (+4.4%) and entry from 1.337× to 1.249× (+7.0%). Stock ELLPACK recovered from 2.725× to 1.517× (+79.7%) complete and regressed from 1.863× to 2.774× (−32.9%) at entry. Large ELLPACK improved 13.5% complete and 26.7% at entry. The small effects were inconclusive.

The two diagnostic offsets gave −6.5% and +12.3% on stock ELLPACK complete, +12.1% and −6.3% on stock entry, +24.4% and −35.6% on large complete and +6.4% and +67.0% on large entry. These diagnostics used the same objects and matched addresses within each pair. They are separate from the primary results. Keep the primary stock entry loss open. The placement comparison limits how much of these swings can be attributed to the eliminated moves.

All 36 AArch64 backend tests, 378 focused tests, 1,734 sparse checks, 336 MD KNN recovery comparisons and 6,400 linked numerical cases passed. All 3,744 scheduled triplets were verified. The other 24 optimization cases and nine frozen holdouts used identical executables. The small Stencil 3D confidence interval now clears parity on complete calls with unchanged code. Selection preceded holdout qualification.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
