# Wide exact scalar division experiment

Previous compiler ba8e89e32c and trial ee5d9ffe0f against strict Clang 23.1.4 C on Apple M3.

The wider loop removed 574 group backedges per example. All primary and alternate comparisons failed to show a supported gain. Keep the published division schedule.

All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. All 628 focused tests, 41,140 direct input comparisons, 114 linked replay and 114 publication checks, and original and decoded outputs for all 30 cases qualified. Only the three Backprop executables changed. The frozen holdout was left closed.

| Timing boundary | Previous Mech/C | Trial Mech/C | Speedup | Strict wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.188× | 1.194× | -0.5% | 8/30 |
| Compiled entry | 1.259× | 1.253× | +0.5% | 7/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.000× → 2.000× | 0.0% | 2.467× → 2.393× | +3.1% |
| MD Grid, small | 1.887× → 1.986× | -5.0% | 1.690× → 1.536× | +10.0% |
| SpMV CRS, stock | 1.983× → 1.975× | +0.4% | 1.194× → 1.222× | -2.3% |
| SpMV ELLPACK, stock | 1.888× → 1.928× | -2.1% | 2.764× → 2.585× | +6.9% |
| Needleman–Wunsch, small | 1.542× → 1.575× | -2.1% | 1.767× → 1.773× | -0.4% |
| SpMV CRS, small | 1.472× → 1.528× | -3.6% | 1.593× → 1.611× | -1.1% |
| SpMV ELLPACK, small | 1.526× → 1.473× | +3.6% | 1.500× → 1.673× | -10.3% |
| Radix Sort, small | 1.476× → 1.471× | +0.3% | 1.447× → 1.464× | -1.2% |
| MD KNN, small | 1.431× → 1.466× | -2.4% | 1.265× → 1.250× | +1.2% |
| Stencil 3D, large | 1.334× → 1.341× | -0.5% | 1.310× → 1.319× | -0.7% |
| SpMV ELLPACK, large | 1.271× → 1.335× | -4.8% | 1.550× → 1.485× | +4.3% |
| Radix Sort, large | 1.294× → 1.317× | -1.8% | 1.323× → 1.329× | -0.5% |
| Stencil 2D, large | 1.317× → 1.317× | 0.0% | 1.536× → 1.538× | -0.1% |
| MD Grid, stock | 1.358× → 1.313× | +3.4% | 1.337× → 1.316× | +1.5% |
| MD Grid, large | 1.246× → 1.238× | +0.7% | 1.227× → 1.216× | +0.9% |
| Stencil 2D, small | 1.076× → 1.170× | -8.1% | 2.460× → 2.324× | +5.8% |
| Radix Sort, stock | 1.168× → 1.167× | +0.1% | 1.208× → 1.211× | -0.2% |
| Merge Sort, small | 1.154× → 1.136× | +1.6% | 1.077× → 1.071× | +0.5% |
| SpMV CRS, large | 1.163× → 1.135× | +2.5% | 1.425× → 1.438× | -0.9% |
| Backprop, small | 1.096× → 1.098× | -0.2% | 1.082× → 1.088× | -0.6% |
| Backprop, stock | 1.051× → 1.050× | +0.1% | 1.049× → 1.053× | -0.3% |
| Backprop, large | 1.045× → 1.046× | -0.1% | 1.045× → 1.048× | -0.4% |
| MD KNN, stock | 0.892× → 0.890× ✓ | +0.3% | 0.950× → 0.944× ✓ | +0.6% |
| Merge Sort, stock | 0.838× → 0.846× ✓ | -1.0% | 0.819× → 0.812× ✓ | +0.9% |
| MD KNN, large | 0.860× → 0.844× ✓ | +2.0% | 0.730× → 0.729× ✓ | +0.1% |
| Stencil 3D, small | 0.847× → 0.825× ✓ | +2.7% | 1.184× → 1.198× | -1.1% |
| Needleman–Wunsch, stock | 0.791× → 0.794× ✓ | -0.4% | 0.884× → 0.877× ✓ | +0.8% |
| Merge Sort, large | 0.779× → 0.781× ✓ | -0.2% | 0.775× → 0.774× ✓ | +0.2% |
| Stencil 3D, stock | 0.737× → 0.741× ✓ | -0.4% | 0.695× → 0.700× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.692× → 0.693× ✓ | -0.2% | 0.796× → 0.803× ✓ | -0.8% |

## Wide scalar division groups

Full contiguous spans use 32 independent F64 SIMD divisions per backedge. Each four-division tile limits register pressure. The smaller group and flat tail retain the original division instruction, argument order and in-place semantics.

| Size | Complete-group instructions per example | Group iterations per example | Helper bytes |
| --- | ---: | ---: | ---: |
| Small | 8,528 → 5,658 | 656 → 82 | 208 → 492 |
| Stock | 8,528 → 5,658 | 656 → 82 | 208 → 492 |
| Large | 8,528 → 5,658 | 656 → 82 | 208 → 492 |

All six changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -0.2% (-1.0% to +1.1%) | -0.2% (-1.6% to +1.9%) | +0.6% (-2.5% to +4.3%) |
| Small | Compiled entry | -0.6% (-1.6% to +1.1%) | +0.7% (-0.6% to +3.3%) | +0.6% (-1.9% to +2.1%) |
| Stock | Complete call | +0.1% (-0.3% to +0.4%) | -1.2% (-1.8% to +0.2%) | 0.0% (-2.8% to +4.5%) |
| Stock | Compiled entry | -0.3% (-0.9% to +0.1%) | +0.3% (-1.8% to +1.1%) | -0.6% (-1.6% to +0.2%) |
| Large | Complete call | -0.1% (-0.3% to +0.2%) | 0.0% (-0.5% to +0.6%) | -0.5% (-1.6% to +0.6%) |
| Large | Compiled entry | -0.4% (-0.7% to -0.1%) | -0.1% (-0.7% to +0.5%) | -0.4% (-1.0% to +0.5%) |

## Warm stock Backprop stage comparison

The sampled Mech root and two named helpers match all 18,322 instructions in the timed build. The sampled strict C routines match 6,091 instructions with 20 relocation differences.

| Period | Mech four-cell update | Mech sum spill and reload | Mech division | Clang eight-cell update |
| ---: | ---: | ---: | ---: | ---: |
| 173 | 35.9% | 21.0% | 8.9% | 40.3% |
| 277 | 43.8% | 19.0% | 7.8% | 37.1% |

The two instructions that spill and reload the same ordered sum account for 19–21% of Mech entry samples. The C loop keeps its ordered sum in a register. Earlier inlined carry and wider update trials lost at controlled placements. A separate dense update leaf can reduce live state at the code-generation boundary. Its generated work and net latency remain to be measured.
