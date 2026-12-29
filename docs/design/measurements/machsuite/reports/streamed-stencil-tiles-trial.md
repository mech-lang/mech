# MachSuite streamed stencil tiles

The matched comparison uses `406cc3d11a` and `4068d37103` against strict Clang 23.1.4 C on Apple M3.

The full-height stripe schedule cut the issued grid and packed-buffer operands roughly in half. It slowed large Stencil 2D by 40.4% in complete calls and 41.0% in compiled entry. Both alternate matched entry and helper placements reproduced those losses. Stock also regressed in the primary run, and the small compiled-entry interval spanned zero. Byte-verified profiles show the generated rolling loops handled the measured inputs. The loss grows with input size. Test a row-bounded schedule to shorten the distance between accesses to adjacent columns.

The 30 optimization cases used all 48 scheduled matched blocks. The three Stencil 2D executables changed. All 628 release tests, 3,456 independent scalar comparisons, and 1,544 linked checks passed. Holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Upper bound below 1× |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.205× | 1.226× | -1.7% | 8/30 |
| Compiled entry | 1.262× | 1.295× | -2.5% | 7/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.075× → 2.474× | -16.1% | 2.521× → 2.974× | -15.3% |
| Stencil 2D, large | 1.296× → 2.174× | -40.4% | 1.501× → 2.544× | -41.0% |
| SpMV ELLPACK, stock | 2.653× → 2.049× | +29.4% | 2.921× → 2.921× | 0.0% |
| SpMV CRS, stock | 1.750× → 1.718× | +1.9% | 1.254× → 1.236× | +1.5% |
| SpMV ELLPACK, small | 1.589× → 1.713× | -7.2% | 1.517× → 1.549× | -2.1% |
| MD Grid, small | 1.864× → 1.697× | +9.8% | 1.689× → 2.022× | -16.5% |
| Needleman–Wunsch, small | 1.524× → 1.568× | -2.8% | 1.703× → 1.697× | +0.4% |
| SpMV CRS, small | 1.559× → 1.515× | +2.9% | 1.600× → 1.600× | 0.0% |
| MD Grid, stock | 1.351× → 1.477× | -8.5% | 1.258× → 1.261× | -0.2% |
| Radix Sort, small | 1.481× → 1.467× | +0.9% | 1.433× → 1.441× | -0.6% |
| MD KNN, small | 1.458× → 1.443× | +1.0% | 1.216× → 1.194× | +1.9% |
| MD Grid, large | 1.404× → 1.419× | -1.0% | 1.408× → 1.411× | -0.3% |
| SpMV ELLPACK, large | 1.239× → 1.337× | -7.3% | 1.470× → 1.524× | -3.6% |
| Stencil 3D, large | 1.316× → 1.306× | +0.8% | 1.296× → 1.299× | -0.2% |
| Radix Sort, large | 1.298× → 1.295× | +0.2% | 1.327× → 1.324× | +0.2% |
| Radix Sort, stock | 1.170× → 1.169× | +0.1% | 1.200× → 1.213× | -1.1% |
| Merge Sort, small | 1.136× → 1.150× | -1.3% | 1.095× → 1.053× | +3.9% |
| Stencil 2D, small | 1.115× → 1.144× | -2.6% | 2.487× → 2.359× | +5.4% |
| Backprop, small | 1.097× → 1.105× | -0.7% | 1.082× → 1.088× | -0.6% |
| SpMV CRS, large | 1.138× → 1.086× | +4.8% | 1.503× → 1.440× | +4.4% |
| Backprop, stock | 1.052× → 1.052× | 0.0% | 1.054× → 1.052× | +0.2% |
| Backprop, large | 1.043× → 1.044× | -0.1% | 1.044× → 1.045× | -0.1% |
| MD KNN, stock | 0.905× → 0.897× ✓ | +0.8% | 0.947× → 0.939× ✓ | +0.9% |
| Stencil 3D, small | 0.898× → 0.884× ✓ | +1.6% | 1.198× → 1.159× | +3.4% |
| MD KNN, large | 0.827× → 0.831× ✓ | -0.6% | 0.734× → 0.730× ✓ | +0.5% |
| Merge Sort, stock | 0.829× → 0.828× ✓ | +0.1% | 0.812× → 0.815× ✓ | -0.4% |
| Needleman–Wunsch, stock | 0.791× → 0.791× ✓ | 0.0% | 0.882× → 0.883× ✓ | -0.2% |
| Merge Sort, large | 0.776× → 0.778× ✓ | -0.3% | 0.770× → 0.774× ✓ | -0.5% |
| Stencil 3D, stock | 0.733× → 0.725× ✓ | +1.1% | 0.672× → 0.687× ✓ | -2.2% |
| Needleman–Wunsch, large | 0.691× → 0.691× ✓ | 0.0% | 0.797× → 0.797× ✓ | 0.0% |

## Emitted stencil work

The helper narrows the input of each column stripe as needed. Two preceding rows stay in registers, and the private result uses paired stores. The complete stencil output and the source range proof stay exact. If a tile fails the magnitude check, the ordinary checked path replays with the original source arrays.

Input and temporary memory operands count the issued read and write widths over the grid, excluding spills. The count includes the overlapping final stripe and describes instruction operands.

| Size | Input and packed-buffer operands | Packed helper bytes | Published group instructions per 24 outputs | Streamed group per 16 outputs |
| --- | ---: | ---: | ---: | ---: |
| Small | 39,306 → 20,160 | 1,896 → 1,880 | 119 | 103 |
| Stock | 164,096 → 81,920 | 1,932 → 1,512 | 123 | 101 |
| Large | 661,002 → 328,960 | 2,072 → 1,888 | 127 | 103 |

## Fixed placement diagnostics

Each measurement uses the same 48 matched blocks at its chosen addresses. The two alternate placements identify sensitivity apart from the primary links.

| Size | Boundary | Primary speedup and 95% interval | 0x2e00 | 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | -2.6% (-11.3% to +2.6%) | -3.6% (-12.8% to +1.9%) | +1.7% (-5.8% to +6.9%) |
| Small | Compiled entry | +5.4% (-2.1% to +13.5%) | -2.1% (-7.4% to +6.7%) | -11.6% (-15.2% to -4.4%) |
| Stock | Complete call | -16.1% (-19.6% to -13.9%) | -13.6% (-29.1% to +10.3%) | -11.0% (-22.5% to -6.9%) |
| Stock | Compiled entry | -15.3% (-17.4% to -13.0%) | -12.1% (-29.0% to +14.4%) | -16.1% (-28.2% to -10.8%) |
| Large | Complete call | -40.4% (-42.6% to -37.7%) | -42.2% (-43.1% to -40.5%) | -41.6% (-43.2% to -40.4%) |
| Large | Compiled entry | -41.0% (-42.6% to -37.6%) | -40.9% (-42.7% to -39.4%) | -42.3% (-43.7% to -41.2%) |
