# MachSuite timings for Mech `bf73b5bcb7`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `406cc3d11a` and `bf73b5bcb7` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.188× → 1.203× | -1.2% | 8/30 | 1.247× → 1.248× | 0.0% | 7/30 |
| Frozen holdout | 3.173× → 3.173× | 0.0% | 1/9 | 3.140× → 3.152× | -0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.731× → 2.056× | -15.8% | 1.321× → 1.311× | +0.7% |
| Stencil 2D, stock | 1.988× → 1.976× | +0.6% | 2.431× → 2.341× | +3.8% |
| SpMV ELLPACK, stock | 1.779× → 1.931× | -7.9% | 1.868× → 1.953× | -4.3% |
| MD Grid, small | 1.713× → 1.812× | -5.5% | 1.691× → 1.656× | +2.1% |
| SpMV CRS, small | 1.543× → 1.617× | -4.5% | 1.592× → 1.593× | 0.0% |
| SpMV ELLPACK, small | 1.667× → 1.556× | +7.2% | 1.585× → 1.637× | -3.2% |
| Needleman–Wunsch, small | 1.598× → 1.533× | +4.2% | 1.688× → 1.740× | -3.0% |
| MD Grid, stock | 1.328× → 1.482× | -10.4% | 1.241× → 1.306× | -5.0% |
| Radix Sort, small | 1.474× → 1.469× | +0.3% | 1.459× → 1.469× | -0.7% |
| MD KNN, small | 1.418× → 1.459× | -2.8% | 1.252× → 1.244× | +0.6% |
| MD Grid, large | 1.381× → 1.432× | -3.5% | 1.419× → 1.318× | +7.7% |
| Stencil 3D, large | 1.310× → 1.317× | -0.5% | 1.327× → 1.315× | +0.9% |
| Stencil 2D, large | 1.324× → 1.303× | +1.6% | 1.562× → 1.538× | +1.5% |
| SpMV ELLPACK, large | 1.330× → 1.300× | +2.3% | 1.472× → 1.488× | -1.1% |
| Radix Sort, large | 1.295× → 1.291× | +0.3% | 1.322× → 1.320× | +0.1% |
| Radix Sort, stock | 1.180× → 1.186× | -0.6% | 1.223× → 1.220× | +0.2% |
| SpMV CRS, large | 1.135× → 1.177× | -3.5% | 1.409× → 1.409× | 0.0% |
| Merge Sort, small | 1.175× → 1.163× | +1.0% | 1.109× → 1.086× | +2.2% |
| Backprop, small | 1.100× → 1.100× | -0.1% | 1.085× → 1.086× | 0.0% |
| Backprop, stock | 1.053× → 1.053× | 0.0% | 1.056× → 1.054× | +0.2% |
| Backprop, large | 1.043× → 1.045× | -0.2% | 1.044× → 1.043× | +0.1% |
| Stencil 2D, small | 1.045× → 1.045× | 0.0% | 2.445× → 2.444× | 0.0% |
| MD KNN, stock | 0.916× → 0.911× ✓ | +0.5% | 0.972× → 0.955× ✓ | +1.8% |
| Stencil 3D, small | 0.880× → 0.865× ✓ | +1.7% | 1.154× → 1.141× | +1.1% |
| MD KNN, large | 0.857× → 0.835× ✓ | +2.6% | 0.733× → 0.743× ✓ | -1.3% |
| Merge Sort, stock | 0.824× → 0.828× ✓ | -0.5% | 0.809× → 0.812× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.793× → 0.789× ✓ | +0.6% | 0.880× → 0.884× ✓ | -0.5% |
| Merge Sort, large | 0.779× → 0.779× ✓ | 0.0% | 0.773× → 0.773× ✓ | 0.0% |
| Stencil 3D, stock | 0.747× → 0.748× ✓ | -0.2% | 0.673× → 0.698× ✓ | -3.6% |
| Needleman–Wunsch, large | 0.687× → 0.688× ✓ | -0.2% | 0.797× → 0.796× ✓ | +0.2% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.479× → 9.320× | +1.7% | 9.187× → 9.256× | -0.7% |
| Viterbi | 8.469× → 8.461× | +0.1% | 8.502× → 8.490× | +0.1% |
| AES | 8.164× → 8.271× | -1.3% | 9.787× → 9.754× | +0.3% |
| FFT Transpose | 6.561× → 6.464× | +1.5% | 6.274× → 6.264× | +0.2% |
| BFS Queue | 2.771× → 2.832× | -2.1% | 2.607× → 2.643× | -1.4% |
| GEMM Blocked | 2.429× → 2.425× | +0.2% | 2.303× → 2.315× | -0.5% |
| BFS Bulk | 2.369× → 2.339× | +1.3% | 2.185× → 2.211× | -1.2% |
| KMP | 1.751× → 1.771× | -1.2% | 1.776× → 1.761× | +0.8% |
| GEMM Cubic | 0.272× → 0.272× ✓ | -0.2% | 0.266× → 0.268× ✓ | -0.9% |

## Compiler evidence

ELLPACK checks and gathers the shared prefixes before classifying suffixes. Both paths reuse the exact rounded sums. The revised code reduces the reached loop instructions from 12,892 to 11,114 on small and 27,009 to 23,889 on stock. It preserves every indirect value read, per-row floating-point operation, and output cell.

The small primary complete-call gain is 1.667× to 1.556×, or +7.2% (95% speedup interval +0.8% to +16.6%). The stock primary complete-call loss is 1.779× to 1.931×, or −7.9% (−13.2% to −2.8%). Both alternate placements confirm stock gains at both boundaries. The other 28 optimization executables and all nine frozen holdout executables are byte-identical within the main comparisons.

A separate diagnostic matched the first hot-loop instruction addresses of the two stock objects and verified the linked helper bytes. Compiled entry improved 1.786× to 1.602× (+11.5%, +3.0% to +22.4%). The complete call still lost 1.798× to 1.899× (−5.3%, −18.0% to −1.4%). The official results use the unchanged timing protocol and original object layouts.

Seven of 30 optimization cases and one of nine holdouts satisfy both per-case upper confidence bounds below 1×. All 628 focused tests, 152,712 direct comparisons, 1,356 linked recovery checks and all 39 source and decoded artifact qualifications passed.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

The complete-call stage diagnostic found that the stock entry takes about 91% of measured call time and reclamation takes 6–8%. At the matched hot-loop address, the diagnostic complete call lost 5.1% (95% interval −10.9% to −0.9%). Entry within that call had a −4.7% point estimate (−9.2% to +0.5%) and reclamation lost 22.1% (−33.3% to −0.2%). The matched-root instrumented sum was inconclusive. These separately linked calls use extra timer reads to measure each stage.

## Reached ELLPACK instructions and placement

The checked pair prefix runs before the padding gate. Both routes consume those two rounded prefix sums. An ordered padded pair uses one raw reduction and one SIMD-to-integer transfer. An ordinary pair checks each remaining suffix and publishes the completed results with one 16-byte store. Unordered prefixes and a final odd row use the original accumulator path. The exact reached traces preserve the indirect reads, ordered multiplies and additions, and destination cells.

| ELLPACK size | Padded pairs | Reached loop instructions | First gather index | Output stores | Indirect loads |
| --- | ---: | ---: | ---: | ---: | ---: |
| Small | 107 | 12,892 → 11,114 | 9 → 17 | 247 → 124 | 1,096 |
| Stock | 178 | 27,009 → 23,889 | 9 → 17 | 494 → 247 | 2,426 |

Matched root and helper addresses and helper instruction words were verified. Each alternate placement has its own preselected 48 blocks and exact results.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +7.2% (+0.8% to +16.6%) | -0.0% (-9.3% to +10.6%) | +0.8% (-6.0% to +9.2%) |
| Small | Compiled entry | -3.2% (-14.0% to +3.3%) | -4.7% (-10.3% to +0.0%) | -9.0% (-18.6% to -1.8%) |
| Stock | Complete call | -7.9% (-13.2% to -2.8%) | +9.3% (+0.4% to +15.5%) | +52.6% (+39.0% to +62.7%) |
| Stock | Compiled entry | -4.3% (-15.6% to +5.2%) | +36.6% (+5.5% to +54.9%) | +25.3% (+9.3% to +45.6%) |
