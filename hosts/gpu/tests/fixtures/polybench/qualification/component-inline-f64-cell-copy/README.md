# Inline storage for borrowed fixed F64 vectors

The compiler selects inline backing for admitted cell writes with a statically fixed small F64 vector shape. The automatic heap reserves stable inline bytes when its sole owner slot is free. The existing source write commits ownership, and ordinary cleanup retires the result. The bounded workspace and incompatible backing use the original writable operation.

In Durbin the successful original and decoded calls remove a 320-byte physical allocation and free. Each still copies the 320-byte seed and records the same logical reservation. The ordered recurrence and outputs remain bitwise identical.

Both compiler arms agree on 284 exact calls each across original and decoded artifacts and system, bounded and allocation-denied storage. The checks include cutoffs, zeros with either sign, NaN and infinities, and separate or shared inputs. All 40 runtime tests pass. The other five focused programs have identical generated Objects and timing workers between arms.

| Boundary | Previous Mech/C | New Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 1.140× | 0.956× | +19.32% | +13.63% to +23.46% |
| Compiled entry | 1.221× | 1.070× | +14.12% | +8.89% to +17.69% |

## Deriche crossover

Deriche has the same physical and logical allocation counts in both arms. Its changed artifacts stay below C on both pooled clocks. Both intervals include a tie.

| Boundary | Previous Mech/C | New Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 0.979× | 0.978× | +0.11% | -0.95% to +1.49% |
| Compiled entry | 0.981× | 0.976× | +0.57% | -0.51% to +1.43% |

Each confirmation uses 24 fresh matched triples against strict C. The verification scripts reproduce all measurements and fingerprints from the archives.
