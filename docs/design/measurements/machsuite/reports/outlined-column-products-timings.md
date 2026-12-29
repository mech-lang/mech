# MachSuite timings for Mech `a1917dacaa`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `fcaf78cded` and `a1917dacaa` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.149× → 1.140× | +0.8% | 8/30 | 1.162× → 1.165× | -0.3% | 7/30 |
| Frozen holdout | 3.191× → 3.174× | +0.5% | 1/9 | 3.099× → 3.108× | -0.3% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.759× → 2.725× | +1.2% | 1.656× → 1.562× | +6.0% |
| Stencil 2D, stock | 1.951× → 1.963× | -0.6% | 2.328× → 2.393× | -2.7% |
| SpMV CRS, small | 1.546× → 1.713× | -9.7% | 1.593× → 1.629× | -2.2% |
| SpMV ELLPACK, small | 1.729× → 1.700× | +1.7% | 1.655× → 1.810× | -8.6% |
| SpMV CRS, stock | 1.951× → 1.685× | +15.8% | 1.240× → 1.250× | -0.8% |
| MD Grid, small | 1.564× → 1.542× | +1.4% | 1.440× → 1.409× | +2.2% |
| MD KNN, small | 1.472× → 1.479× | -0.5% | 1.256× → 1.225× | +2.5% |
| Radix Sort, small | 1.483× → 1.455× | +2.0% | 1.440× → 1.438× | +0.1% |
| Stencil 3D, large | 1.350× → 1.343× | +0.5% | 1.314× → 1.309× | +0.3% |
| Stencil 2D, large | 1.315× → 1.305× | +0.8% | 1.527× → 1.512× | +1.0% |
| SpMV ELLPACK, large | 1.271× → 1.298× | -2.1% | 1.476× → 1.411× | +4.6% |
| Needleman–Wunsch, small | 1.340× → 1.290× | +3.8% | 1.358× → 1.370× | -0.9% |
| Radix Sort, large | 1.274× → 1.288× | -1.1% | 1.325× → 1.323× | +0.2% |
| MD Grid, stock | 1.263× → 1.235× | +2.3% | 1.135× → 1.223× | -7.2% |
| Radix Sort, stock | 1.179× → 1.176× | +0.3% | 1.227× → 1.232× | -0.4% |
| Merge Sort, small | 1.179× → 1.161× | +1.5% | 1.072× → 1.066× | +0.6% |
| MD Grid, large | 1.092× → 1.099× | -0.6% | 1.086× → 1.087× | -0.1% |
| SpMV CRS, large | 1.042× → 1.046× | -0.4% | 1.399× → 1.454× | -3.8% |
| Backprop, small | 1.057× → 1.041× | +1.5% | 1.049× → 1.038× | +1.0% |
| Stencil 2D, small | 1.046× → 1.019× | +2.7% | 2.223× → 2.306× | -3.6% |
| Backprop, stock | 1.025× → 1.016× | +0.9% | 1.022× → 1.015× | +0.7% |
| Backprop, large | 1.022× → 1.013× | +0.9% | 1.017× → 1.012× | +0.5% |
| MD KNN, stock | 0.920× → 0.899× ✓ | +2.4% | 0.940× → 0.932× ✓ | +0.9% |
| Stencil 3D, small | 0.874× → 0.859× ✓ | +1.7% | 1.158× → 1.132× | +2.3% |
| MD KNN, large | 0.822× → 0.833× ✓ | -1.3% | 0.722× → 0.718× ✓ | +0.6% |
| Merge Sort, stock | 0.830× → 0.830× ✓ | 0.0% | 0.831× → 0.825× ✓ | +0.7% |
| Merge Sort, large | 0.783× → 0.780× ✓ | +0.4% | 0.772× → 0.774× ✓ | -0.2% |
| Stencil 3D, stock | 0.738× → 0.732× ✓ | +0.9% | 0.680× → 0.677× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.540× → 0.539× ✓ | +0.1% | 0.600× → 0.601× ✓ | -0.1% |
| Needleman–Wunsch, large | 0.442× → 0.441× ✓ | +0.3% | 0.454× → 0.457× ✓ | -0.8% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.314× → 9.318× | 0.0% | 9.188× → 9.191× | 0.0% |
| Viterbi | 8.612× → 8.609× | 0.0% | 8.464× → 8.432× | +0.4% |
| AES | 7.901× → 7.954× | -0.7% | 8.664× → 8.664× | 0.0% |
| FFT Transpose | 6.762× → 6.707× | +0.8% | 6.675× → 6.610× | +1.0% |
| BFS Queue | 2.958× → 2.788× | +6.1% | 2.630× → 2.687× | -2.1% |
| BFS Bulk | 2.422× → 2.500× | -3.1% | 2.197× → 2.215× | -0.8% |
| GEMM Blocked | 2.391× → 2.380× | +0.5% | 2.238× → 2.257× | -0.8% |
| KMP | 1.722× → 1.716× | +0.3% | 1.727× → 1.730× | -0.2% |
| GEMM Cubic | 0.271× → 0.269× ✓ | +1.0% | 0.263× → 0.262× ✓ | +0.1% |

## Compiler evidence

Four source-derived full-band column products now call one 252-byte Cranelift body with a 16-byte frame and no steady-loop spill traffic. The original admission, result allocation and checked publication remain in the caller. The main root shrinks by 2,820 bytes and retains its own measured frame.

Selection used only the 30 optimization cases. All other 27 optimization workers and all nine frozen holdouts are byte-identical across the comparison. The stock complete-call gain confirms at 0x2e80 and the large compiled-entry gain confirms at both alternate placements.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Backprop proof and placement evidence

Compared `fcaf78cded` and `a1917dacaa` with strict Clang 23.1.4 C on Apple M3.

Selected and qualified the outlined leaf after the verified primary and alternate gains. The exact timed root calls, the leaf instructions and the reference C workers were audited at each placement. The nine holdouts were first measured after selection and qualified with byte-identical workers.

Both boundaries use 48 interleaved blocks per case. Reference outputs, all 30 original and decoded artifacts, 630 focused tests, 114 checked replays and 114 publication checks passed. Collecting the fixed-address samples separately keeps them out of the primary confidence intervals.

The caller admits the views and allocates the private result before the selected column product calls a shared internal Cranelift leaf. The leaf carries input and output cursors, uses the existing ordered four-row dots and stores the two result packs together. Its register allocation is independent of the main compiled function.

| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.057× → 1.041× | +1.5% (+0.1% to +3.3%) | 1.053301× |
| small | Compiled entry | 1.049× → 1.038× | +1.0% (-0.2% to +2.6%) | 1.047628× |
| stock | Complete call | 1.025× → 1.016× | +0.9% (+0.4% to +1.2%) | 1.020094× |
| stock | Compiled entry | 1.022× → 1.015× | +0.7% (+0.4% to +1.1%) | 1.018022× |
| large | Complete call | 1.022× → 1.013× | +0.9% (+0.6% to +1.2%) | 1.014963× |
| large | Compiled entry | 1.017× → 1.012× | +0.5% (+0.2% to +0.9%) | 1.013120× |

## Separate entry-placement checks

| Size | Boundary | Offset | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | --- | ---: | ---: | ---: |
| small | Complete call | 0x2e00 | 1.020× → 1.035× | -1.4% (-2.4% to +1.7%) | 1.038941× |
| small | Complete call | 0x2e80 | 1.031× → 1.014× | +1.7% (-2.0% to +3.5%) | 1.040271× |
| small | Compiled entry | 0x2e00 | 1.012× → 0.996× | +1.6% (-0.8% to +4.3%) | 1.024561× |
| small | Compiled entry | 0x2e80 | 1.032× → 0.999× | +3.2% (-0.1% to +5.0%) | 1.022478× |
| stock | Complete call | 0x2e00 | 1.009× → 1.008× | +0.2% (-0.6% to +1.4%) | 1.011209× |
| stock | Complete call | 0x2e80 | 1.017× → 0.993× | +2.4% (+0.6% to +2.8%) | 1.000379× |
| stock | Compiled entry | 0x2e00 | 1.005× → 0.995× | +0.9% (-0.4% to +2.3%) | 1.007561× |
| stock | Compiled entry | 0x2e80 | 1.004× → 1.002× | +0.2% (-0.8% to +1.7%) | 1.011241× |
| large | Complete call | 0x2e00 | 1.011× → 1.006× | +0.5% (0.0% to +1.0%) | 1.012193× |
| large | Complete call | 0x2e80 | 1.007× → 1.005× | +0.3% (-0.4% to +1.0%) | 1.010326× |
| large | Compiled entry | 0x2e00 | 1.011× → 1.000× | +1.1% (+0.5% to +1.6%) | 1.005347× |
| large | Compiled entry | 0x2e80 | 1.009× → 1.003× | +0.5% (0.0% to +1.0%) | 1.009467× |

## Warm entry profiles

The profilers run the exact measured loop instructions at the primary entry addresses. Shares describe sampled instruction locations and cannot isolate instruction latency.

| Size | Sampling period (µs) | Dot-loop share | Backedge samples | Column leaf share |
| --- | ---: | ---: | ---: | ---: |
| stock | 173 | 13.88% → 13.70% | 19 → 36 | 14.31% |
| stock | 277 | 15.56% → 15.07% | 10 → 28 | 15.61% |
| large | 173 | 13.91% → 13.36% | 21 → 42 | 14.00% |
| large | 277 | 14.40% → 14.15% | 16 → 39 | 14.75% |
