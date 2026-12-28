# Reuse a last-use matrix in a diagonal selection

A row selection can use the backing of its sole-consumer numeric producer. The compiler proves the last use and same-cell reads. The call checks exact current geometry, an exclusive heap owner and a disjoint other input before copying only the changed spans. Bounded heaps use their ordinary allocation path.

SYRK and SYR2K each remove one 7,200-byte allocation. The retained prefix already contains 465 result cells. Generated code copies the remaining 435 cells, in place of copying all 900 into a fresh matrix.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| SYR2K, focused | Complete call | 1.565× | 1.558× | +0.41% |
| SYRK, focused | Complete call | 0.977× | 0.992× | -1.57% |
| SYR2K, integration | Complete call | 1.641× | 1.631× | +0.58% |
| SYRK, integration | Complete call | 1.020× | 0.981× | +3.99% |
| Optimization geometric mean | Complete call | 2.503× | 2.494× | +0.37% |
| SYR2K, focused | Compiled entry | 1.551× | 1.523× | +1.82% |
| SYRK, focused | Compiled entry | 0.931× | 0.874× | +6.56% |
| SYR2K, integration | Compiled entry | 1.517× | 1.532× | -1.00% |
| SYRK, integration | Compiled entry | 0.984× | 0.892× | +10.41% |
| Optimization geometric mean | Compiled entry | 2.572× | 2.587× | -0.57% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 3/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

SYRK measures below C on both clocks in the current integration. The entry speedup is confirmed in both campaigns. The whole-set intervals and the change on SYRK complete calls overlap zero. Trisolv measures 0.971× C and 1.014× C on complete calls with identical Objects.

All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler’s output bits. Edge checks compare altered extents, aliased inputs, signed zeros, NaNs, cancellation and bounded allocation behavior. Only SYRK and SYR2K change Objects. Each timed stage uses 24 balanced observations per program per arm.
