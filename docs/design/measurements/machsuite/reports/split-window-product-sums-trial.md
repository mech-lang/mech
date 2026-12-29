# Split checked integer window product sums

Compared d9f0ce5388 and 99ae28e7f0 with strict Clang 23.1.4 C on Apple M3.

The proof splits each long checked integer product sum into two independent chains. This shortens the reached arithmetic dependency from nine operations to six. The loop already has six independent output accumulators and now issues six additional vector adds per group of 24 results. Loads and stack operands stay flat. All six primary and twelve alternate comparisons lack a confirmed gain. At 0x2e00, small complete calls lose 12.8% and stock entry loses 3.7%. Both intervals exclude zero. Numerical and entry addresses match. The measurements establish the extra arithmetic and losses. The effect of the instruction mix on throughput remains unresolved. The published compiler retains paired stores. The holdout stayed closed.

The optimization set has 30 cases with small, stock and large inputs. Each case and boundary has 48 balanced matched blocks. All 628 focused tests, the new split-product bound test, 1,544 exact linked recovery calls and 30 original and decoded results passed. The compiled native helpers and public entry symbols are at matched addresses in each compared pair.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 1.915× → 1.877× | +2.0% | 2.512× → 2.678× | -6.2% |
| MD Grid, small | 2.128× → 1.872× | +13.6% | 1.894× → 1.927× | -1.7% |
| SpMV ELLPACK, stock | 1.970× → 1.871× | +5.3% | 2.327× → 2.755× | -15.5% |
| SpMV CRS, stock | 2.034× → 1.760× | +15.6% | 1.487× → 1.303× | +14.2% |
| SpMV CRS, small | 1.567× → 1.589× | -1.4% | 1.950× → 1.967× | -0.9% |
| MD KNN, small | 1.522× → 1.503× | +1.3% | 1.385× → 1.400× | -1.0% |
| SpMV ELLPACK, small | 1.603× → 1.494× | +7.3% | 1.688× → 1.703× | -0.9% |
| Radix Sort, small | 1.492× → 1.464× | +1.9% | 1.464× → 1.448× | +1.1% |
| SpMV CRS, large | 1.522× → 1.398× | +8.9% | 1.702× → 1.801× | -5.5% |
| Stencil 2D, large | 1.495× → 1.388× | +7.7% | 1.621× → 1.613× | +0.5% |
| MD Grid, stock | 1.371× → 1.380× | -0.6% | 1.362× → 1.323× | +3.0% |
| Needleman–Wunsch, small | 1.298× → 1.359× | -4.5% | 1.470× → 1.554× | -5.4% |
| SpMV ELLPACK, large | 1.371× → 1.352× | +1.5% | 1.646× → 1.800× | -8.6% |
| Radix Sort, large | 1.315× → 1.317× | -0.2% | 1.328× → 1.328× | 0.0% |
| Stencil 3D, large | 1.277× → 1.313× | -2.7% | 1.345× → 1.276× | +5.4% |
| Merge Sort, small | 1.186× → 1.223× | -3.0% | 1.106× → 1.123× | -1.5% |
| MD Grid, large | 1.224× → 1.220× | +0.4% | 1.188× → 1.196× | -0.7% |
| Radix Sort, stock | 1.193× → 1.210× | -1.4% | 1.220× → 1.228× | -0.6% |
| Backprop, small | 1.072× → 1.072× | 0.0% | 1.059× → 1.057× | +0.2% |
| Backprop, stock | 1.033× → 1.042× | -0.9% | 1.032× → 1.029× | +0.3% |
| Backprop, large | 1.020× → 1.019× | +0.2% | 1.027× → 1.035× | -0.8% |
| Stencil 2D, small | 1.051× → 0.983× | +6.9% | 2.549× → 2.325× | +9.7% |
| MD KNN, stock | 0.924× → 0.931× | -0.7% | 0.981× → 0.997× | -1.7% |
| Stencil 3D, small | 0.862× → 0.924× | -6.7% | 1.220× → 1.171× | +4.2% |
| MD KNN, large | 0.888× → 0.884× ✓ | +0.5% | 0.762× → 0.766× ✓ | -0.5% |
| Merge Sort, stock | 0.841× → 0.848× ✓ | -0.8% | 0.826× → 0.819× ✓ | +0.8% |
| Merge Sort, large | 0.788× → 0.791× ✓ | -0.3% | 0.789× → 0.791× ✓ | -0.3% |
| Stencil 3D, stock | 0.781× → 0.786× ✓ | -0.6% | 0.750× → 0.718× ✓ | +4.5% |
| Needleman–Wunsch, stock | 0.541× → 0.548× ✓ | -1.2% | 0.646× → 0.655× ✓ | -1.3% |
| Needleman–Wunsch, large | 0.453× → 0.454× ✓ | -0.2% | 0.474× → 0.467× ✓ | +1.4% |

## Native instructions

| Case | Previous → new instructions | Previous → new arithmetic chain | Vector loads | Stack operands |
| --- | ---: | ---: | ---: | ---: |
| stencil2d/small | 101 → 107 | 9 → 6 | 15 | 0 |
| stencil2d/stock | 105 → 111 | 9 → 6 | 15 | 0 |
| stencil2d/large | 109 → 115 | 9 → 6 | 15 | 0 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stencil2d/small | Complete call | +6.9% (-8.3% to +26.1%) | -12.8% (-23.8% to -1.6%) | +0.8% (-10.6% to +14.4%) |
| stencil2d/small | Compiled entry | +9.7% (-1.0% to +19.3%) | +9.4% (-8.3% to +28.4%) | -8.5% (-23.2% to +1.9%) |
| stencil2d/stock | Complete call | +2.0% (-12.5% to +9.0%) | -3.4% (-6.3% to +0.3%) | -3.6% (-5.8% to +0.6%) |
| stencil2d/stock | Compiled entry | -6.2% (-10.0% to +9.4%) | -3.7% (-6.5% to -0.6%) | -1.3% (-4.9% to +1.0%) |
| stencil2d/large | Complete call | +7.7% (-5.3% to +17.1%) | -1.1% (-6.2% to +3.7%) | -0.6% (-9.1% to +7.4%) |
| stencil2d/large | Compiled entry | +0.5% (-6.0% to +9.3%) | -10.7% (-20.6% to +1.7%) | +0.6% (-5.6% to +8.5%) |
