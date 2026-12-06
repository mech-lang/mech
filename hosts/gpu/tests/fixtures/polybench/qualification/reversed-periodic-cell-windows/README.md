# Lower periodic stencil selectors to guarded SIMD windows

A small fixed rectangular map with a captured modulus can build an exact cell inventory for the case where the modulus equals the column extent. Each reached integer operation must be total and each numerical path must close over the existing affine cell recipe. The compiler groups matching cells into contiguous windows. The runtime checks the actual capture before writing the private target, and other periods enter the ordinary map.

Heat 3D’s earlier warm entry spent about 99.8% of samples in its private generated phase. The strict C interior loop uses fixed neighbor offsets. The guarded Mech route computes eight windows per half-step and visits 512 active cells in place of evaluating the selector for all 1,000 cells. The two staged matrices retain their boundary cells. The private numerical body grows from 2,928 B to 9,960 B and keeps the ordinary route in the same phase.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Heat 3D, focused | Complete call | 9.428× | 0.944× | +898.59% |
| Heat 3D, integration | Complete call | 9.477× | 0.965× | +881.60% |
| Optimization geometric mean | Complete call | 2.229× | 1.932× | +15.37% |
| Heat 3D, focused | Compiled entry | 9.532× | 0.923× | +932.24% |
| Heat 3D, integration | Compiled entry | 9.524× | 0.909× | +947.87% |
| Optimization geometric mean | Compiled entry | 2.239× | 1.917× | +16.80% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 4/15 | 4/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

Heat 3D is the sole changed Object and crosses parity at both boundaries in the focused and integration comparisons. All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler’s output bits.

Extra checks exercise alternate moduli, zero and overflowing domains, aliases, signed zeros, NaNs, cancellation and bounded allocation behavior. Each timed stage uses 24 balanced observations per program per arm.
