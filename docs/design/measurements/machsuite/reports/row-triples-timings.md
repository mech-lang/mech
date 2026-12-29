# MachSuite timings for Mech `0f7155cd57`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `e319c0b5ab` and `0f7155cd57` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.259× → 1.260× | -0.1% | 6/30 | 1.360× → 1.358× | +0.2% | 5/30 |
| Frozen holdout | 3.686× → 3.678× | +0.2% | 1/9 | 3.732× → 3.722× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.877× → 2.361× | -20.5% | 1.784× → 1.882× | -5.2% |
| Stencil 2D, stock | 2.092× → 2.104× | -0.6% | 2.617× → 2.583× | +1.3% |
| MD Grid, small | 1.964× → 1.863× | +5.4% | 2.078× → 1.983× | +4.8% |
| MD KNN, small | 1.617× → 1.602× | +0.9% | 1.392× → 1.385× | +0.5% |
| SpMV CRS, small | 1.662× → 1.600× | +3.9% | 1.577× → 1.652× | -4.6% |
| Radix Sort, small | 1.574× → 1.570× | +0.3% | 1.570× → 1.574× | -0.2% |
| MD Grid, stock | 1.506× → 1.556× | -3.2% | 1.571× → 1.429× | +9.9% |
| SpMV ELLPACK, stock | 1.580× → 1.553× | +1.7% | 1.902× → 1.892× | +0.5% |
| SpMV ELLPACK, small | 1.550× → 1.507× | +2.8% | 1.465× → 1.568× | -6.6% |
| Backprop, large | 1.481× → 1.481× | 0.0% | 1.420× → 1.420× | 0.0% |
| MD Grid, large | 1.436× → 1.460× | -1.7% | 1.486× → 1.335× | +11.3% |
| Backprop, small | 1.455× → 1.440× | +1.1% | 1.434× → 1.432× | +0.1% |
| Backprop, stock | 1.426× → 1.428× | -0.2% | 1.427× → 1.427× | 0.0% |
| Radix Sort, large | 1.393× → 1.403× | -0.7% | 1.402× → 1.406× | -0.3% |
| Needleman–Wunsch, small | 1.391× → 1.375× | +1.2% | 1.745× → 1.782× | -2.1% |
| Stencil 2D, large | 1.386× → 1.363× | +1.8% | 1.614× → 1.599× | +0.9% |
| Stencil 3D, large | 1.328× → 1.306× | +1.7% | 1.302× → 1.311× | -0.7% |
| SpMV ELLPACK, large | 1.312× → 1.301× | +0.8% | 1.479× → 1.455× | +1.7% |
| Radix Sort, stock | 1.261× → 1.259× | +0.2% | 1.302× → 1.310× | -0.6% |
| Merge Sort, small | 1.186× → 1.151× | +3.1% | 1.098× → 1.068× | +2.8% |
| SpMV CRS, large | 1.076× → 1.095× | -1.7% | 1.596× → 1.602× | -0.4% |
| MD KNN, stock | 1.067× → 1.060× | +0.7% | 1.143× → 1.152× | -0.7% |
| MD KNN, large | 1.031× → 1.027× | +0.4% | 1.035× → 1.031× | +0.4% |
| Stencil 2D, small | 1.074× → 1.009× | +6.4% | 2.515× → 2.596× | -3.1% |
| Stencil 3D, small | 0.821× → 0.836× ✓ | -1.8% | 1.135× → 1.162× | -2.3% |
| Merge Sort, stock | 0.829× → 0.832× ✓ | -0.3% | 0.814× → 0.804× ✓ | +1.2% |
| Needleman–Wunsch, stock | 0.792× → 0.785× ✓ | +0.9% | 0.880× → 0.884× ✓ | -0.4% |
| Merge Sort, large | 0.776× → 0.778× ✓ | -0.1% | 0.768× → 0.771× ✓ | -0.5% |
| Stencil 3D, stock | 0.728× → 0.741× ✓ | -1.7% | 0.685× → 0.693× ✓ | -1.2% |
| Needleman–Wunsch, large | 0.704× → 0.703× ✓ | +0.2% | 0.724× → 0.723× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.646× → 11.339× | +2.7% | 15.333× → 14.889× | +3.0% |
| FFT | 9.271× → 9.357× | -0.9% | 9.460× → 9.380× | +0.8% |
| Viterbi | 8.495× → 8.491× | 0.0% | 8.656× → 8.666× | -0.1% |
| FFT Transpose | 6.812× → 6.832× | -0.3% | 6.751× → 6.774× | -0.3% |
| BFS Queue | 3.671× → 3.704× | -0.9% | 3.625× → 3.596× | +0.8% |
| BFS Bulk | 3.057× → 3.026× | +1.0% | 2.699× → 2.729× | -1.1% |
| GEMM Blocked | 2.948× → 2.937× | +0.4% | 2.791× → 2.798× | -0.2% |
| KMP | 2.224× → 2.221× | +0.1% | 2.285× → 2.284× | 0.0% |
| GEMM Cubic | 0.274× → 0.273× ✓ | +0.1% | 0.266× → 0.266× ✓ | -0.3% |

## Compiler evidence

For two-dimensional signed windows, the compiler can now reuse eligible vector loads across three consecutive output rows. Only matching sources and displacements share a value, with the original arithmetic tree for each row. Admission uses the existing vector register budget. If the output also stores packed inputs, the schedule keeps at least one final row out of the larger batches. The previous separation proof then covers all reads. No program, input or Clang source changed.

For 24 main-loop outputs, vector loads fall from 36 to 30. The instruction count falls from 150 to 142 on small inputs and from 168 to 154 on stock and large inputs without hot-loop stack traffic. Counting row and column tails as well, the inferred vector loads for the full interior move from 2,952 to 2,472, 12,096 to 10,272 and 49,056 to 40,800. The multiplication counts are unchanged. The window function grows from 1,144 to 1,328 bytes on small inputs and 888 to 1,372 on stock, and shrinks from 1,268 to 1,136 on large inputs.

Small Stencil 2D complete calls improved from 1.074× to 1.009× (+6.4%, 95% interval +1.8% to +12.7%). The small entry estimate moved from 2.515× to 2.596× (−3.1%, −12.3% to +4.2%). Stock complete moved from 2.092× to 2.104× (−0.6%, −2.9% to +4.0%). Both declines are unresolved. Large input and stock entry gains were also inconclusive. No Stencil 2D size has reached strict parity.

Across the three changed cases, complete calls move from 1.460× to 1.425× (+2.5%) and compiled entry from 2.198× to 2.205× (−0.3%). The 27 other optimization cases used identical binaries. The small complete-call gain was selected before holdout qualification. All nine holdouts used unchanged binaries.

For each input size and timing boundary, the compiled entry and the internal window procedure kept the same addresses across builds. Each sampled procedure matched the code in the corresponding timed binaries. In the new stock window procedure, the main loop accounted for 63.8–65.9% of samples and the input scan accounted for 26.3–28.6%.

Stock SpMV CRS complete calls measured 1.877× → 2.361× (−20.5%) despite byte-identical Mech executables. All six order groups had a slower candidate median. The candidate was faster in 17 of the 48 blocks. The order analysis does not explain the difference. All observations remain in the estimates, and the data cannot attribute the difference to a change in emitted code.

All 384 focused tests passed alongside 10,368 comparisons covering 2,411,136 values across 108 original and decoded fixtures and 972 linked output and failure recovery checks. Cases include aliased inputs, inputs with extreme signed values, a mix of complete and partial groups, and boundaries where the packed cells just fit. All 39 cases matched strict Clang. The primary audit verified 3,744 interleaved triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
