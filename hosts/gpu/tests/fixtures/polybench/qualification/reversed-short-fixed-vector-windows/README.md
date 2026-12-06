# Unroll short fixed vector windows

A fixed vector window can emit direct displacements when every selected checked index evaluates at compile time against admitted bank geometry. Contiguous cell pairs use the affine SIMD evaluator. Identical reads from an immutable bank reuse the previous load within the window. A source-derived node budget limits code growth.

Jacobi 1D reaches forty half-steps, each with fourteen packed outputs. Its three overlapping read streams now need 29 packed loads per half-step, down from 42. The two emitted numerical bodies use straight-line SIMD and validate every result before publication. The compiled phase grows from 3,256 B to 3,808 B. Each invocation still requests one 240 B payload. [Executed work](executed-work.json) · [Previous profile](previous-profile.json) · [Current profile](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 1D, focused | Complete call | 3.459× | 2.958× | +16.94% |
| Jacobi 1D, confirmation | Complete call | 3.721× | 3.313× | +12.33% |
| Jacobi 1D, integration | Complete call | 3.347× | 3.147× | +6.32% |
| Jacobi 1D, integration-repeat | Complete call | 3.598× | 3.297× | +9.13% |
| Optimization geometric mean, repeat | Complete call | 1.344× | 1.351× | -0.54% |
| Jacobi 1D, focused | Compiled entry | 2.376× | 2.084× | +13.96% |
| Jacobi 1D, confirmation | Compiled entry | 2.174× | 2.086× | +4.20% |
| Jacobi 1D, integration | Compiled entry | 2.475× | 2.191× | +12.99% |
| Jacobi 1D, integration-repeat | Compiled entry | 2.362× | 2.135× | +10.62% |
| Optimization geometric mean, repeat | Compiled entry | 1.277× | 1.247× | +2.41% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, first full run | 7/15 | 7/15 |
| Switched optimization set, full repeat | 8/15 | 8/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

Jacobi 1D is the sole changed Object. Both full complete-call intervals for Jacobi 1D include zero. The first complete-call suite has an identical SYMM worker cross from 0.819× to 1.012× C. Both full-set intervals include zero for both clocks. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All thirty programs pass strict C qualification and reproduce the preceding compiler's output bits in original and decoded form. Linked witnesses also cover a 9-cell column and a 16-cell row, a scalar tail, invariant reads, alternate selector bounds, signed zero, NaNs, overflow, and bounded allocation denial. The source and decoded output bits, statuses and allocation counters match the preceding compiler. [Qualification](qualification.json) · [Alternate vector checks](alternate-vector-edges.json) · [Phase edge checks](phase-edges.json)
