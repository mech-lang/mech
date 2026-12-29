# MachSuite cache-sized stencil row bands

The matched comparison uses `406cc3d11a` and `7c50e6e250` against strict Clang 23.1.4 C on Apple M3.

The cache-sized row bands preserved the streamed arithmetic and reduced grid and temporary operand widths by 47% on stock and 43% on large. The fresh matched estimates remained slower at both sizes and boundaries. Stock compiled entry moved from 2.419× to 3.032× C (−20.2%) and large from 1.555× to 1.930× C (−19.4%). Both alternate placements confirmed the losses. The small executable was identical to the published binary. Restore the published helper and retain both architectural experiments as measured evidence.

The 30 optimization cases used all 48 scheduled matched blocks. Only the stock and large Stencil 2D executables changed. All 628 release tests, 3,456 independent scalar comparisons, and 1,544 linked checks passed. Holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.232× | 1.235× | -0.2% | 8/30 |
| Compiled entry | 1.274× | 1.304× | -2.2% | 6/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.023× → 2.500× | -19.1% | 2.419× → 3.032× | -20.2% |
| SpMV ELLPACK, stock | 2.650× → 2.277× | +16.4% | 2.837× → 2.973× | -4.6% |
| MD Grid, small | 1.842× → 1.970× | -6.5% | 1.921× → 1.956× | -1.8% |
| SpMV CRS, stock | 1.922× → 1.752× | +9.8% | 1.214× → 1.259× | -3.5% |
| SpMV ELLPACK, small | 1.650× → 1.638× | +0.8% | 1.629× → 1.677× | -2.9% |
| Stencil 2D, large | 1.315× → 1.628× | -19.2% | 1.555× → 1.930× | -19.4% |
| Needleman–Wunsch, small | 1.614× → 1.557× | +3.6% | 1.779× → 1.776× | +0.2% |
| SpMV CRS, small | 1.594× → 1.554× | +2.6% | 1.550× → 1.534× | +1.1% |
| MD KNN, small | 1.499× → 1.548× | -3.1% | 1.273× → 1.318× | -3.4% |
| MD Grid, stock | 1.530× → 1.513× | +1.2% | 1.353× → 1.482× | -8.7% |
| Radix Sort, small | 1.487× → 1.477× | +0.7% | 1.443× → 1.473× | -2.0% |
| MD Grid, large | 1.423× → 1.401× | +1.5% | 1.406× → 1.409× | -0.3% |
| SpMV ELLPACK, large | 1.414× → 1.387× | +1.9% | 1.543× → 1.508× | +2.3% |
| Stencil 3D, large | 1.292× → 1.307× | -1.1% | 1.344× → 1.306× | +2.9% |
| Radix Sort, large | 1.311× → 1.301× | +0.8% | 1.323× → 1.321× | +0.1% |
| SpMV CRS, large | 1.284× → 1.248× | +2.9% | 1.599× → 1.533× | +4.3% |
| Merge Sort, small | 1.187× → 1.190× | -0.2% | 1.079× → 1.106× | -2.4% |
| Radix Sort, stock | 1.191× → 1.188× | +0.3% | 1.226× → 1.227× | 0.0% |
| Backprop, small | 1.098× → 1.102× | -0.4% | 1.091× → 1.097× | -0.6% |
| Backprop, stock | 1.053× → 1.058× | -0.5% | 1.054× → 1.057× | -0.3% |
| Backprop, large | 1.044× → 1.043× | 0.0% | 1.046× → 1.044× | +0.2% |
| Stencil 2D, small | 1.043× → 1.026× | +1.7% | 2.202× → 2.200× | +0.1% |
| MD KNN, stock | 0.891× → 0.891× ✓ | 0.0% | 0.970× → 0.962× | +0.9% |
| MD KNN, large | 0.868× → 0.861× ✓ | +0.8% | 0.742× → 0.737× ✓ | +0.7% |
| Stencil 3D, small | 0.873× → 0.859× ✓ | +1.7% | 1.101× → 1.125× | -2.2% |
| Merge Sort, stock | 0.843× → 0.844× ✓ | -0.1% | 0.814× → 0.818× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.805× → 0.798× ✓ | +1.0% | 0.882× → 0.882× ✓ | +0.1% |
| Merge Sort, large | 0.782× → 0.780× ✓ | +0.2% | 0.774× → 0.775× ✓ | 0.0% |
| Stencil 3D, stock | 0.754× → 0.743× ✓ | +1.5% | 0.684× → 0.704× ✓ | -2.8% |
| Needleman–Wunsch, large | 0.690× → 0.689× ✓ | +0.1% | 0.794× → 0.793× ✓ | +0.1% |

## Emitted stencil work

The helper narrows successive column stripes inside a cache-sized row band. Two preceding rows stay in registers, and the private result uses paired stores. The complete stencil output and the source range proof stay exact. If a tile fails the magnitude check, the ordinary checked path replays with the original source arrays.

Input and temporary memory operands count the issued read and write widths over the grid, excluding spills. The count includes the overlapping final stripe and describes instruction operands.

| Size | Input and packed-buffer operands | Packed helper bytes | Published group instructions per 24 outputs | Streamed group per 16 outputs | Rows per band |
| --- | ---: | ---: | ---: | ---: | ---: |
| Small | 39,306 → 39,306 | 1,896 → 1,896 | 119 | — | — |
| Stock | 164,096 → 87,040 | 1,932 → 2,792 | 123 | 101 | 30 |
| Large | 661,002 → 375,040 | 2,072 → 3,180 | 127 | 102 | 14 |

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Stock | Complete call | -19.1% (-23.8% to -15.6%) | -18.5% (-24.3% to -12.9%) | -16.8% (-23.5% to -14.7%) |
| Stock | Compiled entry | -20.2% (-24.1% to -13.0%) | -21.2% (-25.7% to -15.9%) | -20.3% (-24.3% to -15.4%) |
| Large | Complete call | -19.2% (-20.9% to -16.5%) | -19.8% (-23.2% to -16.6%) | -19.1% (-20.9% to -17.3%) |
| Large | Compiled entry | -19.4% (-23.2% to -17.0%) | -19.2% (-21.3% to -17.8%) | -19.9% (-22.6% to -17.6%) |
