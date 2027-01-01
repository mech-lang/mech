# Paired terms in ordered product row bands

These trials load two consecutive terms from each of four admitted left rows. Each packed accumulator holds two independent output columns and follows the original term order. The indexed AArch64 multiply versions replay NaN tiles in the original operand order before applying the epilogue. The shuffle version preserves the original operand order for every tile.

| Schedule | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Indexed multiplies | Complete call | 1.324× | 1.662× | -20.33% | -26.18% to -15.15% |
| Indexed multiplies | Compiled entry | 1.612× | 1.969× | -18.15% | -22.71% to -10.57% |
| One ordered-result check | Complete call | 1.362× | 1.646× | -17.30% | -27.29% to -10.12% |
| One ordered-result check | Compiled entry | 1.637× | 1.406× | +16.36% | +10.38% to +26.08% |
| Preserve multiply operands | Complete call | 1.380× | 1.679× | -17.81% | -24.56% to -7.88% |
| Preserve multiply operands | Compiled entry | 1.675× | 1.699× | -1.39% | -8.85% to +3.97% |
| Shared exceptional replay | Complete call | 1.456× | 1.486× | -2.01% | -12.32% to +7.98% |
| Shared exceptional replay | Compiled entry | 1.624× | 1.903× | -14.68% | -19.16% to -8.06% |
| Replay preserves registers | Complete call | 1.475× | 1.668× | -11.61% | -16.48% to -5.01% |
| Replay preserves registers | Compiled entry | 1.616× | 2.173× | -25.63% | -43.52% to -23.85% |

Each row pools two fresh confirmations of the same three actors at its stated boundary. The archived workers use the unchanged complete-call and compiled-entry procedures. The 3mm Objects and timing workers matched the selected compiler in original and decoded form for every trial. Both programs matched the baseline on 456 dynamic-input calls per compiler across original and decoded forms. These cover empty and odd reductions, cancellation, signed zeros, quiet and signaling NaNs, bounded allocation and denial.

The separately sampled packed AArch64 loops execute 6,624 indexed multiplies and keep their 6,624 ordered additions. The reached inner bodies go from 36,360 to 21,960 instructions in the first two trials. The shuffle version reaches 28,152. The ordinary call-convention replay helper adds 685 reached floating-point stack accesses. Preserving registers in the cold helper removes those accesses and reaches 21,528 inner-body instructions. Its ordinary timings regress. The selected compiler retains the existing product schedule.

## Fixed-address executable comparisons

The first indexed body was 32.69% faster with hot data in an isolated comparison that exercised the exact machine code. In its production worker it slowed both primary timings. The simpler NaN check recovered a compiled-entry gain. The production complete-call loss persisted.

A subsequent diagnostic linked exact arithmetic bytes into the space reserved by each of the first two candidates. The baseline-replay workers have identical function addresses, callers, runtime text and reached arithmetic. Their text differences are 28 trailing bytes containing zero fill or NOPs. The executable identifiers and signature hashes differ as a consequence. The baseline arithmetic measured 1.754× and 1.268× C in the two whole-call diagnostic links, a 38.28% difference on the same active instruction bytes. At entry the same two diagnostic workers measured 2.330× and 2.341× C. The simplified indexed arithmetic also shifted between the two links.

These controls demonstrate that the effect of the arithmetic body varies with the executable construction. The cause of the remaining whole-call sensitivity is unresolved. Diagnostic actors and raw observations are archived separately from the scored comparisons.

## Current MVT attribution

A fresh complete-call comparison of the selected inline-storage worker measured 1.290× C, with a 95% interval of 1.193× to 1.426×. Instrumenting its exact Object put numerical work and bias additions at 0.790× the total strict C call, binding at 0.129×, admission at 0.129×, allocation and registration at 0.097×, and cleanup at 0.097×. Publication was below the probe's timer resolution. The slices are approximate and their medians are computed separately.

The previously measured backing allocation cost has fallen after inline placement. The numerical phase remains the largest slice. The production worker and exact C control are pinned in the archived receipts.

Run `python3 verify-bundle.py` to verify the artifacts and recompute the paired scores. The fixed holdout was untouched.
