# Check private row reductions together at the row boundary

The existing admitted upper-row prefix writes one independent scalar per output. On AArch64, a wide suffix can share each source coefficient across four SIMD accumulators. The emitter uses the existing four-, two- and one-cell schedules on the remainder. All sums retain the same positive-zero seed, ordered multiply and add, and final subtraction. The existing private phase handles checked replay. A sticky finite-result mask checks the active row after all its independent cells have been evaluated. The phase abandons the private bank before a subsequent pivot can use that row on a miss. The linked checks include nonfinite early and late outputs after successful rows.

LU and LUDCMP keep all 10,660 upper-row products. The wider loop removes 1,000 coefficient load, broadcast and address-update iterations per factorization, while its two paired vector loads keep the right-input load count fixed. The checked result branches change from 400 packed and 20 scalar branches to 40 row-end branches on the recorded input. [Work census](executed-work.json) · [LU machine code](lu-factorization.s.txt) · [LUDCMP machine code](ludcmp-factorization.s.txt)

| Program | Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| LU | Focused | Complete call | 0.715× | 0.697× | +2.53% |
| LU | Focused | Compiled entry | 0.697× | 0.669× | +4.18% |
| LU | Confirmation | Complete call | 0.730× | 0.685× | +6.61% |
| LU | Confirmation | Compiled entry | 0.711× | 0.689× | +3.24% |
| LU | First full run | Complete call | 0.721× | 0.694× | +3.97% |
| LU | First full run | Compiled entry | 0.709× | 0.684× | +3.57% |
| LU | Full repeat | Complete call | 0.714× | 0.707× | +1.02% |
| LU | Full repeat | Compiled entry | 0.696× | 0.685× | +1.66% |
| LUDCMP | Focused | Complete call | 0.938× | 0.916× | +2.46% |
| LUDCMP | Focused | Compiled entry | 1.057× | 1.005× | +5.16% |
| LUDCMP | Confirmation | Complete call | 0.973× | 0.925× | +5.15% |
| LUDCMP | Confirmation | Compiled entry | 1.010× | 1.016× | -0.51% |
| LUDCMP | First full run | Complete call | 0.934× | 0.897× | +4.13% |
| LUDCMP | First full run | Compiled entry | 1.009× | 0.986× | +2.28% |
| LUDCMP | Full repeat | Complete call | 0.926× | 0.890× | +3.98% |
| LUDCMP | Full repeat | Compiled entry | 1.054× | 1.040× | +1.39% |
| Optimization geometric mean | First full run | Complete call | 1.076× | 1.079× | -0.24% |
| Optimization geometric mean | First full run | Compiled entry | 0.988× | 0.988× | -0.05% |
| Optimization geometric mean | Full repeat | Complete call | 1.050× | 1.058× | -0.72% |
| Optimization geometric mean | Full repeat | Compiled entry | 0.998× | 1.013× | -1.51% |

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full run | 10/15 | 9/15 | 9/15 |
| Optimization, full repeat | 10/15 | 8/15 | 8/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

Only LU and LUDCMP changed Objects. All 30 programs passed strict C qualification and matched the previous output bits in original and decoded form. The linked checks cover 48 inputs per form across four heap modes. The default heap still reports one 12,800-byte allocation for LU and three allocations totaling 13,440 bytes for LUDCMP. [Matched measurements](scores.json) · [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Pooled targeted comparisons

The same two compiler Objects were measured in all four comparisons. The estimate uses the geometric mean of the four ratios of medians. The bootstrap resamples matched triples within each run. [Pooled results](pooled-targets.json)

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
|---|---|---:|---:|---:|---:|
| LU | Complete call | 0.720× | 0.696× | +3.51% | +1.42% to +5.70% |
| LU | Compiled entry | 0.703× | 0.682× | +3.16% | +0.61% to +5.10% |
| LUDCMP | Complete call | 0.943× | 0.907× | +3.92% | +2.20% to +5.62% |
| LUDCMP | Compiled entry | 1.032× | 1.012× | +2.06% | +0.51% to +3.50% |

The repeat contained 13 programs with identical workers between the compiler arms on both clocks. Their geometric means varied from 1.093× to 1.106× on complete calls and from 1.021× to 1.042× on compiled entry. Both full-repeat aggregate speedup intervals include zero.

## Separate comparison against the widened tile

Two additional focused comparisons used the eight-column compiler as the previous arm. This isolates the row-end check. [First comparison](validation-only/plan.json) · [Repeat](validation-repeat/plan.json)

| Program | Boundary | Run | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| LUDCMP | Complete call | First | 0.910× | 0.909× | +0.17% |
| LU | Complete call | First | 0.698× | 0.689× | +1.30% |
| LUDCMP | Compiled entry | First | 0.996× | 0.982× | +1.44% |
| LU | Compiled entry | First | 0.715× | 0.682× | +4.77% |
| LUDCMP | Complete call | Repeat | 0.932× | 0.896× | +3.97% |
| LU | Complete call | Repeat | 0.707× | 0.720× | -1.79% |
| LUDCMP | Compiled entry | Repeat | 1.005× | 1.011× | -0.52% |
| LU | Compiled entry | Repeat | 0.714× | 0.691× | +3.33% |
