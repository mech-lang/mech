# MachSuite timings for Mech `ce6b15b845`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `5c8b5ad9bf` and `ce6b15b845` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.162× → 1.148× | +1.3% | 8/30 | 1.167× → 1.158× | +0.8% | 7/30 |
| Frozen holdout | 3.189× → 3.189× | 0.0% | 1/9 | 3.188× → 3.152× | +1.1% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.602× → 2.152× | +20.9% | 1.539× → 1.549× | -0.6% |
| Stencil 2D, stock | 2.045× → 2.083× | -1.8% | 2.403× → 2.420× | -0.7% |
| SpMV CRS, stock | 2.008× → 2.057× | -2.4% | 1.243× → 1.243× | 0.0% |
| SpMV ELLPACK, small | 1.715× → 1.686× | +1.7% | 1.673× → 1.725× | -3.0% |
| SpMV CRS, small | 1.603× → 1.667× | -3.8% | 1.607× → 1.589× | +1.1% |
| MD Grid, small | 1.727× → 1.604× | +7.7% | 1.376× → 1.390× | -1.0% |
| Radix Sort, small | 1.462× → 1.471× | -0.6% | 1.447× → 1.425× | +1.6% |
| MD KNN, small | 1.404× → 1.404× | 0.0% | 1.197× → 1.227× | -2.5% |
| Stencil 3D, large | 1.338× → 1.351× | -0.9% | 1.284× → 1.301× | -1.3% |
| Needleman–Wunsch, small | 1.268× → 1.339× | -5.3% | 1.338× → 1.344× | -0.5% |
| SpMV ELLPACK, large | 1.297× → 1.330× | -2.4% | 1.411× → 1.417× | -0.4% |
| Stencil 2D, large | 1.306× → 1.311× | -0.4% | 1.541× → 1.510× | +2.1% |
| Radix Sort, large | 1.291× → 1.301× | -0.7% | 1.321× → 1.327× | -0.4% |
| MD Grid, stock | 1.359× → 1.276× | +6.5% | 1.378× → 1.245× | +10.6% |
| Radix Sort, stock | 1.179× → 1.165× | +1.3% | 1.220× → 1.205× | +1.2% |
| Merge Sort, small | 1.156× → 1.138× | +1.6% | 1.073× → 1.082× | -0.8% |
| SpMV CRS, large | 1.152× → 1.128× | +2.2% | 1.417× → 1.375× | +3.0% |
| Stencil 2D, small | 1.038× → 1.057× | -1.8% | 2.105× → 2.105× | 0.0% |
| Backprop, small | 1.053× → 1.054× | 0.0% | 1.059× → 1.056× | +0.3% |
| MD Grid, large | 1.241× → 1.040× | +19.3% | 1.225× → 1.081× | +13.3% |
| Backprop, stock | 1.030× → 1.031× | -0.1% | 1.029× → 1.029× | 0.0% |
| Backprop, large | 1.028× → 1.027× | +0.1% | 1.024× → 1.025× | -0.1% |
| MD KNN, stock | 0.917× → 0.916× ✓ | 0.0% | 0.945× → 0.942× ✓ | +0.3% |
| Stencil 3D, small | 0.880× → 0.880× ✓ | 0.0% | 1.173× → 1.173× | 0.0% |
| Merge Sort, stock | 0.837× → 0.835× ✓ | +0.1% | 0.811× → 0.814× ✓ | -0.4% |
| MD KNN, large | 0.837× → 0.820× ✓ | +2.0% | 0.731× → 0.721× ✓ | +1.5% |
| Merge Sort, large | 0.778× → 0.778× ✓ | 0.0% | 0.773× → 0.774× ✓ | -0.1% |
| Stencil 3D, stock | 0.724× → 0.731× ✓ | -1.1% | 0.687× → 0.682× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.542× → 0.542× ✓ | -0.1% | 0.607× → 0.607× ✓ | -0.1% |
| Needleman–Wunsch, large | 0.445× → 0.445× ✓ | +0.2% | 0.454× → 0.446× ✓ | +1.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.489× → 9.326× | +1.7% | 9.052× → 9.101× | -0.5% |
| AES | 8.812× → 8.891× | -0.9% | 10.267× → 10.067× | +2.0% |
| Viterbi | 8.174× → 8.186× | -0.1% | 8.237× → 8.175× | +0.8% |
| FFT Transpose | 6.533× → 6.530× | 0.0% | 6.392× → 6.500× | -1.7% |
| BFS Queue | 2.844× → 2.909× | -2.2% | 2.722× → 2.666× | +2.1% |
| GEMM Blocked | 2.431× → 2.416× | +0.6% | 2.309× → 2.301× | +0.3% |
| BFS Bulk | 2.471× → 2.403× | +2.8% | 2.360× → 2.184× | +8.0% |
| KMP | 1.620× → 1.629× | -0.5% | 1.743× → 1.739× | +0.2% |
| GEMM Cubic | 0.276× → 0.280× ✓ | -1.5% | 0.269× → 0.271× ✓ | -0.8% |

## Compiler evidence

The compiler uses the same initialized neighbor range sequence for two adjacent origins. Each SIMD lane retains its own accumulation order. An invocation-local memo reuses the second result only for the same borrowed inputs, clipped range key, origin and raw seed bits. A schedule rebuild clears the memo. Mixed comparisons execute the exact scalar guard for each lane and reuse the same loaded cells.

The main emitted group reads 24 bytes of coordinates for two interactions, down from 48, with 34 instructions in place of 35. Neither main loop spills to the stack. The candidate mixed path issues no additional loads. The admitted fixture geometry pairs 78, 222 and 692 origins. Modeled removal is 5,076, 20,511 and 75,012 coordinate words across the three sizes. The model excludes staging, stack and publication.

Large MD Grid improves at both boundaries in the primary comparison and at both alternate offsets. Primary complete call gains 19.3% (+12.1% to +25.2%) and entry gains 13.3% (+10.5% to +17.2%). Stock entry gains 10.6% (+2.4% to +13.4%) and gains 16.3% at 0x2e80. Small complete gains 14.4% at 0x2e00 and small entry gains 19.2% at 0x2e80. The remaining changed comparisons are inconclusive. All 27 other optimization binaries and all nine holdout binaries are identical between arms.

All 628 focused tests, 64 direct cache and scalar-reference checks, 222 linked replays and 39 original and decoded C-output qualifications pass. The direct checks include changed seed bits, changed clipped keys, out-of-order origins, signed zero and nonfinite coordinates. Selection was frozen before opening the holdout.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Native instructions

| Case | Paired origins | Continuing instructions | Issued bytes per two interactions | Modeled removed coordinate loads |
| --- | ---: | ---: | ---: | ---: |
| md-grid/large | 692 | 35 → 34 | 48 → 24 | 75,012 |
| md-grid/small | 78 | 35 → 34 | 48 → 24 | 5,076 |
| md-grid/stock | 222 | 35 → 34 | 48 → 24 | 20,511 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | +7.7% (-3.3% to +15.9%) | +14.4% (+1.7% to +24.2%) | +1.7% (-11.4% to +14.3%) |
| md-grid/small | Compiled entry | -1.0% (-10.6% to +15.2%) | +7.9% (-10.3% to +21.6%) | +19.2% (+0.2% to +34.3%) |
| md-grid/stock | Complete call | +6.5% (-9.0% to +12.1%) | +11.3% (-1.0% to +18.2%) | +1.0% (-3.9% to +17.8%) |
| md-grid/stock | Compiled entry | +10.6% (+2.4% to +13.4%) | +12.7% (-1.1% to +21.2%) | +16.3% (+1.0% to +31.7%) |
| md-grid/large | Complete call | +19.3% (+12.1% to +25.2%) | +12.8% (+10.5% to +15.7%) | +11.8% (+10.7% to +13.6%) |
| md-grid/large | Compiled entry | +13.3% (+10.5% to +17.2%) | +13.2% (+12.2% to +15.9%) | +15.9% (+12.9% to +19.5%) |
