# MachSuite timings for Mech `86ead5f6f9`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `62a4c55bde` and `86ead5f6f9` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.940× → 1.837× | +5.6% | 0/30 | 2.069× → 1.967× | +5.2% | 1/30 |
| Frozen holdout | 3.638× → 3.638× | 0.0% | 1/9 | 3.684× → 3.661× | +0.6% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 4.286× → 4.031× | +6.3% | 4.045× → 3.997× | +1.2% |
| MD Grid, stock | 3.082× → 3.160× | -2.5% | 3.042× → 3.134× | -2.9% |
| MD Grid, large | 2.865× → 2.864× | 0.0% | 2.858× → 2.868× | -0.4% |
| Stencil 2D, stock | 2.673× → 2.684× | -0.4% | 3.509× → 3.460× | +1.4% |
| Needleman–Wunsch, small | 2.664× → 2.604× | +2.3% | 3.518× → 3.478× | +1.1% |
| Radix Sort, small | 2.358× → 2.312× | +2.0% | 2.323× → 2.319× | +0.1% |
| Radix Sort, large | 2.159× → 2.162× | -0.2% | 2.179× → 2.178× | 0.0% |
| Merge Sort, small | 2.027× → 2.018× | +0.4% | 1.921× → 1.921× | 0.0% |
| Radix Sort, stock | 1.988× → 1.988× | 0.0% | 2.049× → 2.040× | +0.4% |
| Stencil 2D, large | 1.978× → 1.981× | -0.2% | 2.408× → 2.406× | +0.1% |
| SpMV ELLPACK, stock | 2.099× → 1.975× | +6.3% | 1.991× → 2.001× | -0.5% |
| Needleman–Wunsch, large | 1.894× → 1.903× | -0.5% | 1.998× → 1.995× | +0.2% |
| Needleman–Wunsch, stock | 1.880× → 1.898× | -1.0% | 2.100× → 2.103× | -0.2% |
| MD KNN, small | 2.930× → 1.882× | +55.7% | 2.910× → 1.782× | +63.3% |
| Stencil 3D, large | 1.829× → 1.840× | -0.6% | 1.859× → 1.855× | +0.2% |
| SpMV ELLPACK, small | 1.732× → 1.829× | -5.3% | 1.673× → 1.688× | -0.9% |
| SpMV CRS, stock | 1.814× → 1.767× | +2.6% | 1.401× → 1.486× | -5.7% |
| SpMV CRS, small | 1.556× → 1.724× | -9.7% | 1.608× → 1.715× | -6.2% |
| Backprop, small | 1.656× → 1.664× | -0.5% | 1.653× → 1.655× | -0.1% |
| Backprop, stock | 1.637× → 1.638× | -0.1% | 1.641× → 1.640× | 0.0% |
| Backprop, large | 1.636× → 1.633× | +0.1% | 1.635× → 1.635× | 0.0% |
| Merge Sort, stock | 1.601× → 1.597× | +0.2% | 1.589× → 1.583× | +0.3% |
| SpMV ELLPACK, large | 1.600× → 1.549× | +3.3% | 1.683× → 1.725× | -2.4% |
| SpMV CRS, large | 1.525× → 1.548× | -1.5% | 1.615× → 1.629× | -0.8% |
| Merge Sort, large | 1.504× → 1.504× | 0.0% | 1.500× → 1.497× | +0.2% |
| MD KNN, large | 2.770× → 1.447× | +91.5% | 2.648× → 1.435× | +84.5% |
| MD KNN, stock | 2.332× → 1.360× | +71.5% | 2.697× → 1.557× | +73.2% |
| Stencil 2D, small | 1.175× → 1.147× | +2.4% | 2.762× → 2.690× | +2.7% |
| Stencil 3D, small | 1.051× → 1.065× | -1.3% | 1.526× → 1.538× | -0.8% |
| Stencil 3D, stock | 0.967× → 0.978× | -1.1% | 0.972× → 0.967× ✓ | +0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.926× → 11.777× | +1.3% | 14.173× → 14.222× | -0.3% |
| FFT | 9.088× → 9.102× | -0.1% | 9.272× → 9.161× | +1.2% |
| Viterbi | 8.606× → 8.601× | +0.1% | 8.603× → 8.561× | +0.5% |
| FFT Transpose | 6.825× → 6.778× | +0.7% | 6.486× → 6.466× | +0.3% |
| BFS Queue | 3.610× → 3.629× | -0.5% | 3.750× → 3.825× | -2.0% |
| GEMM Blocked | 2.962× → 2.970× | -0.3% | 2.757× → 2.762× | -0.2% |
| BFS Bulk | 2.868× → 2.950× | -2.8% | 2.796× → 2.726× | +2.6% |
| KMP | 2.158× → 2.130× | +1.3% | 2.221× → 2.171× | +2.3% |
| GEMM Cubic | 0.265× → 0.264× ✓ | +0.5% | 0.265× → 0.262× ✓ | +1.2% |

## Compiler evidence

The compiler recognizes a checked row of indirect reads shared by ordered floating-point accumulators. It proves that the input spans are immutable and the carried owners survive the cycle. It loads the fixed coordinates once and checks each key against the shortest indexed stream. A failed check leaves the original state intact for precise checked execution. No source or input fixture changed.

On all three MD KNN sizes, a continuing inner iteration with live owners takes 32 instructions, down from 111, including one stack access instead of 13. Clang uses 28 instructions and no stack accesses. The stock loop avoids 11,520 repeated coordinate loads and 12,288 retain/release pairs. The stock root grows from 4,480 to 5,564 bytes and the stack frame grows from 416 to 672 bytes. Across two sampling periods and three sizes, stack operations account for 18.0–19.8% of native entry samples, previously 24.4–29.9%.

All 39 cases matched their audited outputs from original and decoded artifacts. All 362 focused tests, 3,552 synthetic comparisons and 336 linked perturbation checks passed. The new test initially enabled phase observation, which disables this optimization. Its corrected configuration exercises the normal compact path. No timings were taken until those checks passed.

Complete call includes input binding, execution storage, execution and reclamation for formed caller inputs. Compiled entry uses prepared inputs and result storage. The strict C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians across 48 interleaved blocks. Confidence intervals resample whole matched blocks 10,000 times. The 95% intervals are per comparison. The counts apply the strict upper-bound rule separately to each case.

All six changed measurements improved with positive 95% speedup intervals and matching Mech entry addresses. The other 27 optimization and nine holdout cases have byte-identical workers. All 3,744 triplets were retained and every point estimate was independently recalculated. The optimization choice was frozen before measuring holdout cases. Stock Stencil 3D still has a complete-call median below parity, but its upper bound is 1.002×. Small SpMV CRS recorded the largest drop at −9.7% with a paired interval of −16.8% to +3.2%. Neither change establishes a regression caused by this compiler revision.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
