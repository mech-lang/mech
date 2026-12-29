# MachSuite timings for Mech `fcaf78cded`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `ce6b15b845` and `fcaf78cded` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.133× → 1.152× | -1.6% | 8/30 | 1.168× → 1.174× | -0.5% | 7/30 |
| Frozen holdout | 3.147× → 3.144× | +0.1% | 1/9 | 3.127× → 3.112× | +0.5% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.406× → 2.690× | -10.6% | 1.602× → 1.683× | -4.9% |
| Stencil 2D, stock | 1.915× → 1.909× | +0.3% | 2.394× → 2.393× | 0.0% |
| SpMV CRS, stock | 1.821× → 1.758× | +3.6% | 1.291× → 1.282× | +0.7% |
| SpMV ELLPACK, small | 1.660× → 1.717× | -3.3% | 1.673× → 1.794× | -6.8% |
| MD Grid, small | 1.585× → 1.626× | -2.6% | 1.389× → 1.389× | 0.0% |
| SpMV CRS, small | 1.588× → 1.617× | -1.8% | 1.592× → 1.537× | +3.6% |
| Radix Sort, small | 1.465× → 1.472× | -0.5% | 1.451× → 1.446× | +0.4% |
| MD KNN, small | 1.417× → 1.451× | -2.4% | 1.246× → 1.246× | 0.0% |
| Stencil 2D, large | 1.308× → 1.322× | -1.0% | 1.514× → 1.510× | +0.3% |
| SpMV ELLPACK, large | 1.259× → 1.306× | -3.6% | 1.430× → 1.471× | -2.8% |
| Radix Sort, large | 1.293× → 1.301× | -0.7% | 1.319× → 1.322× | -0.2% |
| Stencil 3D, large | 1.309× → 1.292× | +1.3% | 1.300× → 1.322× | -1.7% |
| MD Grid, stock | 1.110× → 1.272× | -12.7% | 1.253× → 1.258× | -0.4% |
| Needleman–Wunsch, small | 1.223× → 1.255× | -2.6% | 1.354× → 1.360× | -0.5% |
| Merge Sort, small | 1.161× → 1.185× | -2.0% | 1.065× → 1.077× | -1.1% |
| Radix Sort, stock | 1.184× → 1.183× | +0.1% | 1.231× → 1.227× | +0.3% |
| SpMV CRS, large | 1.127× → 1.175× | -4.0% | 1.473× → 1.574× | -6.4% |
| Stencil 2D, small | 1.094× → 1.113× | -1.7% | 2.185× → 2.132× | +2.5% |
| MD Grid, large | 1.106× → 1.100× | +0.6% | 1.080× → 1.086× | -0.5% |
| Backprop, small | 1.072× → 1.067× | +0.5% | 1.064× → 1.057× | +0.7% |
| Backprop, stock | 1.033× → 1.026× | +0.6% | 1.031× → 1.022× | +0.9% |
| Backprop, large | 1.028× → 1.021× | +0.6% | 1.026× → 1.018× | +0.8% |
| Stencil 3D, small | 0.851× → 0.895× ✓ | -5.0% | 1.229× → 1.203× | +2.2% |
| MD KNN, stock | 0.905× → 0.888× ✓ | +1.9% | 0.940× → 0.966× ✓ | -2.6% |
| MD KNN, large | 0.830× → 0.839× ✓ | -1.0% | 0.737× → 0.736× ✓ | +0.1% |
| Merge Sort, stock | 0.825× → 0.831× ✓ | -0.8% | 0.812× → 0.812× ✓ | -0.1% |
| Merge Sort, large | 0.779× → 0.780× ✓ | -0.1% | 0.775× → 0.773× ✓ | +0.3% |
| Stencil 3D, stock | 0.750× → 0.754× ✓ | -0.6% | 0.692× → 0.677× ✓ | +2.2% |
| Needleman–Wunsch, stock | 0.542× → 0.534× ✓ | +1.4% | 0.588× → 0.592× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.437× → 0.435× ✓ | +0.3% | 0.452× → 0.456× ✓ | -1.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.280× → 9.319× | -0.4% | 9.253× → 9.284× | -0.3% |
| AES | 8.283× → 8.534× | -2.9% | 9.934× → 9.934× | 0.0% |
| Viterbi | 8.511× → 8.503× | +0.1% | 8.530× → 8.512× | +0.2% |
| FFT Transpose | 6.438× → 6.448× | -0.2% | 6.258× → 6.220× | +0.6% |
| BFS Queue | 2.778× → 2.718× | +2.2% | 2.630× → 2.587× | +1.7% |
| GEMM Blocked | 2.410× → 2.379× | +1.3% | 2.257× → 2.239× | +0.8% |
| BFS Bulk | 2.387× → 2.374× | +0.6% | 2.189× → 2.189× | 0.0% |
| KMP | 1.696× → 1.702× | -0.3% | 1.698× → 1.712× | -0.8% |
| GEMM Cubic | 0.265× → 0.263× ✓ | +0.6% | 0.264× → 0.258× ✓ | +2.3% |

## Compiler evidence

The indexed F64 multiply consumes one shared right lane per term. The input shuffles are independent of that shared load. All five loop layouts, code sizes and stack sizes match the previous compiler. The per-row additions retain their original order.

Large Backprop gains at both boundaries in all three matched code placements. Stock compiled entry confirms at both alternate offsets. The 27 other optimization workers and all nine holdouts are byte-identical across arms.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Backprop proof and placement evidence

Compared `ce6b15b845` and `fcaf78cded` with strict Clang 23.1.4 C on Apple M3.

Selected for the confirmed local Backprop gains before evaluating the frozen holdout. The updated test verifies that both indexed lanes come from one physical load. All nine holdout workers are byte-identical across the measured compilers.

Both boundaries use 48 interleaved blocks per case. Reference outputs, all 30 original and decoded artifacts, 629 focused tests, 114 checked replays and 114 publication checks passed. Collecting the fixed-address samples separately keeps them out of the primary confidence intervals.

The optimizer emits four input shuffles followed by four indexed multiplications. The five changed loops keep 21 instructions and share one right-hand load across four rows. Each row accumulates the two products in source order. Root code and stack sizes are unchanged.

| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.072× → 1.067× | +0.5% (-0.6% to +1.6%) | 1.072505× |
| small | Compiled entry | 1.064× → 1.057× | +0.7% (-0.7% to +1.8%) | 1.068136× |
| stock | Complete call | 1.033× → 1.026× | +0.6% (+0.3% to +0.8%) | 1.028742× |
| stock | Compiled entry | 1.031× → 1.022× | +0.9% (+0.5% to +1.0%) | 1.024208× |
| large | Complete call | 1.028× → 1.021× | +0.6% (+0.4% to +0.8%) | 1.022797× |
| large | Compiled entry | 1.026× → 1.018× | +0.8% (+0.5% to +0.9%) | 1.018995× |

## Separate entry-placement checks

| Size | Boundary | Offset | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | --- | ---: | ---: | ---: |
| small | Complete call | 0x2e00 | 1.058× → 1.054× | +0.4% (-0.5% to +1.6%) | 1.062200× |
| small | Complete call | 0x2e80 | 1.056× → 1.054× | +0.1% (-1.3% to +1.3%) | 1.063379× |
| small | Compiled entry | 0x2e00 | 1.056× → 1.038× | +1.8% (+0.9% to +2.9%) | 1.044067× |
| small | Compiled entry | 0x2e80 | 1.053× → 1.044× | +0.8% (-0.8% to +2.2%) | 1.058897× |
| stock | Complete call | 0x2e00 | 1.025× → 1.019× | +0.6% (-0.3% to +2.1%) | 1.021809× |
| stock | Complete call | 0x2e80 | 1.028× → 1.019× | +0.8% (-1.0% to +1.1%) | 1.022121× |
| stock | Compiled entry | 0x2e00 | 1.024× → 1.016× | +0.8% (+0.3% to +1.0%) | 1.017985× |
| stock | Compiled entry | 0x2e80 | 1.027× → 1.016× | +1.1% (+0.4% to +1.6%) | 1.018990× |
| large | Complete call | 0x2e00 | 1.021× → 1.015× | +0.6% (+0.3% to +1.2%) | 1.017066× |
| large | Complete call | 0x2e80 | 1.022× → 1.015× | +0.7% (+0.4% to +1.3%) | 1.016698× |
| large | Compiled entry | 0x2e00 | 1.021× → 1.018× | +0.3% (+0.2% to +0.5%) | 1.019010× |
| large | Compiled entry | 0x2e80 | 1.020× → 1.014× | +0.5% (+0.2% to +0.9%) | 1.016793× |
