# Prove the complete range of each direct matrix line

When one source index directly advances over a row and the other advances over a column, the checked dot preflight validates each fixed coordinate and reached range against the admitted matrix geometry. Contiguous rows advance by one element and columns advance by the row pitch. The compiler derives those strides directly from the layout, so a short prefix avoids special stride selection and a longer prefix avoids evaluating a second position to infer its step.

LU and LUDCMP each reach 1,521 nonempty factorization dots on the recorded input. Both share a numerical phase that shrinks from 3,760 B to 3,368 B. The continuing ordered dot still takes eight instructions per term. Its two address increments now use immediate displacements for the admitted shape. [Reached loops](executed-work.json) · [LU profiles before](previous-lu-profile.json) and [after](current-lu-profile.json) · [LUDCMP profile](current-ludcmp-profile.json)

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| LU | Complete call | 2.224× | 1.941× | +14.62% |
| LUDCMP | Complete call | 2.209× | 1.983× | +11.41% |
| Optimization geometric mean | Complete call | 1.372× | 1.343× | +2.13% |
| LU | Compiled entry | 2.191× | 1.897× | +15.50% |
| LUDCMP | Compiled entry | 2.526× | 2.261× | +11.70% |
| Optimization geometric mean | Compiled entry | 1.310× | 1.297× | +0.98% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

Each program improves on both clocks in all three comparisons and their matched 95% speedup intervals exclude zero. Both full-set intervals include zero. LU and LUDCMP are the only changed Objects and timing workers. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All thirty original and decoded Objects pass strict C qualification and reproduce the preceding compiler's output bits. Linked differential checks exercise 42 inputs for each form and program under four heap configurations. The cases include short and oversized prefix bounds, aliases, cancellation, signed zeros, nonfinite inputs and allocation denial. [Qualification](qualification.json) · [Linked edge checks](phase-edges.json)
