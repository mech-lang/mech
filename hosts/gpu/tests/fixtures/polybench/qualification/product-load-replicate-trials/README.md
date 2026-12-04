# AArch64 load and replicate in ordered products

Keeping an F64 broadcast at its original definition let the AArch64 backend emit a single load-and-replicate for a vector used by several accumulators. The source-placed splat is a use-analysis root. Consumers read its result register and the existing same-block, single-use and memory-order checks still control load folding.

The actual lowering trace recorded 32 rejected sites in 2mm's four-term schedule and 12 in 3mm's selected schedule. Transitive multiple-use analysis affected all 44 sites. An intervening memory effect also separated 30 and nine of those loads from their broadcasts, respectively. The retained schedules accepted every formerly rejected site. The original and decoded Objects returned the selected live-out bits.

| 2mm reached work per call | Selected | Four-term blocks | Four terms with load replication |
|---|---:|---:|---:|
| Combined loads and broadcasts | 6,624 | 672 | 6,624 |
| Separate broadcasts | 2 | 5,954 | 2 |
| Instructions in ordered reduction loops | 37,704 | 38,508 | 34,044 |
| Paired reduction products | 6,816 | 6,816 | 6,816 |
| FP save and restore instructions | 0 | 6 | 6 |

In 3mm, 4,640 separate broadcasts became combined loads and broadcasts. The reached reduction-loop instructions fell from 51,424 to 47,944. All 10,800 paired products and additions remained, with zero SIMD frame accesses in the arithmetic functions of either 3mm arm. The 2mm FP stack traffic was confined to prologue and epilogue saves and restores.

| Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| 2mm | Complete call | 1.438× | 1.878× | -23.44% | -28.76% to -19.30% |
| 2mm | Compiled entry | 1.595× | 1.827× | -12.66% | -21.60% to -5.76% |
| 3mm | Complete call | 1.036× | 1.676× | -38.21% | -43.93% to -32.59% |
| 3mm | Compiled entry | 1.691× | 1.686× | +0.31% | -3.46% to +4.63% |

Both candidate Objects are archived with reached counts and fresh checks at both ordinary boundaries. The confirmed complete-call losses leave the current compiler selected. This comparison does not isolate the timing contribution of code placement, addressing, or loop scheduling.

[2mm comparisons](2mm/first/README.md) · [2mm confirmation](2mm/recheck/README.md) · [3mm comparisons](3mm/first/README.md) · [3mm confirmation](3mm/recheck/README.md)
