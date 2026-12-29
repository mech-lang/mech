# MD Grid grouped range comparisons experiment

Previous compiler ba8e89e32c and trial 657a08d65c against strict Clang 23.1.4 C on Apple M3.

All four changed primary comparisons regressed. Both fixed placements confirmed large compiled-entry losses.

All 30 optimization cases ran in 48 balanced matched blocks at both boundaries. All 628 focused tests, 192,000 direct input comparisons, 342 linked recovery comparisons, and original and decoded outputs for all 30 cases qualified. Only the stock and large MD Grid objects changed. The frozen holdout was left closed.

| Timing boundary | Previous Mech/C | Trial Mech/C | Speedup | Strict wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.168× | 1.186× | -1.5% | 8/30 |
| Compiled entry | 1.242× | 1.248× | -0.5% | 7/30 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.862× → 1.965× | -5.3% | 2.221× → 2.048× | +8.4% |
| MD Grid, small | 1.732× → 1.960× | -11.7% | 1.584× → 1.584× | 0.0% |
| Stencil 2D, stock | 1.945× → 1.921× | +1.3% | 2.491× → 2.508× | -0.7% |
| SpMV CRS, stock | 1.766× → 1.726× | +2.3% | 1.260× → 1.280× | -1.6% |
| SpMV CRS, small | 1.562× → 1.625× | -3.9% | 1.537× → 1.519× | +1.2% |
| Needleman–Wunsch, small | 1.561× → 1.539× | +1.4% | 1.744× → 1.760× | -0.9% |
| MD KNN, small | 1.478× → 1.507× | -1.9% | 1.238× → 1.223× | +1.3% |
| MD Grid, stock | 1.188× → 1.499× | -20.7% | 1.224× → 1.461× | -16.2% |
| Radix Sort, small | 1.497× → 1.470× | +1.9% | 1.452× → 1.457× | -0.4% |
| SpMV ELLPACK, small | 1.393× → 1.406× | -0.9% | 1.586× → 1.465× | +8.2% |
| Stencil 2D, large | 1.332× → 1.313× | +1.5% | 1.524× → 1.526× | -0.1% |
| Stencil 3D, large | 1.306× → 1.307× | -0.1% | 1.311× → 1.304× | +0.6% |
| MD Grid, large | 1.179× → 1.304× | -9.6% | 1.220× → 1.331× | -8.3% |
| Radix Sort, large | 1.298× → 1.299× | -0.1% | 1.331× → 1.328× | +0.2% |
| SpMV ELLPACK, large | 1.205× → 1.226× | -1.7% | 1.500× → 1.452× | +3.3% |
| Radix Sort, stock | 1.166× → 1.179× | -1.1% | 1.220× → 1.230× | -0.9% |
| Merge Sort, small | 1.150× → 1.141× | +0.8% | 1.082× → 1.081× | 0.0% |
| Backprop, small | 1.084× → 1.089× | -0.5% | 1.067× → 1.074× | -0.7% |
| SpMV CRS, large | 1.173× → 1.087× | +8.0% | 1.423× → 1.437× | -1.0% |
| Stencil 2D, small | 1.047× → 1.057× | -0.9% | 2.333× → 2.361× | -1.2% |
| Backprop, stock | 1.052× → 1.048× | +0.4% | 1.054× → 1.053× | +0.1% |
| Backprop, large | 1.043× → 1.043× | 0.0% | 1.044× → 1.041× | +0.3% |
| MD KNN, stock | 0.907× → 0.907× ✓ | 0.0% | 0.959× → 0.965× ✓ | -0.6% |
| Stencil 3D, small | 0.864× → 0.887× ✓ | -2.6% | 1.243× → 1.243× | 0.0% |
| MD KNN, large | 0.832× → 0.835× ✓ | -0.5% | 0.716× → 0.720× ✓ | -0.5% |
| Merge Sort, stock | 0.821× → 0.827× ✓ | -0.7% | 0.821× → 0.821× ✓ | 0.0% |
| Needleman–Wunsch, stock | 0.796× → 0.787× ✓ | +1.2% | 0.889× → 0.888× ✓ | +0.1% |
| Merge Sort, large | 0.785× → 0.786× ✓ | -0.1% | 0.769× → 0.769× ✓ | -0.1% |
| Stencil 3D, stock | 0.727× → 0.727× ✓ | 0.0% | 0.682× → 0.699× ✓ | -2.4% |
| Needleman–Wunsch, large | 0.693× → 0.684× ✓ | +1.3% | 0.789× → 0.796× ✓ | -0.8% |

## Grouped MD Grid range comparisons

A full initialized eight-member span combines four pair predicates before the numerical updates. If any pair is undecided, the existing checked pair and scalar fold starts at the original cursor and sums. The numerical updates preserve the original per-cell accumulation order.

| Size | Pair comparisons reduced to a branch before → after | Approved eight-member groups | Fallback groups |
| --- | ---: | ---: | ---: |
| Stock | 7,730 → 4,166 | 1,229 | 190 |
| Large | 28,215 → 14,959 | 4,539 | 582 |

The fixture census describes the source schedule. All linked instruction and timing audits remain independent.

All four changed primary placements and the two alternate entry positions per changed size and boundary were audited against the corresponding emitted loop bytes. Alternate results use separate observations.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Stock | Complete call | -20.7% (-22.7% to -7.8%) | -7.6% (-16.4% to 0.0%) | -4.5% (-13.2% to +5.8%) |
| Stock | Compiled entry | -16.2% (-21.3% to -0.9%) | -4.0% (-13.5% to +6.2%) | +2.0% (-13.0% to +7.4%) |
| Large | Complete call | -9.6% (-13.7% to -2.4%) | -7.7% (-11.0% to +0.2%) | -6.5% (-10.3% to +1.5%) |
| Large | Compiled entry | -8.3% (-16.6% to -5.9%) | -7.3% (-12.7% to -6.2%) | -6.8% (-9.3% to -5.5%) |
