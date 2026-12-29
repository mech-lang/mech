# MachSuite timings for Mech `0c3efcc96d`

The optimization set covers ten kernels at small, stock, and large sizes. The frozen holdout covers nine stock cases.

Both timing boundaries compare fresh samples of `ff41a9cf89` and `0c3efcc96d` against strict Clang 23.1.4 C on Apple M3. Each case and boundary has 48 matched blocks. Speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% confidence bound below 1×.

| Set | Complete call Mech/C | Speedup | Parity | Compiled entry Mech/C | Speedup | Parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 1.281× → 1.271× | +0.8% | 6/30 | 1.376× → 1.364× | +0.9% | 5/30 |
| Frozen holdout | 3.520× → 3.519× | 0.0% | 1/9 | 3.517× → 3.523× | -0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.069× → 2.069× | 0.0% | 2.558× → 2.533× | +1.0% |
| MD Grid, small | 1.867× → 1.919× | -2.8% | 2.031× → 1.980× | +2.5% |
| SpMV CRS, stock | 1.712× → 1.754× | -2.4% | 1.422× → 1.422× | 0.0% |
| Backprop, small | 1.663× → 1.658× | +0.3% | 1.649× → 1.655× | -0.4% |
| SpMV CRS, small | 1.644× → 1.644× | 0.0% | 1.518× → 1.414× | +7.3% |
| Backprop, stock | 1.639× → 1.641× | -0.1% | 1.643× → 1.644× | -0.1% |
| Backprop, large | 1.635× → 1.635× | 0.0% | 1.635× → 1.636× | 0.0% |
| MD KNN, small | 1.655× → 1.620× | +2.2% | 1.515× → 1.455× | +4.2% |
| Radix Sort, small | 1.648× → 1.600× | +3.0% | 1.603× → 1.574× | +1.8% |
| MD Grid, large | 1.545× → 1.531× | +0.9% | 1.509× → 1.506× | +0.2% |
| MD Grid, stock | 1.501× → 1.514× | -0.9% | 1.567× → 1.409× | +11.2% |
| SpMV ELLPACK, small | 1.459× → 1.473× | -0.9% | 1.607× → 1.643× | -2.1% |
| SpMV ELLPACK, stock | 1.371× → 1.419× | -3.4% | 1.793× → 1.812× | -1.0% |
| Needleman–Wunsch, small | 1.407× → 1.412× | -0.3% | 1.728× → 1.725× | +0.2% |
| Radix Sort, large | 1.393× → 1.394× | -0.1% | 1.416× → 1.391× | +1.8% |
| Stencil 2D, large | 1.358× → 1.389× | -2.2% | 1.635× → 1.654× | -1.2% |
| Stencil 3D, large | 1.307× → 1.302× | +0.3% | 1.294× → 1.305× | -0.8% |
| Radix Sort, stock | 1.302× → 1.257× | +3.5% | 1.330× → 1.291× | +3.0% |
| SpMV ELLPACK, large | 1.201× → 1.256× | -4.3% | 1.442× → 1.442× | 0.0% |
| SpMV CRS, large | 1.541× → 1.206× | +27.8% | 1.569× → 1.583× | -0.9% |
| Merge Sort, small | 1.165× → 1.147× | +1.5% | 1.086× → 1.095× | -0.8% |
| MD KNN, large | 1.120× → 1.130× | -0.9% | 1.099× → 1.108× | -0.8% |
| MD KNN, stock | 1.105× → 1.098× | +0.7% | 1.210× → 1.196× | +1.2% |
| Stencil 2D, small | 1.009× → 1.028× | -1.8% | 2.444× → 2.556× | -4.4% |
| Merge Sort, stock | 0.834× → 0.823× ✓ | +1.3% | 0.809× → 0.801× ✓ | +1.1% |
| Stencil 3D, small | 0.858× → 0.821× ✓ | +4.6% | 1.144× → 1.105× | +3.6% |
| Needleman–Wunsch, stock | 0.798× → 0.794× ✓ | +0.5% | 0.896× → 0.889× ✓ | +0.7% |
| Merge Sort, large | 0.778× → 0.779× ✓ | -0.2% | 0.772× → 0.769× ✓ | +0.4% |
| Stencil 3D, stock | 0.730× → 0.724× ✓ | +0.9% | 0.683× → 0.686× ✓ | -0.5% |
| Needleman–Wunsch, large | 0.698× → 0.698× ✓ | 0.0% | 0.731× → 0.731× ✓ | -0.1% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.231× → 9.251× | -0.2% | 9.370× → 9.356× | +0.1% |
| Viterbi | 8.292× → 8.312× | -0.2% | 8.403× → 8.396× | +0.1% |
| AES | 8.251× → 8.223× | +0.3% | 9.703× → 9.667× | +0.4% |
| FFT Transpose | 6.712× → 6.774× | -0.9% | 6.693× → 6.740× | -0.7% |
| BFS Queue | 3.586× → 3.622× | -1.0% | 3.579× → 3.652× | -2.0% |
| GEMM Blocked | 2.931× → 2.969× | -1.3% | 2.807× → 2.797× | +0.4% |
| BFS Bulk | 3.026× → 2.965× | +2.0% | 2.665× → 2.640× | +1.0% |
| KMP | 2.238× → 2.232× | +0.3% | 2.250× → 2.247× | +0.1% |
| GEMM Cubic | 0.275× → 0.271× ✓ | +1.5% | 0.268× → 0.270× ✓ | -0.8% |

## Compiler evidence

A logical U64 shift consumes only the low six bits. Standalone histograms now pass the unmodified carrier to the shifts and keep the explicit residue for the range decision. Scatter uses the separate reduced value because its additional output span increases register pressure. Source order, digit masking, signed adjustments, overflow replay and resources are unchanged.

On all three sizes the reached histogram group falls from 64 to 60 instructions. Four redundant shift masks disappear with the same key loads, increments, stores and conditional branches. Over 16 passes this saves 8,192, 32,768 and 131,072 mask instructions. The scatter group stays at 63 instructions for small and stock. Large scatter gains one stack access per group, going from 63 to 64 instructions. An earlier untimed code-generation check used the raw shift for both loops and added four or five stack accesses per scatter group. Its patch, objects and disassembly are archived separately within the evidence.

On stock Radix Sort the complete call improves from 1.302× to 1.257× (+3.5%, paired 95% interval +2.0% to +4.3%) and the entry from 1.330× to 1.291× (+3.0%, +2.1% to +4.3%). The stock complete-call point gain exceeds the preceding matched loss of 1.9%. Those are separate comparisons, with no direct estimate against the older grandparent. Large entry improves from 1.416× to 1.391× (+1.8%, +0.5% to +2.4%). Large complete and both small comparisons are inconclusive.

The three changed cases moved from 1.440× to 1.410× on complete calls (+2.1%) and 1.445× to 1.414× on entry (+2.2%). The other 27 optimization cases ran byte-identical binaries and moved +0.6% and +0.7% respectively. The holdout was opened only after selection and used identical binaries in both Mech roles.

All 383 focused tests passed. The 136,800 synthetic comparisons include signed and unsigned keys, constant and carried shifts, oversized shift amounts, collisions, short inputs, overflow and aliasing. All 444 linked comparisons matched output words, status, error origin and allocation counts. All 39 original and decoded cases matched the reference and the timing audit verified 3,744 matched triplets.

Separate profiles put 62.6% to 67.6% of the new entry samples in the two loops. Their instruction bytes match the loops in each timed executable. The same comparison was checked on the parent.

Complete call includes binding the formed inputs, execution storage, execution and reclamation. Compiled entry uses prepared inputs and result storage. The C flags include -O3, -mcpu=native, -fno-fast-math and -ffp-contract=off. Each ratio divides medians from 48 interleaved blocks. Each of the six execution orders occurred eight times. Confidence intervals resample matched blocks 10,000 times and apply to each comparison individually.


[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
