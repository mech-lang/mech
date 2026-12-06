# Specialize guarded rectangular stencil boundaries

When both one-based coordinates compare against the same captured end, a guarded square map can derive its fixed windows from the exact source predicates. The staged private emitter specializes only when the capture equals the declared extent. Other captures retain the checked source behavior.

Jacobi 2D leaves 116 boundary cells in each staged bank and updates the 784 interior cells in a single affine SIMD window per half-step. This removes dynamic window preparation and the boundary dispatches from the fixed path. Generated phase code shrinks from 10,432 B to 880 B and its frame from 272 B to 112 B. Both timed arms make two payload requests totaling 14,400 B.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 2D, focused | Complete call | 3.734× | 2.173× | +71.84% |
| Jacobi 2D, integration | Complete call | 3.708× | 2.157× | +71.92% |
| Optimization geometric mean | Complete call | 1.876× | 1.842× | +1.82% |
| Jacobi 2D, focused | Compiled entry | 3.513× | 2.040× | +72.20% |
| Jacobi 2D, integration | Compiled entry | 3.522× | 2.071× | +70.08% |
| Optimization geometric mean | Compiled entry | 1.875× | 1.825× | +2.76% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 4/15 | 4/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Jacobi 2D is the sole changed Object. All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler's output bits. Edge checks cover changed, empty and overflowing domains, aliased inputs, signed zeros, nonfinite values, cancellation and bounded allocation. Each timed stage uses 24 balanced observations per program per arm.
