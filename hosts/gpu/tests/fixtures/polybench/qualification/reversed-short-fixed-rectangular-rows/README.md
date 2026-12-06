# Unroll short rows in fixed rectangular windows

The compiler derives direct offsets for independent row and column selectors over admitted matrix geometry. It expands each eligible short row into SIMD pairs and an exact scalar tail under a per-map code budget. Within a row, identical packed read spans share a load. The emitted outer loop advances one row at a time. Result validation continues before the private phase can publish.

Jacobi 2D reaches 1,120 interior rows and now issues 57 packed input loads per row, down from 70. FDTD 2D reaches 780 rows across its two admitted maps. Each emitted row has fourteen packed stores, one scalar store, and a single row backedge. Heat 3D also takes the path for eligible short windows. [Executed work](executed-work.json) · [FDTD profile](fdtd-2d-current-profile.json) · [Jacobi profile](jacobi-2d-current-profile.json)

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| fdtd-2d | Complete call | 2.644× | 2.148× | +23.07% |
| jacobi-2d | Complete call | 2.131× | 1.682× | +26.68% |
| heat-3d | Complete call | 0.955× | 0.909× | +5.08% |
| Optimization geometric mean | Complete call | 1.325× | 1.287× | +2.93% |
| fdtd-2d | Compiled entry | 2.661× | 2.162× | +23.13% |
| jacobi-2d | Compiled entry | 2.044× | 1.525× | +34.05% |
| heat-3d | Compiled entry | 0.911× | 0.903× | +0.94% |
| Optimization geometric mean | Compiled entry | 1.295× | 1.242× | +4.26% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

FDTD 2D and Jacobi 2D improved on both clocks in both focused runs and in the full suite. The full-suite Heat 3D complete-call improvement excludes zero. Its compiled-entry interval includes zero. The aggregate compiled-entry interval excludes zero and the complete-call interval includes zero. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All thirty programs pass strict C qualification and reproduce the preceding compiler's output bits in original and decoded form. Linked witnesses exercise 4-by-7 and 7-by-10 matrices, invariant axes, same-cell reads, odd and even row widths, alternate shapes, NaNs, signed zero, overflow, and bounded allocation denial. Additional phase witnesses cover each changed program. [Qualification](qualification.json) · [Alternate grids](alternate-grid-edges.json) · [FDTD and Jacobi phase checks](phase-edges.json) · [Heat phase checks](heat-edges.json)
