# Paired output stores for widening integer windows

Compared 6093e48721 and 10808d5e7c with strict Clang 23.1.4 C on Apple M3.

Scope the paired addresses to two-pack results. The primary small 2D entry gain is 12.5 percent and its complete call improves at one alternate placement. Both small entry alternate intervals include zero. All stock and large 2D intervals include zero. Stock 3D complete loses 4.5 percent in the primary comparison, and each alternate interval includes zero. None of the three 3D cases shows a supported gain. The 3D loops remove four continuing instructions, while each main 2D loop removes eighteen. Retain the 2D schedule in a separate candidate and restore the original single-pack emitter. The holdout remained unopened.

The optimization set has 30 cases with small, stock and large inputs. Each case and boundary has 48 balanced matched blocks. All 628 focused tests, 1,544 exact linked recovery calls and 30 original and decoded results passed. The compiled native helpers and public entry symbols are at matched addresses in each compared pair.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.137× → 2.075× | +3.0% | 2.550× → 2.475× | +3.0% |
| SpMV CRS, stock | 1.854× → 2.040× | -9.1% | 1.243× → 1.271× | -2.2% |
| SpMV ELLPACK, stock | 1.975× → 2.008× | -1.7% | 2.269× → 2.639× | -14.0% |
| MD Grid, small | 1.879× → 1.962× | -4.2% | 1.752× → 1.537× | +14.0% |
| SpMV CRS, small | 1.621× → 1.712× | -5.3% | 1.642× → 1.589× | +3.4% |
| SpMV ELLPACK, small | 1.577× → 1.549× | +1.8% | 1.590× → 1.623× | -2.0% |
| Radix Sort, small | 1.489× → 1.489× | 0.0% | 1.457× → 1.455× | +0.1% |
| MD KNN, small | 1.465× → 1.465× | 0.0% | 1.246× → 1.292× | -3.6% |
| MD Grid, stock | 1.290× → 1.377× | -6.3% | 1.342× → 1.183× | +13.5% |
| Stencil 3D, large | 1.350× → 1.333× | +1.3% | 1.288× → 1.307× | -1.5% |
| Needleman–Wunsch, small | 1.293× → 1.333× | -3.0% | 1.336× → 1.385× | -3.5% |
| Radix Sort, large | 1.289× → 1.312× | -1.8% | 1.317× → 1.326× | -0.7% |
| Stencil 2D, large | 1.309× → 1.308× | +0.1% | 1.553× → 1.547× | +0.4% |
| SpMV ELLPACK, large | 1.240× → 1.281× | -3.2% | 1.453× → 1.387× | +4.8% |
| MD Grid, large | 1.225× → 1.239× | -1.1% | 1.212× → 1.228× | -1.3% |
| SpMV CRS, large | 1.165× → 1.179× | -1.2% | 1.414× → 1.524× | -7.3% |
| Radix Sort, stock | 1.174× → 1.175× | 0.0% | 1.214× → 1.221× | -0.6% |
| Merge Sort, small | 1.127× → 1.154× | -2.3% | 1.065× → 1.059× | +0.5% |
| Stencil 2D, small | 1.055× → 1.064× | -0.8% | 2.750× → 2.444× | +12.5% |
| Backprop, small | 1.071× → 1.064× | +0.6% | 1.056× → 1.065× | -0.8% |
| Backprop, stock | 1.033× → 1.034× | 0.0% | 1.033× → 1.031× | +0.2% |
| Backprop, large | 1.028× → 1.028× | 0.0% | 1.027× → 1.027× | 0.0% |
| MD KNN, stock | 0.904× → 0.914× ✓ | -1.0% | 0.952× → 0.966× ✓ | -1.5% |
| Stencil 3D, small | 0.870× → 0.870× ✓ | 0.0% | 1.263× → 1.381× | -8.6% |
| MD KNN, large | 0.823× → 0.839× ✓ | -2.0% | 0.728× → 0.743× ✓ | -2.0% |
| Merge Sort, stock | 0.834× → 0.831× ✓ | +0.3% | 0.800× → 0.806× ✓ | -0.6% |
| Merge Sort, large | 0.779× → 0.776× ✓ | +0.3% | 0.771× → 0.774× ✓ | -0.3% |
| Stencil 3D, stock | 0.737× → 0.771× ✓ | -4.5% | 0.693× → 0.702× ✓ | -1.2% |
| Needleman–Wunsch, stock | 0.531× → 0.538× ✓ | -1.4% | 0.591× → 0.595× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.441× → 0.439× ✓ | +0.4% | 0.449× → 0.451× ✓ | -0.6% |

## Native instructions

| Case | Previous → new instructions | Previous vector stores | New paired vector stores |
| --- | ---: | ---: | ---: |
| stencil2d/large | 127 → 109 | 12 | 6 |
| stencil2d/small | 119 → 101 | 12 | 6 |
| stencil2d/stock | 123 → 105 | 12 | 6 |
| stencil3d/large | 103 → 99 | 5 | 2 |
| stencil3d/small | 80 → 76 | 5 | 2 |
| stencil3d/stock | 83 → 79 | 5 | 2 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| stencil2d/small | Complete call | -0.8% (-6.8% to +9.4%) | -4.2% (-10.0% to +1.7%) | +9.7% (+2.5% to +18.7%) |
| stencil2d/small | Compiled entry | +12.5% (+4.4% to +19.5%) | +1.1% (-4.3% to +10.0%) | -8.3% (-15.2% to +3.5%) |
| stencil2d/stock | Complete call | +3.0% (-1.2% to +7.3%) | -1.7% (-4.9% to +4.2%) | -0.3% (-2.8% to +4.6%) |
| stencil2d/stock | Compiled entry | +3.0% (-0.7% to +6.2%) | -1.0% (-3.9% to +3.9%) | +2.3% (-0.9% to +7.2%) |
| stencil2d/large | Complete call | +0.1% (-1.8% to +2.2%) | +0.5% (-1.3% to +3.7%) | -1.2% (-2.6% to +2.6%) |
| stencil2d/large | Compiled entry | +0.4% (-2.7% to +2.1%) | +1.2% (-0.8% to +2.0%) | -0.3% (-1.9% to +1.1%) |
| stencil3d/small | Complete call | 0.0% (-7.3% to +10.0%) | +11.5% (-7.9% to +35.0%) | +8.1% (-18.6% to +33.4%) |
| stencil3d/small | Compiled entry | -8.6% (-14.4% to 0.0%) | +0.8% (-18.2% to +22.4%) | -0.7% (-27.2% to +28.0%) |
| stencil3d/stock | Complete call | -4.5% (-7.8% to -0.4%) | +0.4% (-2.8% to +4.3%) | +2.1% (-2.7% to +6.8%) |
| stencil3d/stock | Compiled entry | -1.2% (-3.9% to +1.4%) | +1.6% (-0.9% to +5.4%) | -0.5% (-3.7% to +3.5%) |
| stencil3d/large | Complete call | +1.3% (-4.1% to +6.9%) | 0.0% (-1.7% to +1.9%) | +0.4% (-2.2% to +2.8%) |
| stencil3d/large | Compiled entry | -1.5% (-3.1% to +2.1%) | -0.2% (-1.9% to +1.3%) | 0.0% (-1.3% to +2.0%) |
