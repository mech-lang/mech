# MachSuite timings for Mech `4b8e69b7b4`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `f8362e0753` and `4b8e69b7b4` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.274× → 1.269× | +0.4% | 7/30 | 1.321× → 1.310× | +0.8% | 6/30 |
| Frozen holdout | 3.652× → 3.624× | +0.8% | 1/9 | 3.660× → 3.685× | -0.7% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.149× → 2.162× | -0.6% | 2.524× → 2.565× | -1.6% |
| SpMV ELLPACK, stock | 1.877× → 1.991× | -5.7% | 1.872× → 1.824× | +2.7% |
| MD Grid, small | 2.090× → 1.965× | +6.4% | 1.879× → 1.834× | +2.4% |
| SpMV CRS, stock | 1.866× → 1.921× | -2.9% | 1.308× → 1.231× | +6.2% |
| SpMV CRS, small | 1.765× → 1.656× | +6.6% | 1.500× → 1.554× | -3.4% |
| MD Grid, stock | 1.656× → 1.621× | +2.2% | 1.642× → 1.535× | +7.0% |
| Needleman–Wunsch, small | 1.650× → 1.617× | +2.0% | 1.805× → 1.787× | +1.0% |
| MD KNN, small | 1.650× → 1.557× | +6.0% | 1.331× → 1.354× | -1.7% |
| MD Grid, large | 1.510× → 1.510× | 0.0% | 1.515× → 1.498× | +1.1% |
| Radix Sort, small | 1.472× → 1.493× | -1.4% | 1.451× → 1.470× | -1.3% |
| SpMV ELLPACK, small | 1.600× → 1.472× | +8.7% | 1.732× → 1.500× | +15.5% |
| SpMV ELLPACK, large | 1.379× → 1.456× | -5.3% | 1.355× → 1.777× | -23.7% |
| Backprop, small | 1.446× → 1.454× | -0.5% | 1.450× → 1.445× | +0.3% |
| Backprop, stock | 1.418× → 1.418× | 0.0% | 1.415× → 1.418× | -0.2% |
| Backprop, large | 1.411× → 1.409× | +0.2% | 1.409× → 1.409× | 0.0% |
| Stencil 2D, large | 1.344× → 1.325× | +1.5% | 1.562× → 1.525× | +2.4% |
| Radix Sort, large | 1.300× → 1.293× | +0.5% | 1.324× → 1.320× | +0.3% |
| Stencil 3D, large | 1.301× → 1.283× | +1.5% | 1.296× → 1.291× | +0.3% |
| Radix Sort, stock | 1.184× → 1.183× | +0.1% | 1.220× → 1.229× | -0.7% |
| Merge Sort, small | 1.160× → 1.174× | -1.3% | 1.089× → 1.068× | +1.9% |
| SpMV CRS, large | 1.137× → 1.147× | -0.9% | 1.431× → 1.329× | +7.7% |
| Stencil 2D, small | 1.065× → 1.121× | -5.0% | 2.388× → 2.222× | +7.5% |
| MD KNN, stock | 1.048× → 1.041× | +0.7% | 1.067× → 1.050× | +1.6% |
| MD KNN, large | 0.925× → 0.926× ✓ | -0.1% | 0.909× → 0.910× ✓ | -0.1% |
| Stencil 3D, small | 0.861× → 0.877× ✓ | -1.8% | 1.184× → 1.118× | +5.9% |
| Merge Sort, stock | 0.832× → 0.833× ✓ | -0.1% | 0.805× → 0.808× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.797× → 0.790× ✓ | +0.8% | 0.893× → 0.899× ✓ | -0.6% |
| Merge Sort, large | 0.776× → 0.777× ✓ | -0.2% | 0.770× → 0.771× ✓ | -0.2% |
| Stencil 3D, stock | 0.719× → 0.709× ✓ | +1.4% | 0.668× → 0.669× ✓ | -0.3% |
| Needleman–Wunsch, large | 0.688× → 0.688× ✓ | 0.0% | 0.795× → 0.795× ✓ | 0.0% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 10.866× → 10.666× | +1.9% | 14.388× → 14.838× | -3.0% |
| FFT | 9.435× → 9.428× | +0.1% | 9.387× → 9.329× | +0.6% |
| Viterbi | 8.160× → 8.162× | 0.0% | 8.209× → 8.201× | +0.1% |
| FFT Transpose | 6.368× → 6.340× | +0.4% | 6.329× → 6.408× | -1.2% |
| BFS Queue | 3.818× → 3.795× | +0.6% | 3.545× → 3.577× | -0.9% |
| BFS Bulk | 3.098× → 2.987× | +3.7% | 2.730× → 2.738× | -0.3% |
| GEMM Blocked | 2.952× → 2.966× | -0.5% | 2.852× → 2.863× | -0.4% |
| KMP | 2.267× → 2.257× | +0.4% | 2.276× → 2.280× | -0.2% |
| GEMM Cubic | 0.274× → 0.273× ✓ | +0.5% | 0.267× → 0.269× ✓ | -0.8% |

## Compiler evidence

The compiler uses integer masks to classify the first word of each admitted nonempty immutable values bank once per call. This gives the sign of the zero product for finite data. Infinity or NaN requests the original checked computation on any reached zero-filled suffix. Two paired vector loads replace four individual loads in each full group of the padding test. No input values are embedded in the compiler.

The three ELLPACK cases were the only changed optimization programs. The first value is now read once per call instead of 229, 419 or 838 times. Each selected suffix still performs the first addition with the correct signed zero. The machine-code trace through all rows loses 1,181 instructions on small, 2,245 on stock and 4,490 on large. These counts exclude the once-per-call classification. No additional row branches were executed. Generated helper size grows by 12 bytes. The sampled helper bytes match both timed workers. The large sampling location differs from the timed address.

Small complete calls improved 1.600× → 1.472× (+8.7%, paired 95% interval +1.8% to +14.6%). Small entry improved 1.732× → 1.500× (+15.5%, +6.0% to +27.0%). Large entry regressed 1.355× → 1.777× (−23.7%, −33.5% to −16.9%). Stock complete calls moved 1.877× → 1.991× (−5.7%) with an interval still including zero. None of the three other primary comparisons established an improvement. Keep the primary small gains and record the open losses. Among only changed cases the complete-call geometric mean moved 1.606× → 1.622× (−1.0%) and entry 1.638× → 1.694× (−3.3%). The apparent improvement across all 30 therefore includes movement in unchanged executables.

The additional two fixed placement diagnostics showed no significant small gains. Large entry reversed direction at both placements (+15.5% and +68.3%, with only the second supported). Stock entry lost 42.6% and 15.5%, while stock complete gained 88.7% and 10.3%. At each placement the two builds matched both main entry and numerical helper addresses. These diagnostics have separately linked executables and stay out of the primary measurements. The results are sensitive to placement, so these local gains and losses should not be treated as portable.

All 550 selected tests, 58,432 comparisons across widths 7 through 17 and 1,356 linked checks passed. Tested the signs of zero and the smallest subnormal, both infinities, NaNs, malformed indices and recovery. Original and decoded artifacts matched all 39 C references. The 48-block comparison retained all 3,744 scheduled triplets. The decision was frozen on the 30 optimization cases before measuring nine stock holdouts. The 576 additional diagnostic triplets were checked independently.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
