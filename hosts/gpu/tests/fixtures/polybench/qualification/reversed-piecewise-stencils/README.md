# Lower compound boundary predicates to independent cell windows

The compiler splits conjunctions and disjunctions of total unsigned coordinate comparisons into disjoint windows. Each window retains the source arm and the original floating-point expression. The existing affine cell path validates its reached spans, then packs independent cells. A staged private vector can consume the exact same cell from its current destination, including when a rank-one transpose preserves physical order. On a failed check the phase discards unpublished writes and replays the checked source.

The FDTD phase writes its third stencil directly into its private bank. ADI and Jacobi 2D move the boundary predicates and affine index checks out of the cells of their existing map kernels. Jacobi 2D still makes forty payload requests. Its complete compiled entry grows from 12,284 to 78,360 bytes because the regions have separate emitted bodies.

| Boundary | Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Complete call | ADI | 20.299× | 11.033× | +83.99% |
| Complete call | Jacobi 1D | 7.414× | 6.597× | +12.38% |
| Complete call | Jacobi 2D | 15.582× | 5.237× | +197.51% |
| Complete call | FDTD 2D | 6.764× | 3.695× | +83.06% |
| Complete call | Optimization geometric mean | 3.896× | 3.329× | +17.01% |
| Compiled entry | ADI | 20.558× | 11.374× | +80.75% |
| Compiled entry | Jacobi 1D | 6.735× | 6.554× | +2.77% |
| Compiled entry | Jacobi 2D | 14.416× | 5.116× | +181.80% |
| Compiled entry | FDTD 2D | 6.745× | 3.736× | +80.54% |
| Compiled entry | Optimization geometric mean | 4.008× | 3.417× | +17.29% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 2/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

The Jacobi 1D compiled-entry results straddle zero across the two trials. The complete calls improve in both. The parity holdout has no new timing samples. Each complete or entry result uses 24 balanced observations per program per arm.

All thirty original and decoded programs pass the strict C output checks and match the preceding compiler bit for bit. Edge checks for the four changed optimization programs preserve input loans, output words, error status and origin, and source allocation behavior under bounded storage. Decompress the observations in their stage directories to recompute the ratios with rows from scripts/report-polybench-boundaries.py.
