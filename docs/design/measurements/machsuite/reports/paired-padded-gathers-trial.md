# MachSuite paired ELLPACK padded gathers

Previous compiler 406cc3d11a and trial 2d136cbf04 against strict Clang 23.1.4 C on Apple M3.

The primary comparison showed a small compiled-entry loss and a stock complete-call loss. Stock improved at one alternate address and lost or remained inconclusive at the others. The trial stays archived.

All 30 optimization cases ran 48 matched blocks at both boundaries. Two ELLPACK cases changed objects. All 628 focused tests, 152,712 direct input comparisons in 70 forms, and 1,356 linked recovery checks passed. The holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Strict parity count |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.201× | 1.200× | +0.1% | 8/30 |
| Compiled entry | 1.283× | 1.290× | -0.6% | 6/30 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.710× → 2.166× | -21.1% | 1.795× → 1.931× | -7.1% |
| MD Grid, small | 1.946× → 1.967× | -1.1% | 1.927× → 1.908× | +1.0% |
| Stencil 2D, stock | 1.849× → 1.872× | -1.2% | 2.464× → 2.448× | +0.7% |
| SpMV CRS, stock | 1.718× → 1.730× | -0.7% | 1.228× → 1.455× | -15.6% |
| Needleman–Wunsch, small | 1.640× → 1.575× | +4.1% | 1.825× → 1.837× | -0.7% |
| SpMV CRS, small | 1.594× → 1.567× | +1.7% | 1.817× → 1.716× | +5.8% |
| SpMV ELLPACK, small | 1.580× → 1.527× | +3.5% | 1.580× → 1.710× | -7.6% |
| Radix Sort, small | 1.471× → 1.495× | -1.6% | 1.486× → 1.454× | +2.2% |
| MD Grid, stock | 1.501× → 1.495× | +0.4% | 1.297× → 1.462× | -11.3% |
| MD Grid, large | 1.412× → 1.412× | 0.0% | 1.399× → 1.414× | -1.1% |
| MD KNN, small | 1.357× → 1.370× | -0.9% | 1.287× → 1.339× | -3.9% |
| SpMV ELLPACK, large | 1.335× → 1.335× | 0.0% | 1.570× → 1.581× | -0.7% |
| Stencil 2D, large | 1.311× → 1.333× | -1.7% | 1.564× → 1.575× | -0.7% |
| Radix Sort, large | 1.323× → 1.296× | +2.0% | 1.324× → 1.325× | 0.0% |
| Stencil 3D, large | 1.291× → 1.276× | +1.2% | 1.312× → 1.321× | -0.7% |
| Merge Sort, small | 1.191× → 1.206× | -1.2% | 1.135× → 1.168× | -2.8% |
| SpMV CRS, large | 1.241× → 1.206× | +3.0% | 2.053× → 1.706× | +20.3% |
| Radix Sort, stock | 1.186× → 1.196× | -0.8% | 1.245× → 1.221× | +2.0% |
| Backprop, small | 1.099× → 1.099× | 0.0% | 1.090× → 1.087× | +0.3% |
| Backprop, stock | 1.056× → 1.054× | +0.2% | 1.056× → 1.057× | -0.1% |
| Backprop, large | 1.043× → 1.045× | -0.1% | 1.045× → 1.044× | +0.1% |
| Stencil 2D, small | 1.133× → 0.950× | +19.2% | 2.220× → 2.146× | +3.4% |
| MD KNN, stock | 0.930× → 0.942× ✓ | -1.2% | 0.951× → 0.956× | -0.6% |
| Merge Sort, stock | 0.840× → 0.852× ✓ | -1.5% | 0.816× → 0.827× ✓ | -1.2% |
| MD KNN, large | 0.868× → 0.847× ✓ | +2.5% | 0.756× → 0.752× ✓ | +0.7% |
| Stencil 3D, small | 0.831× → 0.811× ✓ | +2.5% | 1.243× → 1.180× | +5.4% |
| Needleman–Wunsch, stock | 0.794× → 0.790× ✓ | +0.5% | 0.890× → 0.885× ✓ | +0.6% |
| Merge Sort, large | 0.782× → 0.781× ✓ | +0.1% | 0.778× → 0.777× ✓ | +0.1% |
| Stencil 3D, stock | 0.756× → 0.751× ✓ | +0.6% | 0.694× → 0.705× ✓ | -1.6% |
| Needleman–Wunsch, large | 0.691× → 0.693× ✓ | -0.2% | 0.793× → 0.797× ✓ | -0.4% |

## Reached ELLPACK instructions and placement

Each padded pair uses a single raw padding reduction and a single SIMD-to-integer transfer. SIMD lanes carry the two independent ordered sums, which publish with one 16-byte store. Pairs with other suffix values or unordered carries use the ordinary checked scalar row path. The paired path retains the old addition to the signed zero term. Both schedules perform the same indirect loads, per-lane multiplies, per-lane ordered additions and output cell writes. The fixed row trace includes the ordinary path and the odd final row.

| ELLPACK size | Padded pairs | Reached loop instructions | Padding transfers | Branches | Indirect loads |
| --- | ---: | ---: | ---: | ---: | ---: |
| Small | 107 | 12,892 → 11,528 | 247 → 156 | 1,746 → 1,166 | 1,096 |
| Stock | 178 | 27,009 → 25,677 | 494 → 385 | 3,532 → 2,740 | 2,426 |

Matched root and helper addresses and helper instruction words were verified. Each alternate placement has its own preselected 48 blocks and exact results.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| Small | Complete call | +3.5% (-8.8% to +14.2%) | -0.8% (-7.9% to +6.0%) | -7.1% (-13.2% to -1.5%) |
| Small | Compiled entry | -7.6% (-13.2% to -2.9%) | -4.6% (-16.8% to +1.0%) | -2.9% (-9.4% to +2.0%) |
| Stock | Complete call | -21.1% (-32.7% to -6.3%) | +2.2% (-4.4% to +6.2%) | +52.4% (+40.3% to +66.2%) |
| Stock | Compiled entry | -7.1% (-15.0% to +10.0%) | -8.6% (-26.5% to -0.6%) | +34.7% (+22.7% to +70.8%) |
