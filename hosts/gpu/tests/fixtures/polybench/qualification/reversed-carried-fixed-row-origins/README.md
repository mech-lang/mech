# Carry admitted row addresses between fixed rows

Each varying input and output base is a loop-carried pointer. The exact row-window proof covers every reached coordinate and supplies its row stride. The emitter uses fixed displacements for cells within the row and updates the bases together at the row boundary.

Across one FDTD 2D call the reached loops remove 74,480 integer additions and 1,160 address multiplications. Jacobi 2D removes 77,280 integer additions and 1,120 address multiplications. The measured Jacobi 2D loops use four additions per row, down from 73. FDTD 2D and Jacobi 2D keep their ordered floating operations and their final stores. Heat 3D's eligible loops use six additions per row, down from 34, and its other windows use the existing traversal. [Executed work](executed-work.json) · [FDTD 2D profile](fdtd-current-profile.json) · [Jacobi 2D profile](jacobi-current-profile.json)

| Program | Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| FDTD 2D | Focused | Complete call | 1.614× | 1.501× | +7.50% |
| FDTD 2D | Focused | Compiled entry | 1.599× | 1.473× | +8.59% |
| FDTD 2D | Confirmation | Complete call | 1.599× | 1.524× | +4.94% |
| FDTD 2D | Confirmation | Compiled entry | 1.596× | 1.489× | +7.19% |
| FDTD 2D | First full suite | Complete call | 1.602× | 1.549× | +3.43% |
| FDTD 2D | First full suite | Compiled entry | 1.638× | 1.476× | +10.96% |
| FDTD 2D | Full repeat | Complete call | 1.597× | 1.519× | +5.10% |
| FDTD 2D | Full repeat | Compiled entry | 1.605× | 1.515× | +5.97% |
| Jacobi 2D | Focused | Complete call | 1.722× | 1.478× | +16.53% |
| Jacobi 2D | Focused | Compiled entry | 1.500× | 1.346× | +11.42% |
| Jacobi 2D | Confirmation | Complete call | 1.650× | 1.449× | +13.90% |
| Jacobi 2D | Confirmation | Compiled entry | 1.473× | 1.358× | +8.45% |
| Jacobi 2D | First full suite | Complete call | 1.638× | 1.527× | +7.30% |
| Jacobi 2D | First full suite | Compiled entry | 1.514× | 1.385× | +9.33% |
| Jacobi 2D | Full repeat | Complete call | 1.713× | 1.497× | +14.43% |
| Jacobi 2D | Full repeat | Compiled entry | 1.540× | 1.368× | +12.55% |
| Heat 3D | Focused | Complete call | 0.898× | 0.907× | -1.04% |
| Heat 3D | Focused | Compiled entry | 0.886× | 0.869× | +1.93% |
| Heat 3D | Confirmation | Complete call | 0.900× | 0.903× | -0.40% |
| Heat 3D | Confirmation | Compiled entry | 0.898× | 0.869× | +3.29% |
| Heat 3D | First full suite | Complete call | 0.917× | 0.920× | -0.25% |
| Heat 3D | First full suite | Compiled entry | 0.916× | 0.897× | +2.13% |
| Heat 3D | Full repeat | Complete call | 0.907× | 0.913× | -0.64% |
| Heat 3D | Full repeat | Compiled entry | 0.913× | 0.900× | +1.47% |
| Optimization geometric mean | Full repeat | Complete call | 1.208× | 1.206× | +0.21% |
| Optimization geometric mean | Full repeat | Compiled entry | 1.127× | 1.118× | +0.74% |

The full repeat confirms FDTD 2D and Jacobi 2D speedups on both clocks. Both aggregate intervals include zero. The changed Objects cover the three optimization programs above. [Matched measurements](scores.json)

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full suite | 8/15 | 7/15 | 7/15 |
| Optimization, full repeat | 8/15 | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

All 30 programs qualify against strict C and match their preceding outputs in both source forms. Independent 4-by-7 and 7-by-10 grids test fixed row offsets, scalar tails, additional input strides, signed zeros, nonfinite values and allocation denial. Linked phase checks cover each changed program. [Qualification](qualification.json) · [Alternate grids](alternate-grids.json) · [FDTD and Jacobi phase checks](phase-edges.json) · [Heat phase checks](heat-edges.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
