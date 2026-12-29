# MachSuite timings for Mech `f8362e0753`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `840011beba` and `f8362e0753` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.278× → 1.268× | +0.8% | 7/30 | 1.329× → 1.318× | +0.8% | 6/30 |
| Frozen holdout | 3.705× → 3.702× | +0.1% | 1/9 | 3.728× → 3.712× | +0.4% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.167× → 2.122× | +2.1% | 2.546× → 2.471× | +3.0% |
| SpMV ELLPACK, stock | 1.625× → 2.080× | -21.9% | 2.929× → 1.879× | +55.9% |
| MD Grid, small | 2.105× → 1.898× | +10.9% | 1.841× → 1.865× | -1.3% |
| SpMV CRS, stock | 1.993× → 1.883× | +5.8% | 1.352× → 1.429× | -5.3% |
| SpMV CRS, small | 1.798× → 1.688× | +6.5% | 1.564× → 1.455× | +7.5% |
| SpMV ELLPACK, small | 1.648× → 1.661× | -0.8% | 1.684× → 1.632× | +3.2% |
| MD Grid, stock | 1.651× → 1.630× | +1.3% | 1.539× → 1.520× | +1.3% |
| Needleman–Wunsch, small | 1.554× → 1.593× | -2.5% | 1.793× → 1.796× | -0.2% |
| MD KNN, small | 1.528× → 1.570× | -2.7% | 1.364× → 1.356× | +0.5% |
| MD Grid, large | 1.514× → 1.519× | -0.3% | 1.507× → 1.507× | 0.0% |
| Radix Sort, small | 1.492× → 1.493× | -0.1% | 1.488× → 1.465× | +1.6% |
| Backprop, small | 1.454× → 1.452× | +0.1% | 1.446× → 1.449× | -0.2% |
| Backprop, stock | 1.420× → 1.420× | 0.0% | 1.418× → 1.417× | +0.1% |
| Backprop, large | 1.410× → 1.412× | -0.2% | 1.410× → 1.411× | 0.0% |
| Stencil 2D, large | 1.363× → 1.351× | +0.9% | 1.553× → 1.543× | +0.7% |
| Stencil 3D, large | 1.274× → 1.288× | -1.1% | 1.301× → 1.307× | -0.5% |
| SpMV ELLPACK, large | 1.344× → 1.285× | +4.6% | 1.118× → 1.411× | -20.8% |
| Radix Sort, large | 1.308× → 1.283× | +1.9% | 1.323× → 1.325× | -0.1% |
| Radix Sort, stock | 1.185× → 1.186× | -0.1% | 1.215× → 1.219× | -0.3% |
| Merge Sort, small | 1.175× → 1.172× | +0.2% | 1.083× → 1.092× | -0.8% |
| SpMV CRS, large | 1.481× → 1.166× | +27.0% | 1.358× → 1.399× | -2.9% |
| MD KNN, stock | 1.069× → 1.059× | +0.9% | 1.059× → 1.076× | -1.6% |
| Stencil 2D, small | 0.991× → 1.009× | -1.8% | 2.264× → 2.211× | +2.4% |
| MD KNN, large | 0.924× → 0.940× ✓ | -1.7% | 0.907× → 0.916× ✓ | -1.0% |
| Stencil 3D, small | 0.881× → 0.866× ✓ | +1.7% | 1.187× → 1.200× | -1.1% |
| Merge Sort, stock | 0.836× → 0.835× ✓ | +0.1% | 0.816× → 0.814× ✓ | +0.2% |
| Needleman–Wunsch, stock | 0.802× → 0.800× ✓ | +0.3% | 0.905× → 0.896× ✓ | +1.0% |
| Merge Sort, large | 0.779× → 0.780× ✓ | -0.1% | 0.773× → 0.772× ✓ | +0.1% |
| Stencil 3D, stock | 0.711× → 0.721× ✓ | -1.3% | 0.674× → 0.689× ✓ | -2.2% |
| Needleman–Wunsch, large | 0.691× → 0.689× ✓ | +0.3% | 0.797× → 0.797× ✓ | -0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.839× → 11.993× | -1.3% | 15.777× → 16.056× | -1.7% |
| FFT | 9.428× → 9.424× | 0.0% | 9.310× → 9.293× | +0.2% |
| Viterbi | 8.134× → 8.146× | -0.2% | 8.163× → 8.160× | 0.0% |
| FFT Transpose | 6.486× → 6.454× | +0.5% | 6.456× → 6.345× | +1.7% |
| BFS Queue | 3.776× → 3.757× | +0.5% | 3.546× → 3.482× | +1.9% |
| BFS Bulk | 3.127× → 3.075× | +1.7% | 2.803× → 2.768× | +1.3% |
| GEMM Blocked | 3.018× → 3.022× | -0.2% | 2.876× → 2.874× | +0.1% |
| KMP | 2.300× → 2.301× | 0.0% | 2.324× → 2.324× | 0.0% |
| GEMM Cubic | 0.272× → 0.274× ✓ | -0.4% | 0.271× → 0.269× ✓ | +0.5% |

## Compiler evidence

The fixed-width ordered gather now tests the raw bits of all weight and key records after the first four terms when at least one more full group remains. The test covers only initialized records. A completely zero-filled suffix with an ordered carry and product needs one signed-zero addition. Other suffixes keep all original checks, products and ordered additions. This applies to different row widths and requires no program or host changes.

The branch trace reconstructed from the verified object and real inputs selects 229 of 247 small rows, 419 of 494 stock rows and 838 of 988 large rows. Stock indirect loads fall from 4,940 to 2,426 and products from 4,940 to 2,845. Across small, stock and large the number of reached row-body instructions decreases 20.3%, 16.8% and 16.8%. The helper gains 120 bytes, and every unpadded row pays for the extra test. No materialization or input conversion was moved outside the timer.

Kept the stock ELLPACK entry gain 2.929× → 1.879× C (+55.9%, paired 95% interval +41.2% to +71.5%). The two supported losses were stock complete calls 1.625× → 2.080× (−21.9%, −26.9% to −13.5%) and large entry 1.118× → 1.411× (−20.8%, −26.0% to −16.0%). Each of these three directions held in all four chronological quarters. Among just the three changed programs the complete-call ratio moved 1.532× → 1.644× (−6.8%) and entry 1.767× → 1.630× (+8.4%). The other 27 optimization programs and all nine holdouts were byte-identical.

Both entry and helper addresses match within each comparison. At two separate diagnostic link placements the stock entry speedups were −17.6% and +16.2%. Stock complete-call speedups were −34.5% and +25.1%. Large entry slowed at both placements by 26.0% and 39.2%. The stock effect depends on placement. The large loss is more consistent. Keep the original comparison intact. These separately linked probes do not enter selection or the aggregate. Profiled helper bytes matched the measured code, although the large profiling address differed from the timed one.

All 550 selected tests passed. There were 58,432 comparisons for widths 7 through 17 using source and decoded artifacts, including invalid indices, subnormals, infinities, signed zero, NaNs and mixed padding. All 1,356 linked failure and recovery checks matched. Both boundaries of all 39 benchmark cases matched the audited C outputs. The selection was frozen before timing the nine stock holdouts. The preceding short-row experiment was archived separately in ragged-prefixes-trial.md after showing no supported improvement.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
