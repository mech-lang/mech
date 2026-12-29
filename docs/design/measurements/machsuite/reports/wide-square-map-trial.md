# MachSuite eight-cell ordered map trial

Fresh matched comparison of `406cc3d11a` and `d5cf1bf9d3` against strict Clang 23.1.4 on Apple M3.

The eight-cell map slowed all six primary Backprop measurements by 1.5% to 3.3%. Both fixed entry placements kept the six point estimates negative. Matching the weight-update loop address still produced 1.3% to 3.0% losses. The same ordered arithmetic and unchanged loop bytes were verified in the linked controls. The root grows 680 bytes, the frame grows 96 bytes, and the continuing backedge has two branches per eight cells. The primary stock profile places 35.0% to 35.5% of samples in the eight-cell update against 36.1% in the four-cell update. The controls rule out a speedup from unrolling and do not separate the cost of the remaining schedule differences. Keep the published four-cell compiler.

The reached eight-cell Backprop weight-update loop uses 52 instructions, down from 60. Sharing addresses at offsets zero and 32 cuts address work. One carried-sum stack load and store replace two of each per eight cells. Each of the eight scalar additions consumes the same term in the same order, with the same floating-point multiplies and nonfinite publication checks. The steady loop executes 512 groups per example. Its savings are 4,096 instructions and 1,024 stack accesses per example before row setup and cleanup.

All 628 focused tests, 16,920 numerical comparisons, and 114 probes each for replay and publication passed. All 30 optimization cases qualified in both original and decoded form against strict Clang output. Only Backprop's three cases changed.

The frozen holdout stayed closed.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.200× | 1.212× | -1.0% | 8/30 |
| Compiled entry | 1.279× | 1.286× | -0.5% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.924× → 2.326× | -17.3% | 2.887× → 2.925× | -1.3% |
| SpMV CRS, stock | 1.970× → 1.963× | +0.4% | 1.278× → 1.259× | +1.5% |
| Stencil 2D, stock | 1.907× → 1.925× | -0.9% | 2.419× → 2.492× | -2.9% |
| MD Grid, small | 1.808× → 1.918× | -5.7% | 1.848× → 1.895× | -2.5% |
| SpMV ELLPACK, small | 1.593× → 1.556× | +2.4% | 1.767× → 1.833× | -3.6% |
| Needleman–Wunsch, small | 1.600× → 1.555× | +2.9% | 1.731× → 1.758× | -1.6% |
| MD KNN, small | 1.469× → 1.544× | -4.8% | 1.276× → 1.254× | +1.8% |
| SpMV CRS, small | 1.568× → 1.541× | +1.7% | 1.597× → 1.632× | -2.1% |
| Radix Sort, small | 1.485× → 1.512× | -1.8% | 1.448× → 1.454× | -0.5% |
| MD Grid, stock | 1.381× → 1.448× | -4.6% | 1.351× → 1.429× | -5.4% |
| MD Grid, large | 1.426× → 1.428× | -0.2% | 1.417× → 1.407× | +0.7% |
| Stencil 2D, large | 1.338× → 1.318× | +1.6% | 1.572× → 1.560× | +0.8% |
| Stencil 3D, large | 1.292× → 1.311× | -1.5% | 1.301× → 1.324× | -1.8% |
| Radix Sort, large | 1.300× → 1.296× | +0.4% | 1.328× → 1.334× | -0.4% |
| SpMV ELLPACK, large | 1.248× → 1.232× | +1.2% | 1.449× → 1.449× | 0.0% |
| Radix Sort, stock | 1.179× → 1.176× | +0.3% | 1.227× → 1.217× | +0.8% |
| SpMV CRS, large | 1.282× → 1.172× | +9.4% | 1.588× → 1.534× | +3.5% |
| Merge Sort, small | 1.171× → 1.171× | 0.0% | 1.097× → 1.088× | +0.8% |
| Backprop, small | 1.102× → 1.125× | -2.1% | 1.091× → 1.108× | -1.5% |
| Stencil 2D, small | 1.064× → 1.073× | -0.8% | 2.095× → 2.096× | -0.1% |
| Backprop, stock | 1.051× → 1.070× | -1.8% | 1.055× → 1.075× | -1.9% |
| Backprop, large | 1.044× → 1.064× | -1.9% | 1.046× → 1.081× | -3.3% |
| MD KNN, stock | 0.875× → 0.910× ✓ | -3.8% | 0.980× → 0.978× | +0.3% |
| MD KNN, large | 0.826× → 0.863× ✓ | -4.2% | 0.748× → 0.746× ✓ | +0.3% |
| Merge Sort, stock | 0.835× → 0.837× ✓ | -0.3% | 0.813× → 0.813× ✓ | +0.1% |
| Stencil 3D, small | 0.876× → 0.828× ✓ | +5.8% | 1.208× → 1.169× | +3.3% |
| Needleman–Wunsch, stock | 0.777× → 0.781× ✓ | -0.6% | 0.865× → 0.875× ✓ | -1.2% |
| Merge Sort, large | 0.782× → 0.778× ✓ | +0.5% | 0.776× → 0.775× ✓ | +0.1% |
| Stencil 3D, stock | 0.738× → 0.754× ✓ | -2.1% | 0.686× → 0.686× ✓ | 0.0% |
| Needleman–Wunsch, large | 0.694× → 0.694× ✓ | +0.1% | 0.801× → 0.801× ✓ | 0.0% |

## Fixed placement diagnostics

Each estimate uses its own fixed schedule of 48 matched blocks. The alternate placements measure location sensitivity. The primary and alternate observations stay separate.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -2.1% (-5.4% to -1.1%) | -1.8% (-3.2% to -0.7%) | -2.6% (-3.6% to -0.3%) |
| Small | Compiled entry | -1.5% (-2.4% to -0.5%) | -1.0% (-2.3% to -0.0%) | -0.5% (-2.3% to +1.0%) |
| Stock | Complete call | -1.8% (-2.2% to -1.4%) | -2.0% (-2.3% to -1.6%) | -1.6% (-2.2% to -1.1%) |
| Stock | Compiled entry | -1.9% (-2.4% to -0.9%) | -1.9% (-2.2% to -1.4%) | -1.8% (-2.1% to -0.9%) |
| Large | Complete call | -1.9% (-2.1% to -1.6%) | -1.9% (-2.2% to -1.7%) | -1.2% (-1.6% to -0.8%) |
| Large | Compiled entry | -3.3% (-3.4% to -2.8%) | -1.9% (-2.2% to -1.7%) | -1.7% (-2.0% to -1.2%) |

## Matched hot-loop address

The diagnostic link puts the first instruction of the weight-update loop at the same address in both executables. The trial link uses a lower Mach-O text alignment field. Both running instruction sequences were verified byte for byte against the original compiler outputs. The six ratios use 48 separate matched blocks each.

| Size | Boundary | Previous Mech/C | Trial Mech/C | Speedup | 95% speedup interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | 1.097× | 1.113× | -1.5% | -2.2% to -0.7% |
| Small | Compiled entry | 1.095× | 1.110× | -1.3% | -2.5% to -0.7% |
| Stock | Complete call | 1.039× | 1.066× | -2.5% | -3.6% to -0.7% |
| Stock | Compiled entry | 1.033× | 1.064× | -3.0% | -3.9% to -1.0% |
| Large | Complete call | 1.042× | 1.063× | -2.0% | -2.7% to -1.3% |
| Large | Compiled entry | 1.040× | 1.057× | -1.6% | -2.5% to -1.0% |
