# MachSuite timings for Mech `527da6d673`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `6545c916b2` and `527da6d673` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.293× → 1.283× | +0.8% | 6/30 | 1.375× → 1.363× | +0.9% | 5/30 |
| Frozen holdout | 3.678× → 3.671× | +0.2% | 1/9 | 3.718× → 3.724× | -0.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.024× → 2.067× | -2.0% | 2.521× → 2.456× | +2.6% |
| MD Grid, small | 2.008× → 2.044× | -1.8% | 2.039× → 1.869× | +9.1% |
| SpMV CRS, stock | 1.717× → 1.692× | +1.5% | 1.356× → 1.356× | 0.0% |
| Backprop, small | 1.658× → 1.655× | +0.2% | 1.649× → 1.649× | 0.0% |
| MD KNN, small | 1.657× → 1.643× | +0.9% | 1.455× → 1.485× | -2.0% |
| Backprop, stock | 1.641× → 1.643× | -0.1% | 1.643× → 1.645× | -0.1% |
| Backprop, large | 1.636× → 1.634× | +0.1% | 1.636× → 1.634× | +0.1% |
| Radix Sort, small | 1.605× → 1.596× | +0.5% | 1.578× → 1.600× | -1.4% |
| SpMV ELLPACK, stock | 1.517× → 1.577× | -3.8% | 1.930× → 1.900× | +1.6% |
| SpMV ELLPACK, small | 1.556× → 1.571× | -0.9% | 1.571× → 1.607× | -2.2% |
| SpMV CRS, small | 1.545× → 1.515× | +2.0% | 1.483× → 1.464× | +1.3% |
| MD Grid, stock | 1.692× → 1.491× | +13.5% | 1.618× → 1.443× | +12.1% |
| Radix Sort, large | 1.404× → 1.400× | +0.3% | 1.430× → 1.435× | -0.4% |
| Stencil 2D, large | 1.379× → 1.376× | +0.3% | 1.594× → 1.594× | 0.0% |
| SpMV CRS, large | 1.464× → 1.370× | +6.9% | 1.590× → 1.611× | -1.3% |
| MD Grid, large | 1.680× → 1.351× | +24.4% | 1.662× → 1.514× | +9.8% |
| Needleman–Wunsch, small | 1.399× → 1.350× | +3.6% | 1.706× → 1.770× | -3.6% |
| SpMV ELLPACK, large | 1.296× → 1.341× | -3.3% | 1.427× → 1.385× | +3.0% |
| Stencil 3D, large | 1.327× → 1.336× | -0.6% | 1.298× → 1.290× | +0.7% |
| Radix Sort, stock | 1.280× → 1.298× | -1.4% | 1.340× → 1.338× | +0.2% |
| Merge Sort, small | 1.161× → 1.181× | -1.7% | 1.089× → 1.077× | +1.1% |
| MD KNN, stock | 1.139× → 1.125× | +1.3% | 1.223× → 1.226× | -0.2% |
| MD KNN, large | 1.087× → 1.114× | -2.4% | 1.091× → 1.082× | +0.8% |
| Stencil 2D, small | 0.973× → 1.018× | -4.4% | 2.473× → 2.500× | -1.1% |
| Stencil 3D, small | 0.826× → 0.856× ✓ | -3.5% | 1.100× → 1.100× | 0.0% |
| Merge Sort, stock | 0.828× → 0.831× ✓ | -0.4% | 0.806× → 0.808× ✓ | -0.2% |
| Needleman–Wunsch, stock | 0.794× → 0.802× ✓ | -1.1% | 0.891× → 0.882× ✓ | +1.0% |
| Merge Sort, large | 0.777× → 0.776× ✓ | +0.2% | 0.771× → 0.772× ✓ | -0.1% |
| Stencil 3D, stock | 0.724× → 0.733× ✓ | -1.3% | 0.673× → 0.678× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.698× → 0.696× ✓ | +0.3% | 0.731× → 0.733× ✓ | -0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.476× → 11.398× | +0.7% | 15.333× → 15.279× | +0.4% |
| FFT | 9.299× → 9.228× | +0.8% | 9.352× → 9.377× | -0.3% |
| Viterbi | 8.403× → 8.406× | 0.0% | 8.574× → 8.579× | -0.1% |
| FFT Transpose | 6.779× → 6.819× | -0.6% | 6.684× → 6.815× | -1.9% |
| BFS Queue | 3.656× → 3.702× | -1.3% | 3.667× → 3.629× | +1.0% |
| BFS Bulk | 3.004× → 2.966× | +1.3% | 2.701× → 2.667× | +1.3% |
| GEMM Blocked | 2.931× → 2.932× | 0.0% | 2.771× → 2.795× | -0.9% |
| KMP | 2.295× → 2.298× | -0.2% | 2.273× → 2.271× | +0.1% |
| GEMM Cubic | 0.274× → 0.272× ✓ | +0.9% | 0.265× → 0.268× ✓ | -0.9% |

## Compiler evidence

The compiler proves that the first comparison in a conjunction or disjunction decides the same arithmetic branch for two consecutive elements. It evaluates the two independent contributions with the existing F64 SIMD emitter and adds each lane to its accumulator in source order. It resumes the scalar loop at the current element on an undecided pair or an odd tail. The three MD Grid cases are the only changed optimization objects.

The three changed sizes together improved from 1.787× to 1.603× C on complete calls (+11.5%) and from 1.763× to 1.599× at entry (+10.3%). Individual 95% intervals supported four gains. Stock and large complete calls gained 13.5% and 24.4%. Small and large entries gained 9.1% and 9.8%. Small complete moved from 2.008× to 2.044× (−1.8%, interval −10.0% to +3.6%). The small complete-call result and the stock entry gain are inconclusive. Selection was recorded on optimization data before holdout execution.

On these inputs the first test admits 1,584, 6,481 and 23,940 pairs from small through large, covering 78.3%, 83.8% and 84.2% of active interactions. A successful pair executes 38 instructions and three vector loads where two decisive scalar visits execute 60 instructions and six scalar loads. There are 78, 222 and 692 inconclusive pair tests at eight instructions apiece. These counts exclude range setup, scalar tails and dispatch. The entry frame increased from 656 to 688 bytes. No stack access occurred inside either reduction loop.

All 383 focused tests, 18,240 synthetic comparisons and 210 linked recovery comparisons passed. Together these cover both Boolean connectives, short ranges, prior partial updates, signed zero, NaNs, infinities, aliasing, truncated descriptors, denial paths and checked arithmetic. Source and decoded programs matched Clang on all sizes.

Both captured profile runs hit the new SIMD loop on each size. Its instructions represented 34–36% of small-case samples, 44–46% of stock and 43–45% of large. The scalar and packed loop bytes matched the qualified and timed binaries. The parent used a previously recorded profile with an identical object. Both formal boundaries use fresh samples with matched entry addresses. All 3,744 timed triplets passed the digest, order and median audit. The other 27 optimization cases and nine holdouts had byte-identical executables in the two Mech roles.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
