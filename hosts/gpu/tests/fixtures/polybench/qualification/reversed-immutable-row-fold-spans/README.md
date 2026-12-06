# Inherit immutable matrix geometry in ordered row folds

A fixed immutable capture can carry its exact shape and span into a checked private phase. The entry checks the current captured view before admitting the phase and passes the exact geometry as constants. Each row fold still checks the reached prefix and row. Trisolv removes the repeated descriptor and span checks of the captured coefficient matrix. Its private code falls from 652 B to 568 B and its phase packet from 17 words to 15.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Trisolv, focused | Complete call | 1.000× | 0.910× | +9.87% |
| Trisolv, integration | Complete call | 0.986× | 0.916× | +7.60% |
| Trisolv, confirmation | Complete call | 0.866× | 0.833× | +4.00% |
| Optimization geometric mean | Complete call | 2.418× | 2.402× | +0.67% |
| Trisolv, focused | Compiled entry | 1.297× | 1.172× | +10.66% |
| Trisolv, integration | Compiled entry | 1.280× | 1.360× | -5.89% |
| Trisolv, confirmation | Compiled entry | 1.269× | 1.179× | +7.60% |
| Optimization geometric mean | Compiled entry | 2.426× | 2.432× | -0.25% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 3/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Trisolv’s complete-call ratio improves in all three comparisons. The first focused interval excludes zero and the other two intervals overlap zero. The compiled-entry comparisons have mixed estimates and all three intervals overlap zero. SYRK measures 0.992× C and 1.023× C on complete calls with identical Objects.

All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler’s output bits. Trisolv also passes the checks for altered domains, aliased views, signed zeros, NaNs, cancellation and bounded allocation behavior. Each timed stage uses 24 balanced observations per program per arm.
