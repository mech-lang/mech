# Carry coordinates through standalone transposes

An admitted compact matrix transpose copies one destination row at a time. The destination advances contiguously and the source advances by its row stride. The existing geometry and backing checks certify the cell count. Empty shapes return at the row header. Checked product-view materialization and packed collection normalization retain their established schedules.

ADI removes six unsigned divide instructions from the emitted entry at three explicit transpose sites. The recorded twenty steps transpose 24,000 cells at those sites. The previous loop issued two unsigned divides per cell to recover its coordinates. The entry shrinks from 93,040 to 92,900 bytes and its stack requirement drops from 15,424 to 15,408 bytes. SYR2K and GEMVER each remove four emitted unsigned divides. Payload counts agree with the preceding build. [Emitted work](executed-work.json) · [ADI entry profile](adi-previous-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| ADI, focused | Complete call | 3.787× | 3.512× | +7.82% |
| ADI, full suite | Complete call | 3.869× | 3.521× | +9.89% |
| ADI, confirmation | Complete call | 3.827× | 3.522× | +8.64% |
| SYR2K, focused | Complete call | 1.463× | 1.293× | +13.13% |
| SYR2K, full suite | Complete call | 1.431× | 1.310× | +9.27% |
| SYR2K, confirmation | Complete call | 1.459× | 1.309× | +11.44% |
| GEMVER, focused | Complete call | 2.197× | 2.220× | -1.04% |
| GEMVER, full suite | Complete call | 2.108× | 2.203× | -4.32% |
| GEMVER, confirmation | Complete call | 2.109× | 2.217× | -4.88% |
| Optimization geometric mean | Complete call | 1.678× | 1.654× | +1.45% |
| ADI, focused | Compiled entry | 3.949× | 3.649× | +8.22% |
| ADI, full suite | Compiled entry | 4.011× | 3.553× | +12.89% |
| ADI, confirmation | Compiled entry | 3.961× | 3.563× | +11.15% |
| SYR2K, focused | Compiled entry | 1.349× | 1.266× | +6.60% |
| SYR2K, full suite | Compiled entry | 1.400× | 1.275× | +9.80% |
| SYR2K, confirmation | Compiled entry | 1.375× | 1.291× | +6.53% |
| GEMVER, focused | Compiled entry | 1.739× | 1.859× | -6.44% |
| GEMVER, full suite | Compiled entry | 1.693× | 1.761× | -3.87% |
| GEMVER, confirmation | Compiled entry | 1.817× | 1.759× | +3.26% |
| Optimization geometric mean | Compiled entry | 1.639× | 1.611× | +1.74% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 5/15 | 4/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

ADI and SYR2K improve on both clocks in all three campaigns. The full-set intervals include zero. The GEMVER complete-call confirmation reports a slowdown with its interval below zero. The compiled-entry estimates vary in sign and the repeated-call profiles show mixed sample-count differences at the two periods. The cause of the complete-call slowdown remains unverified. All measured campaigns use 24 matched observations per program per compiler arm. [Matched measurements](scores.json) · [Previous GEMVER profile](gemver-previous-profile.json) · [Current GEMVER profile](gemver-current-profile.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

The broader trial also changed collection conversion and view materialization. SYRK and TRMM lost compiled-entry performance and SYMM lost complete-call performance in that trial. SYRK’s numerical helper disassembly agreed exactly across its two arms. The scoped candidate produces identical Objects and timing workers for twelve optimization programs, including SYRK, TRMM, SYMM and FDTD 2D. Deriche changed as a member of the frozen parity set and passed output qualification. [Broad-trial results](broad-trial.json) · [Full-scope actor evidence](integration/plan.json)

All thirty programs reproduced the preceding compiler’s output bits and passed strict C qualification in original and decoded form. An independent linked dynamic transpose checks twelve shapes, including rectangular, singleton and empty axes, with NaN payloads, infinities, signed zeros and bounded allocation denial. Linked ADI checks exercise changed domains, aliasing, nonfinite inputs and checked allocation. [Qualification](qualification.json) · [Linked transpose checks](transpose-edges.json) · [ADI edge checks](phase-edges.json)
