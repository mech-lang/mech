# Specialize guarded vector stencil boundaries

A one-dimensional affine map can specialize its two boundary comparisons when the captured end equals the fixed vector extent. The proof recognizes the one-based first cell and a single runtime end. A vector transpose preserves the physical element order. The emitter uses the exact guarded windows and retains the ordinary staged route for other ends.

Jacobi 1D replaces its dynamic window preparation with a fixed interior window of 28 cells for each half-step. The two boundary cells stay in their staged banks. Phase code grows from 2,912 B to 3,256 B with both routes available.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 1D, focused | Complete call | 5.374× | 4.459× | +20.52% |
| Jacobi 1D, integration | Complete call | 5.184× | 4.230× | +22.55% |
| Optimization geometric mean | Complete call | 1.922× | 1.868× | +2.90% |
| Jacobi 1D, focused | Compiled entry | 4.345× | 3.477× | +24.96% |
| Jacobi 1D, integration | Compiled entry | 4.004× | 3.323× | +20.51% |
| Optimization geometric mean | Compiled entry | 1.911× | 1.889× | +1.16% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 4/15 | 4/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Jacobi 1D is the sole changed Object and improves on both clocks in both comparisons. The full-set entry interval overlaps zero. All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler’s output bits.

Extra checks exercise different vector ends, zero and overflowing domain values, aliases, signed zeros, NaNs, cancellation and bounded allocation behavior. Each timed stage uses 24 balanced observations per program per arm.
