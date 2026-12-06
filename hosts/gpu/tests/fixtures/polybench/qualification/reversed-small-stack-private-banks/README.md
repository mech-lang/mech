# Stage small nonescaping private banks on the caller stack

The exact direct handoff exports one array. Other banks live through the synchronous phase call and may use fixed caller slots when their combined payload is at most 1 KiB. Input seeds are copied into the staged banks before entry. Allocation failures and failed checks preserve the existing checked source route, including exact bounded-heap statuses and origins.

Jacobi 1D makes one payload request totaling 240 B, down from two requests totaling 480 B. Its caller frame grows from 608 B to 880 B. The 3,256-byte numerical phase is byte-identical. The broader placement probe kept the same phase instructions but increased the Jacobi 2D and Heat 3D caller frames by 7,200 B and 8,000 B. That probe slowed Jacobi 2D's complete call and Heat 3D's compiled entry. The small-buffer selection retains their previous Objects.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 1D, focused | Complete call | 4.640× | 3.275× | +41.67% |
| Jacobi 1D, integration | Complete call | 4.900× | 3.651× | +34.23% |
| Optimization geometric mean | Complete call | 1.834× | 1.810× | +1.37% |
| Jacobi 1D, focused | Compiled entry | 4.250× | 2.938× | +44.67% |
| Jacobi 1D, integration | Compiled entry | 3.599× | 2.399× | +50.00% |
| Optimization geometric mean | Compiled entry | 1.832× | 1.780× | +2.90% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 4/15 | 4/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Jacobi 1D is the sole changed Object and improved on both clocks in both comparisons. The full-set complete-call interval overlaps zero. All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler's output bits. Edge checks exercise skipped and active phases, altered bounds, signed zeros, nonfinite values, aliases and bounded allocation. Each timed stage uses 24 balanced observations per program per arm.
