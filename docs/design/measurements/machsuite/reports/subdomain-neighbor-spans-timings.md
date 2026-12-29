# MachSuite timings for Mech `ba8e89e32c`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `16702c159e` and `ba8e89e32c` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.201× → 1.201× | 0.0% | 7/30 | 1.286× → 1.280× | +0.4% | 6/30 |
| Frozen holdout | 3.170× → 3.185× | -0.5% | 1/9 | 3.141× → 3.134× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV CRS, stock | 1.855× → 2.038× | -9.0% | 1.483× → 1.509× | -1.7% |
| MD Grid, small | 2.087× → 2.019× | +3.4% | 1.874× → 1.783× | +5.1% |
| Stencil 2D, stock | 1.732× → 1.809× | -4.3% | 2.452× → 2.452× | 0.0% |
| SpMV ELLPACK, stock | 1.791× → 1.791× | 0.0% | 2.204× → 2.694× | -18.2% |
| SpMV CRS, small | 1.624× → 1.575× | +3.2% | 1.464× → 1.391× | +5.2% |
| MD KNN, small | 1.553× → 1.553× | 0.0% | 1.296× → 1.303× | -0.5% |
| Radix Sort, small | 1.496× → 1.473× | +1.5% | 1.470× → 1.505× | -2.3% |
| Needleman–Wunsch, small | 1.535× → 1.469× | +4.5% | 1.852× → 1.861× | -0.5% |
| SpMV ELLPACK, small | 1.394× → 1.404× | -0.8% | 1.690× → 1.724× | -2.0% |
| Stencil 2D, large | 1.307× → 1.393× | -6.2% | 1.608× → 1.623× | -0.9% |
| MD Grid, stock | 1.388× → 1.390× | -0.2% | 1.370× → 1.309× | +4.7% |
| SpMV CRS, large | 1.424× → 1.344× | +6.0% | 1.801× → 1.584× | +13.7% |
| Stencil 3D, large | 1.326× → 1.319× | +0.5% | 1.332× → 1.335× | -0.2% |
| Radix Sort, large | 1.304× → 1.312× | -0.6% | 1.323× → 1.322× | 0.0% |
| SpMV ELLPACK, large | 1.292× → 1.287× | +0.4% | 1.663× → 1.528× | +8.8% |
| MD Grid, large | 1.273× → 1.225× | +4.0% | 1.249× → 1.227× | +1.9% |
| Merge Sort, small | 1.219× → 1.210× | +0.7% | 1.095× → 1.118× | -2.1% |
| Radix Sort, stock | 1.183× → 1.191× | -0.6% | 1.234× → 1.225× | +0.8% |
| Backprop, small | 1.101× → 1.100× | +0.1% | 1.090× → 1.092× | -0.1% |
| Backprop, stock | 1.052× → 1.056× | -0.3% | 1.055× → 1.054× | +0.1% |
| Backprop, large | 1.045× → 1.044× | 0.0% | 1.046× → 1.046× | +0.1% |
| Stencil 2D, small | 0.992× → 1.025× | -3.2% | 1.979× → 1.979× | 0.0% |
| Stencil 3D, small | 0.883× → 0.903× | -2.3% | 1.200× → 1.200× | 0.0% |
| MD KNN, stock | 0.903× → 0.885× ✓ | +2.0% | 1.014× → 0.981× | +3.3% |
| MD KNN, large | 0.857× → 0.857× ✓ | 0.0% | 0.774× → 0.768× ✓ | +0.8% |
| Merge Sort, stock | 0.850× → 0.841× ✓ | +1.1% | 0.825× → 0.824× ✓ | +0.2% |
| Stencil 3D, stock | 0.786× → 0.787× ✓ | -0.2% | 0.721× → 0.723× ✓ | -0.2% |
| Merge Sort, large | 0.789× → 0.782× ✓ | +0.9% | 0.779× → 0.778× ✓ | +0.1% |
| Needleman–Wunsch, stock | 0.797× → 0.780× ✓ | +2.2% | 0.881× → 0.866× ✓ | +1.8% |
| Needleman–Wunsch, large | 0.694× → 0.694× ✓ | 0.0% | 0.798× → 0.805× ✓ | -0.9% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.351× → 9.376× | -0.3% | 9.304× → 9.381× | -0.8% |
| AES | 8.573× → 8.516× | +0.7% | 9.784× → 9.712× | +0.7% |
| Viterbi | 8.165× → 8.170× | -0.1% | 8.226× → 8.255× | -0.3% |
| FFT Transpose | 6.536× → 6.510× | +0.4% | 6.421× → 6.385× | +0.6% |
| BFS Queue | 2.825× → 2.911× | -2.9% | 2.594× → 2.603× | -0.4% |
| GEMM Blocked | 2.402× → 2.396× | +0.2% | 2.313× → 2.308× | +0.2% |
| BFS Bulk | 2.289× → 2.341× | -2.2% | 2.156× → 2.143× | +0.6% |
| KMP | 1.765× → 1.761× | +0.3% | 1.767× → 1.765× | +0.1% |
| GEMM Cubic | 0.275× → 0.276× ✓ | -0.3% | 0.271× → 0.268× ✓ | +1.2% |

## Compiler evidence

The original interval schedule is used when the clipped window can cover the full counted domain. Small MD Grid therefore retains the previously accepted executable byte for byte at both timing boundaries. Stock and large use the earlier packing executable byte for byte at the primary and both alternate placements. No other optimization executable changed.

The packing runs on a repeated borrowed-input schedule. Bounded vector copies concatenate all initialized neighbor members in order. Any schedule exceeding scratch capacity uses its original ranges. The paired arithmetic loop still has 35 instructions. Source order, ownership, initialized spans and checked failure behavior stay exact.

Every changed primary speedup interval in the refined comparison spans zero. The same stock and large machine code previously demonstrated supported entry gains of 5.8% and 13.4%, and a large complete-call gain of 1.8%. The refined large entry gains 5.7% at 0x2e80 with a paired 95% interval of +2.6% to +11.0%. The two comparisons use separate preselected observations and give different estimates with the same binaries.

The exact small restoration removes the previous packing trial’s supported 19.1% entry regression. The complete-call and entry parity counts are 7/30 and 6/30 in this run. The difference from the prior round is on unchanged executables. Holdout qualification and timing followed selection and all nine pairs used identical executables.

All 628 focused tests, 192,000 direct cases, 222 linked recovery checks, and all 39 cases from source and decoded artifacts matched the expected outputs.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)

## Packed MD Grid neighbor spans

A repeat visit to the same read-only schedule packs its initialized cursor streams into one contiguous range. The original schedule remains available on the first visit, in owned calls and when scratch capacity would be exceeded. Inputs copied through scratch retain bit patterns, and the active terms enter each sum in order.

| Size | Range visits before → packed | Scalar members before → packed | Interactions | Stack frame bytes |
| --- | ---: | ---: | ---: | ---: |
| Stock | 3,964 → 1,192 | 2,388 → 962 | 15,722 | 1088 → 7632 |
| Large | 15,311 → 4,681 | 8,781 → 3,413 | 57,691 | 1088 → 7632 |

The visit counts are derived from the fixture and the reached paths. The raw timings and sampling reports remain separate.

All four changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Stock | Complete call | -0.2% (-5.3% to +9.3%) | +4.3% (-0.2% to +16.7%) | -2.1% (-8.4% to +5.7%) |
| Stock | Compiled entry | +4.7% (-3.5% to +13.7%) | -6.1% (-9.3% to +1.0%) | -2.2% (-8.7% to +6.8%) |
| Large | Complete call | +4.0% (-2.8% to +12.3%) | +2.3% (-0.9% to +10.4%) | +2.6% (-2.3% to +8.7%) |
| Large | Compiled entry | +1.9% (-5.2% to +9.3%) | +3.1% (-0.5% to +8.5%) | +5.7% (+2.6% to +11.0%) |
