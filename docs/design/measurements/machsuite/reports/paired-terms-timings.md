# MachSuite timings for Mech `ceaae4b4a4`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `4b2568542d` and `ceaae4b4a4` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.464× → 1.451× | +0.9% | 3/30 | 1.547× → 1.528× | +1.2% | 3/30 |
| Frozen holdout | 3.655× → 3.663× | -0.2% | 1/9 | 3.720× → 3.707× | +0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.298× → 2.298× | 0.0% | 2.750× → 2.775× | -0.9% |
| MD Grid, small | 2.139× → 2.158× | -0.9% | 2.069× → 2.058× | +0.5% |
| Radix Sort, small | 2.005× → 2.003× | +0.1% | 2.042× → 2.027× | +0.8% |
| Merge Sort, small | 1.988× → 2.000× | -0.6% | 1.917× → 1.911× | +0.3% |
| SpMV CRS, stock | 1.731× → 1.857× | -6.8% | 1.404× → 1.413× | -0.7% |
| Radix Sort, large | 1.839× → 1.834× | +0.3% | 1.863× → 1.861× | +0.1% |
| MD Grid, stock | 1.759× → 1.827× | -3.7% | 1.746× → 1.672× | +4.4% |
| Radix Sort, stock | 1.718× → 1.715× | +0.2% | 1.762× → 1.768× | -0.3% |
| SpMV CRS, small | 1.610× → 1.673× | -3.8% | 1.574× → 1.481× | +6.3% |
| Backprop, small | 1.656× → 1.654× | +0.2% | 1.648× → 1.654× | -0.3% |
| Backprop, stock | 1.637× → 1.639× | -0.1% | 1.644× → 1.644× | 0.0% |
| Backprop, large | 1.635× → 1.633× | +0.2% | 1.636× → 1.632× | +0.3% |
| SpMV ELLPACK, small | 1.686× → 1.600× | +5.3% | 1.500× → 1.500× | 0.0% |
| MD Grid, large | 1.666× → 1.600× | +4.1% | 1.547× → 1.552× | -0.4% |
| Merge Sort, stock | 1.592× → 1.594× | -0.1% | 1.593× → 1.589× | +0.3% |
| MD KNN, small | 1.873× → 1.591× | +17.7% | 1.717× → 1.481× | +16.0% |
| SpMV ELLPACK, stock | 1.573× → 1.557× | +1.0% | 1.918× → 2.011× | -4.6% |
| SpMV ELLPACK, large | 1.554× → 1.533× | +1.4% | 1.483× → 1.465× | +1.2% |
| Merge Sort, large | 1.503× → 1.504× | -0.1% | 1.498× → 1.498× | 0.0% |
| Stencil 2D, large | 1.405× → 1.400× | +0.4% | 1.631× → 1.614× | +1.1% |
| Needleman–Wunsch, small | 1.380× → 1.396× | -1.2% | 1.735× → 1.717× | +1.1% |
| SpMV CRS, large | 1.220× → 1.356× | -10.1% | 1.520× → 1.568× | -3.0% |
| Stencil 3D, large | 1.302× → 1.282× | +1.5% | 1.308× → 1.317× | -0.7% |
| MD KNN, stock | 1.373× → 1.211× | +13.4% | 1.497× → 1.303× | +14.9% |
| MD KNN, large | 1.356× → 1.163× | +16.6% | 1.313× → 1.167× | +12.5% |
| Stencil 2D, small | 1.102× → 1.056× | +4.4% | 2.417× → 2.556× | -5.5% |
| Stencil 3D, small | 0.886× → 0.955× | -7.2% | 1.184× → 1.236× | -4.3% |
| Needleman–Wunsch, stock | 0.800× → 0.795× ✓ | +0.6% | 0.889× → 0.890× ✓ | -0.1% |
| Stencil 3D, stock | 0.725× → 0.723× ✓ | +0.2% | 0.689× → 0.682× ✓ | +1.0% |
| Needleman–Wunsch, large | 0.694× → 0.695× ✓ | -0.2% | 0.734× → 0.737× ✓ | -0.3% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 10.720× → 10.756× | -0.3% | 15.279× → 15.223× | +0.4% |
| FFT | 9.354× → 9.320× | +0.4% | 9.201× → 9.286× | -0.9% |
| Viterbi | 8.387× → 8.405× | -0.2% | 8.413× → 8.419× | -0.1% |
| FFT Transpose | 6.753× → 6.757× | 0.0% | 6.708× → 6.648× | +0.9% |
| BFS Queue | 3.845× → 3.812× | +0.9% | 3.758× → 3.697× | +1.6% |
| BFS Bulk | 3.079× → 3.106× | -0.9% | 2.717× → 2.700× | +0.6% |
| GEMM Blocked | 2.910× → 2.915× | -0.2% | 2.806× → 2.785× | +0.7% |
| KMP | 2.231× → 2.224× | +0.3% | 2.240× → 2.240× | 0.0% |
| GEMM Cubic | 0.266× → 0.271× ✓ | -1.8% | 0.268× → 0.269× ✓ | -0.2% |

## Compiler evidence

The shared indexed-fold compiler proves that each carried sum or difference consumes its previous value and an independent expression. Two successive contributions share packed F64 arithmetic on little-endian AArch64. The scalar additions or subtractions still run in source order. Odd lengths retain the scalar path. Both keys are checked before a dependent load. A refused pair restores ordinary checked execution with the untouched cursor and sums.

On all three MD KNN sizes, two neighbors now take 48 instructions instead of 60. Strict Clang C uses 56. Each pair still executes six ordered scalar additions, with no fused multiply-add or stack references in the loop. The inner loop accounted for 73.3–74.8% of parent samples and 67.5–69.2% after the change. Each sampled inner loop matched the instructions of the timed executables. The root grew by 216–232 bytes, and stack frames stayed at 624 bytes.

The three affected complete-call ratios together moved from 1.516× to 1.309× (+15.9%). Compiled entries moved from 1.500× to 1.311× (+14.5%). All six paired 95% speedup intervals exclude zero. The stock entry gain of 14.9% is larger than the earlier 3.7% loss. Small Stencil 3D complete moved from 0.886× to 0.955× with an upper bound of 1.007×. Its binary was unchanged, as were the other 26 unaffected optimization cases and all nine holdouts. Small Stencil 2D entry also measured a 5.5% loss on identical code. The original ELLPACK placement sensitivity remains open.

All 39 original and decoded outputs passed. The build passed 375 focused compiler tests, 6,400 synthetic outcomes and 336 linked MD KNN cases covering short and invalid streams, repeated indices, coincident data, allocation denial and recovery. Preflight and qualified object fingerprints matched at all 30 optimization inputs. Results were frozen before holdout qualification and timing. The audit verified 3,744 matched triplets and independently reconstructed their medians.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
