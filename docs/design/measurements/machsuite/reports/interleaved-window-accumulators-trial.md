# Independent accumulator scheduling in integer windows

Compared ce6b15b845 and 3d66481ef4 with strict Clang 23.1.4 C on Apple M3.

Keep the published compiler. The compiler interleaves the two independent ordered chains, reducing the longest run of products at one accumulator from nine to two. All six primary speedup intervals include zero. Small compiled entry loses 7.5% at 0x2e00 with a paired interval of −12.8% to −1.2%. The 30-case strict parity count is seven on both arms. The holdout stayed closed.

All 30 small, stock and large optimization cases match exact C outputs in original and decoded forms. All 628 focused compiler tests, 576 independently checked signed-coefficient calls and 1,544 linked success and replay calls passed. Only the three Stencil 2D objects changed. Both boundaries have 48 matched blocks per case. The two fixed-address comparisons remain separate.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.603× → 2.481× | +4.9% | 1.420× → 1.482× | -4.2% |
| Stencil 2D, stock | 2.152× → 2.107× | +2.1% | 2.459× → 2.435× | +1.0% |
| SpMV CRS, stock | 1.935× → 1.797× | +7.7% | 1.320× → 1.360× | -2.9% |
| SpMV ELLPACK, small | 1.800× → 1.743× | +3.3% | 1.666× → 1.766× | -5.7% |
| SpMV CRS, small | 1.621× → 1.697× | -4.4% | 1.604× → 1.621× | -1.0% |
| MD Grid, small | 1.729× → 1.569× | +10.2% | 1.373× → 1.412× | -2.7% |
| Radix Sort, small | 1.515× → 1.502× | +0.9% | 1.458× → 1.446× | +0.8% |
| MD KNN, small | 1.528× → 1.485× | +2.9% | 1.277× → 1.285× | -0.6% |
| SpMV ELLPACK, large | 1.310× → 1.380× | -5.1% | 1.541× → 1.488× | +3.6% |
| Stencil 3D, large | 1.342× → 1.331× | +0.9% | 1.334× → 1.322× | +0.9% |
| Stencil 2D, large | 1.322× → 1.321× | +0.1% | 1.547× → 1.572× | -1.6% |
| Radix Sort, large | 1.291× → 1.310× | -1.5% | 1.316× → 1.323× | -0.5% |
| Needleman–Wunsch, small | 1.284× → 1.295× | -0.9% | 1.403× → 1.370× | +2.4% |
| MD Grid, stock | 1.291× → 1.286× | +0.4% | 1.262× → 1.256× | +0.5% |
| SpMV CRS, large | 1.161× → 1.213× | -4.3% | 1.569× → 1.445× | +8.6% |
| Radix Sort, stock | 1.190× → 1.188× | +0.2% | 1.221× → 1.216× | +0.4% |
| Merge Sort, small | 1.168× → 1.182× | -1.2% | 1.077× → 1.106× | -2.7% |
| Stencil 2D, small | 1.115× → 1.143× | -2.5% | 2.423× → 2.370× | +2.2% |
| MD Grid, large | 1.093× → 1.086× | +0.6% | 1.090× → 1.095× | -0.5% |
| Backprop, small | 1.074× → 1.072× | +0.1% | 1.067× → 1.065× | +0.1% |
| Backprop, stock | 1.037× → 1.034× | +0.3% | 1.029× → 1.032× | -0.2% |
| Backprop, large | 1.030× → 1.030× | 0.0% | 1.028× → 1.028× | 0.0% |
| MD KNN, stock | 0.918× → 0.933× ✓ | -1.5% | 0.960× → 0.952× ✓ | +0.9% |
| Stencil 3D, small | 0.903× → 0.889× ✓ | +1.7% | 1.243× → 1.243× | -0.1% |
| MD KNN, large | 0.836× → 0.837× ✓ | -0.1% | 0.742× → 0.737× ✓ | +0.7% |
| Merge Sort, stock | 0.839× → 0.833× ✓ | +0.7% | 0.818× → 0.823× ✓ | -0.6% |
| Merge Sort, large | 0.780× → 0.781× ✓ | -0.1% | 0.774× → 0.775× ✓ | -0.1% |
| Stencil 3D, stock | 0.740× → 0.738× ✓ | +0.2% | 0.672× → 0.682× ✓ | -1.5% |
| Needleman–Wunsch, stock | 0.552× → 0.543× ✓ | +1.8% | 0.607× → 0.612× ✓ | -0.8% |
| Needleman–Wunsch, large | 0.440× → 0.438× ✓ | +0.5% | 0.461× → 0.459× ✓ | +0.3% |

## Reached numerical loops

| Case | Consecutive products on one accumulator | Instructions | Vector loads | Stack operands |
| --- | ---: | ---: | ---: | ---: |
| stencil2d/large | 9 → 2 | 109 → 109 | 15 → 15 | 0 → 0 |
| stencil2d/small | 9 → 2 | 101 → 101 | 15 → 15 | 0 → 0 |
| stencil2d/stock | 9 → 2 | 105 → 105 | 15 → 15 | 0 → 0 |

The numerical helper and program entry addresses match within each pair at each placement. The linked helper instruction words match the object.

## Fixed-address speedup intervals

| Case | Boundary | Primary | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stencil2d/large | Complete call | +0.1% (-1.8% to +1.9%) | -0.5% (-2.1% to +1.9%) | +1.3% (-2.3% to +4.2%) |
| stencil2d/large | Compiled entry | -1.6% (-3.2% to +2.2%) | +0.1% (-1.9% to +2.2%) | +0.1% (-1.1% to +1.8%) |
| stencil2d/small | Complete call | -2.5% (-10.7% to +4.3%) | -9.3% (-12.6% to +2.5%) | -6.6% (-10.0% to +0.8%) |
| stencil2d/small | Compiled entry | +2.2% (-6.5% to +8.0%) | -7.5% (-12.8% to -1.2%) | -4.2% (-10.1% to +2.2%) |
| stencil2d/stock | Complete call | +2.1% (-3.2% to +5.7%) | -3.2% (-5.7% to 0.0%) | -0.6% (-5.1% to +4.2%) |
| stencil2d/stock | Compiled entry | +1.0% (-4.5% to +6.2%) | +1.7% (-2.0% to +4.5%) | +0.3% (-3.7% to +5.9%) |
