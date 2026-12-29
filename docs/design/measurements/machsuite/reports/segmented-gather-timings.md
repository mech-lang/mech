# MachSuite timings for Mech `62a4c55bde`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `fed1754445` and `62a4c55bde` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 2.092× → 1.904× | +9.9% | 1/30 | 2.287× → 2.089× | +9.5% | 1/30 |
| Frozen holdout | 3.554× → 3.537× | +0.5% | 1/9 | 3.481× → 3.478× | +0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.017× → 4.242× | -5.3% | 3.997× → 4.082× | -2.1% |
| MD Grid, stock | 3.214× → 3.132× | +2.6% | 3.179× → 3.080× | +3.2% |
| MD KNN, small | 2.978× → 2.978× | 0.0% | 2.906× → 2.906× | 0.0% |
| Stencil 2D, stock | 2.879× → 2.867× | +0.4% | 3.500× → 3.542× | -1.2% |
| MD Grid, large | 2.719× → 2.747× | -1.0% | 2.759× → 2.698× | +2.2% |
| MD KNN, large | 2.751× → 2.741× | +0.4% | 2.707× → 2.674× | +1.2% |
| Needleman–Wunsch, small | 2.599× → 2.558× | +1.6% | 3.438× → 3.441× | -0.1% |
| Radix Sort, small | 2.357× → 2.390× | -1.4% | 2.342× → 2.330× | +0.5% |
| MD KNN, stock | 2.376× → 2.386× | -0.4% | 2.649× → 2.612× | +1.4% |
| Radix Sort, large | 2.221× → 2.219× | +0.1% | 2.246× → 2.255× | -0.4% |
| Stencil 2D, large | 2.021× → 2.012× | +0.4% | 2.428× → 2.425× | +0.1% |
| Radix Sort, stock | 1.988× → 1.997× | -0.5% | 2.043× → 2.053× | -0.5% |
| Merge Sort, small | 2.040× → 1.997× | +2.1% | 1.936× → 1.921× | +0.8% |
| Needleman–Wunsch, large | 1.895× → 1.895× | 0.0% | 1.956× → 1.942× | +0.7% |
| Needleman–Wunsch, stock | 1.847× → 1.857× | -0.6% | 2.093× → 2.119× | -1.2% |
| Stencil 3D, large | 1.837× → 1.844× | -0.4% | 1.850× → 1.851× | -0.1% |
| SpMV CRS, stock | 2.282× → 1.823× | +25.2% | 2.088× → 1.941× | +7.6% |
| SpMV ELLPACK, small | 2.526× → 1.639× | +54.2% | 2.829× → 1.604× | +76.4% |
| Backprop, stock | 1.634× → 1.637× | -0.2% | 1.633× → 1.628× | +0.3% |
| Backprop, large | 1.629× → 1.627× | +0.1% | 1.629× → 1.630× | 0.0% |
| Backprop, small | 1.625× → 1.611× | +0.9% | 1.607× → 1.606× | 0.0% |
| SpMV ELLPACK, stock | 3.179× → 1.606× | +98.0% | 3.350× → 1.952× | +71.6% |
| Merge Sort, stock | 1.601× → 1.598× | +0.2% | 1.581× → 1.622× | -2.5% |
| SpMV CRS, small | 1.971× → 1.589× | +24.1% | 1.964× → 1.553× | +26.5% |
| Merge Sort, large | 1.566× → 1.548× | +1.2% | 1.528× → 1.562× | -2.1% |
| SpMV ELLPACK, large | 3.326× → 1.381× | +140.9% | 3.942× → 1.649× | +139.0% |
| Stencil 2D, small | 1.279× → 1.237× | +3.4% | 3.084× → 3.084× | 0.0% |
| SpMV CRS, large | 1.728× → 1.189× | +45.3% | 2.479× → 1.592× | +55.8% |
| Stencil 3D, small | 1.046× → 1.054× | -0.7% | 1.581× → 1.554× | +1.8% |
| Stencil 3D, stock | 0.969× → 0.981× ✓ | -1.2% | 0.938× → 0.958× ✓ | -2.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.245× → 9.196× | +0.5% | 9.241× → 9.154× | +1.0% |
| AES | 8.946× → 8.798× | +1.7% | 9.166× → 8.933× | +2.6% |
| Viterbi | 8.570× → 8.544× | +0.3% | 8.534× → 8.560× | -0.3% |
| FFT Transpose | 6.711× → 6.779× | -1.0% | 6.550× → 6.560× | -0.2% |
| BFS Queue | 3.573× → 3.559× | +0.4% | 3.572× → 3.586× | -0.4% |
| BFS Bulk | 2.926× → 2.974× | -1.6% | 2.713× → 2.744× | -1.1% |
| GEMM Blocked | 2.999× → 2.965× | +1.2% | 2.813× → 2.829× | -0.5% |
| KMP | 2.204× → 2.155× | +2.3% | 2.155× → 2.151× | +0.2% |
| GEMM Cubic | 0.275× → 0.274× ✓ | +0.5% | 0.270× → 0.271× ✓ | -0.4% |

## Compiler evidence

The compiler proves an entire comprehension of ordered, indirectly indexed dot products. The existing checked collection boundary validates immutable input spans, allocates one private result and publishes only after every row succeeds. The kernel checks each indirect key before access. A refusal restarts the original checked source. The stock ELLPACK loop goes from 270 instructions for ten successful terms before row management to 79 for a continuing row including its store and advancement. The CRS term goes from 23 to 10. Both loops lose all five stack accesses per term. Strict C executes 48 per ELLPACK row and seven per CRS term.

All twelve changed comparisons improved with 95% speedup intervals above zero. Both Mech entry addresses matched in every comparison. The new helper has no baseline counterpart. The other 24 optimization cases and the nine holdout cases have byte-identical workers. Selection preceded holdout measurement.

All 39 cases matched audited outputs from source and decoded forms. The 361 focused tests and 654 linked recovery comparisons passed. The latter compared exact output bits, status and failure origin with changed keys, offset tables, nonfinite data, aliases, short spans and allocation denials. Two diagnostic samples per size confirmed execution in each new helper. Helper machine bytes matched the timed workers in all six cases, with the same helper address in five of the six diagnostic entry links.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
