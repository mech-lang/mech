# MachSuite timings for Mech `0dbca77db3`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `0f7155cd57` and `0dbca77db3` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.249× → 1.258× | -0.7% | 6/30 | 1.347× → 1.348× | -0.1% | 5/30 |
| Frozen holdout | 3.673× → 3.682× | -0.3% | 1/9 | 3.723× → 3.758× | -0.9% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.892× → 2.223× | -14.9% | 1.778× → 1.769× | +0.5% |
| Stencil 2D, stock | 2.049× → 2.000× | +2.4% | 2.608× → 2.442× | +6.8% |
| MD Grid, small | 1.908× → 1.853× | +3.0% | 1.950× → 1.923× | +1.4% |
| MD Grid, stock | 1.561× → 1.637× | -4.7% | 1.428× → 1.520× | -6.1% |
| Radix Sort, small | 1.580× → 1.601× | -1.4% | 1.580× → 1.573× | +0.4% |
| MD KNN, small | 1.585× → 1.585× | 0.0% | 1.420× → 1.389× | +2.2% |
| SpMV CRS, small | 1.688× → 1.578× | +7.0% | 1.482× → 1.464× | +1.3% |
| MD Grid, large | 1.369× → 1.531× | -10.6% | 1.523× → 1.503× | +1.4% |
| SpMV ELLPACK, stock | 1.448× → 1.496× | -3.2% | 1.778× → 1.827× | -2.6% |
| SpMV ELLPACK, small | 1.473× → 1.486× | -0.9% | 1.483× → 1.535× | -3.3% |
| Backprop, large | 1.482× → 1.480× | +0.1% | 1.423× → 1.419× | +0.3% |
| Backprop, small | 1.438× → 1.441× | -0.2% | 1.431× → 1.431× | 0.0% |
| Backprop, stock | 1.426× → 1.426× | 0.0% | 1.424× → 1.425× | 0.0% |
| Needleman–Wunsch, small | 1.362× → 1.388× | -1.9% | 1.806× → 1.747× | +3.4% |
| Radix Sort, large | 1.388× → 1.385× | +0.2% | 1.402× → 1.389× | +1.0% |
| Stencil 3D, large | 1.315× → 1.318× | -0.2% | 1.292× → 1.310× | -1.4% |
| Stencil 2D, large | 1.392× → 1.308× | +6.4% | 1.631× → 1.539× | +6.0% |
| SpMV ELLPACK, large | 1.304× → 1.261× | +3.4% | 1.432× → 1.491× | -4.0% |
| Radix Sort, stock | 1.256× → 1.258× | -0.2% | 1.307× → 1.302× | +0.4% |
| Merge Sort, small | 1.181× → 1.172× | +0.8% | 1.092× → 1.059× | +3.1% |
| Stencil 2D, small | 1.019× → 1.134× | -10.2% | 2.541× → 2.704× | -6.0% |
| SpMV CRS, large | 1.082× → 1.097× | -1.3% | 1.521× → 1.569× | -3.1% |
| MD KNN, stock | 1.038× → 1.052× | -1.4% | 1.137× → 1.129× | +0.7% |
| MD KNN, large | 1.031× → 1.024× | +0.7% | 1.021× → 1.030× | -0.9% |
| Merge Sort, stock | 0.835× → 0.832× ✓ | +0.3% | 0.800× → 0.804× ✓ | -0.5% |
| Stencil 3D, small | 0.880× → 0.813× ✓ | +8.2% | 1.158× → 1.145× | +1.2% |
| Needleman–Wunsch, stock | 0.798× → 0.788× ✓ | +1.3% | 0.885× → 0.883× ✓ | +0.2% |
| Merge Sort, large | 0.777× → 0.777× ✓ | +0.1% | 0.771× → 0.772× ✓ | -0.2% |
| Stencil 3D, stock | 0.723× → 0.728× ✓ | -0.6% | 0.677× → 0.693× ✓ | -2.4% |
| Needleman–Wunsch, large | 0.700× → 0.699× ✓ | +0.1% | 0.726× → 0.729× ✓ | -0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.541× → 11.926× | -3.2% | 15.000× → 15.556× | -3.6% |
| FFT | 9.347× → 9.323× | +0.3% | 9.298× → 9.384× | -0.9% |
| Viterbi | 8.474× → 8.478× | -0.1% | 8.683× → 8.673× | +0.1% |
| FFT Transpose | 6.774× → 6.775× | 0.0% | 6.702× → 6.699× | +0.1% |
| BFS Queue | 3.536× → 3.604× | -1.9% | 3.656× → 3.754× | -2.6% |
| BFS Bulk | 3.164× → 3.066× | +3.2% | 2.737× → 2.781× | -1.6% |
| GEMM Blocked | 2.894× → 2.908× | -0.5% | 2.769× → 2.767× | +0.1% |
| KMP | 2.250× → 2.254× | -0.2% | 2.268× → 2.269× | -0.1% |
| GEMM Cubic | 0.270× → 0.269× ✓ | +0.2% | 0.270× → 0.269× ✓ | +0.4% |

## Compiler evidence

On little-endian AArch64, direct signed products with a proven input magnitude strictly below 32767 can use eight halfwords per load. Every shifted input must already qualify for packing and the interior must fit a full vector. The scan uses two saturating narrowing steps. Both saturation endpoints are outside the admitted magnitude. The existing check on each i32 intermediate, the ordering of additions, the final i64 values and the checked failure route are unchanged.

The first untimed disassembly still had 30 explicit extensions in the stock main loop. Keeping the coefficient extensions at the point of use allowed Cranelift to select SMULL, SMULL2, SMLAL and SMLAL2. A single-use product of matching signed halves is required for each accumulating instruction. No form of the benchmark source, C input or measurement path changed.

For 24 main-loop results, packed vector loads fell from 30 to 15 without spills. The body instruction counts went from 142 to 120 on small, 154 to 123 on stock and 154 to 127 on large. Each 32-input scan now takes 46 instructions instead of 52. Counting all interior tails gives 2,472 → 1,236, 10,272 → 5,136 and 40,800 → 20,592 vector loads respectively. All three runs keep the same arithmetic counts. The function bodies grew from 1,328 to 1,900, 1,372 to 1,932 and 1,136 to 2,072 bytes. Packed storage moved from a stack slot into unpublished output on small and from a separate allocation into unpublished output on large. Large now requests one allocation. The root and leaf addresses matched across both builds on both timing boundaries for each size. The sampled leaf bytes matched both linked workers.

Large Stencil 2D improved from 1.392× to 1.308× (+6.4%, paired 95% interval +4.2% to +8.3%) on complete calls and 1.631× to 1.539× (+6.0%, +4.7% to +7.9%) at entry. Stock entry improved from 2.608× to 2.442× (+6.8%, +4.0% to +10.7%). Stock complete improved from 2.049× to 2.000× (+2.4%, −0.3% to +5.2%), which remains inconclusive.

Small Stencil 2D complete regressed from 1.019× to 1.134× (−10.2%, −18.5% to −4.3%). Its entry estimate moved from 2.541× to 2.704× (−6.0%, −15.7% to 0.0%). Retain the supported gains and isolate the change in small scratch placement. Across the three changed cases, complete moved from 1.427× to 1.437× (−0.7%) and entry moved from 2.211× to 2.166× (+2.1%). The remaining 27 optimization cases and all holdouts had identical executables. The decision was frozen before holdout qualification.

All 385 focused tests passed. The vendor suite passed 219 tests, with the same two outstanding InstructionData size assertions as the unmodified parent (218 passes there). The new instruction selection test passed. Across 25,244,058 layouts, the separation check examined 87,916,277 row groups and 32,667 exact boundaries. The linked checks matched 1,544 cases, including rejection, recovery, extreme values and allocation denial. An initial synthetic assertion omitted the minimum packing reuse test. After correcting that expectation, 108 original and decoded fixtures passed 10,368 comparisons covering 2,411,136 values. The Mech executable changed on 68 fixtures. All 39 measured cases matched strict Clang, and the audit verified 3,744 timing triplets.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
