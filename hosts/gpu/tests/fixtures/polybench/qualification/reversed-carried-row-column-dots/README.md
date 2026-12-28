# Carry addresses through ordered row and column dots

The source proof identifies one direct row stream and one direct column stream. The existing checked affine admissions establish both starting addresses, strides and full reaches. The scalar reduction advances each address and keeps the positive-zero seed, source operand order and ordered multiply and add. Other index forms use the existing dot emitter. The completed sum uses the original finite check and source recovery.

LU and LUDCMP share the same generated factor phase. The continuing lower loop goes from 15 instructions per term to 8, and the upper loop goes from 16 to 8. The two loops have 9,880 and 10,660 ordered terms on the recorded inputs. Removing the repeated row and column address calculations saves 154,440 inner-loop instructions per factorization. LU keeps one payload request and LUDCMP keeps three. [Reached loops](executed-work.json) · [Warm LU profiles before](previous-lu-profile.json) and [after](current-lu-profile.json)

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| LU | Complete call | 3.029× | 2.236× | +35.46% |
| LUDCMP | Complete call | 2.901× | 2.237× | +29.66% |
| Optimization geometric mean | Complete call | 1.421× | 1.360× | +4.50% |
| LU | Compiled entry | 3.079× | 2.294× | +34.24% |
| LUDCMP | Compiled entry | 3.316× | 2.624× | +26.40% |
| Optimization geometric mean | Compiled entry | 1.359× | 1.325× | +2.59% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

Both programs improve on both clocks in the focused, confirmation and full-suite comparisons. Each of their matched 95% speedup intervals excludes zero. LU and LUDCMP are the only changed Objects and timing workers. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All thirty original and decoded Objects pass strict C qualification and reproduce the preceding compiler's output bits. Each of the two factorization programs also matches 42 differential inputs per form across system and three bounded heap configurations. These include alternate prefix limits, cancellation, nonfinite inputs, signed zeros and allocation denial. [Qualification](qualification.json) · [Linked edge checks](phase-edges.json)
