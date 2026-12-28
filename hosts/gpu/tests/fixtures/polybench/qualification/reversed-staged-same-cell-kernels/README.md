# Emit same-cell stencil maps directly in staged banks

A stage with exact current matrix views and source-proved same-cell reads enters the affine SIMD emitter with native geometry. The checked alias is the actual staged destination. Identity arms need no loads or stores, and the private result needs no collection progress frame. A miss still replays the original checked compact phase.

The Jacobi recurrences keep both banks for every half-step. Their direct-result maps no longer need alternate stack storage or a terminal bank copy. Jacobi 2D reduces private native code from 32,576 B to 10,432 B and the private frame from 8,976 B to 272 B. FDTD uses the same direct view and identity proof in its three existing banks.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 1D, focused | Complete call | 6.823× | 5.367× | +27.14% |
| Jacobi 2D, focused | Complete call | 4.510× | 3.684× | +22.41% |
| FDTD 2D, focused | Complete call | 3.595× | 3.175× | +13.21% |
| Jacobi 1D, integration | Complete call | 7.243× | 5.496× | +31.78% |
| Jacobi 2D, integration | Complete call | 4.455× | 3.642× | +22.31% |
| FDTD 2D, integration | Complete call | 3.634× | 3.171× | +14.58% |
| Optimization geometric mean | Complete call | 2.477× | 2.368× | +4.61% |
| Jacobi 1D, focused | Compiled entry | 6.232× | 3.866× | +61.20% |
| Jacobi 2D, focused | Compiled entry | 4.279× | 3.441× | +24.34% |
| FDTD 2D, focused | Compiled entry | 3.641× | 3.200× | +13.79% |
| Jacobi 1D, integration | Compiled entry | 6.593× | 4.091× | +61.16% |
| Jacobi 2D, integration | Compiled entry | 4.369× | 3.582× | +21.97% |
| FDTD 2D, integration | Compiled entry | 3.540× | 3.146× | +12.52% |
| Optimization geometric mean | Compiled entry | 2.564× | 2.395× | +7.06% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 4/15 | 3/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

All three changed programs improve on both clocks in the focused and integration comparisons. Trisolv measures 1.099× C and 0.971× C on complete calls with identical Objects.

All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler’s output bits. Edge checks compare mismatched extents, odd and empty recurrences, aliased inputs, signed zeros, NaNs, cancellation and bounded allocation behavior. Each timed stage uses 24 balanced observations per program per arm.
