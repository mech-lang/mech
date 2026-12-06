# Stage indexed writes and simultaneous rectangular maps in one private phase

A complete tagged recurrence can carry a fixed matrix through both scalar indexed writes and a simultaneous rectangular replacement map. The original owner stays live until the checked phase completes. A miss releases unpublished results and replays the source. Bounded heaps retain their established allocation path. Flat reflected maps keep their existing first-change path.

The mask proof now resolves eager Boolean combinations once each predicate has a known outcome. LU and LUDCMP compute their selected upper row into scratch and copy back only the selected cells. The indexed lower updates stay in the same private factor bank. LU makes 1 payload request in place of 1,960, and LUDCMP makes 3 in place of 1,962. The runtime copy counter goes from 1,164,800 B to zero for LU and from 1,165,440 B to 640 B for LUDCMP. The staged seed and selected stores remain in generated code.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| FDTD 2D | Complete call | 3.699× | 3.613× | +2.39% |
| LU | Complete call | 23.616× | 3.043× | +676.19% |
| LUDCMP | Complete call | 21.433× | 2.929× | +631.77% |
| Optimization geometric mean | Complete call | 3.347× | 2.565× | +30.48% |
| FDTD 2D | Compiled entry | 3.741× | 3.577× | +4.56% |
| LU | Compiled entry | 24.382× | 3.158× | +672.15% |
| LUDCMP | Compiled entry | 23.467× | 3.143× | +646.63% |
| Optimization geometric mean | Compiled entry | 3.366× | 2.575× | +30.68% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 2/15 | 2/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

LU and LUDCMP improve in both the focused and integration comparisons. Trisolv measures 0.972× C for the previous complete call and 1.056× C for the current complete call with identical compiler Objects.

All thirty original and decoded programs match the preceding compiler bit for bit and pass strict C output qualification. The edge receipts compare signed zeros, NaNs, cancellation, altered trip counts, aliases, invalid geometry and bounded allocation behavior. Durbin also passes the bounded regression check. Timed comparisons use 24 balanced observations per program per arm. The parity holdout has no new timing samples.
