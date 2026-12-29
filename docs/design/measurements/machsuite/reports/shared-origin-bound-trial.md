# Shared fixed bounds for paired ordered folds

Compared ce6b15b845 and 569a0da40e with strict Clang 23.1.4 C on Apple M3.

Keep the published paired-origin compiler. The shared limit removes two checks per visited origin. The separate diagnostics show one new bound reload on stock and large. All six primary and all twelve fixed-placement speedup intervals span zero. The replaced instructions accounted for less than 0.7% of the sampled entry PCs in the published binary. Seven of thirty cases meet both strict parity bounds on either compiler. The holdout remained unopened.

The optimization set has 30 cases with small, stock and large inputs. Each case and boundary has 48 balanced matched blocks. All 628 focused tests, 64 direct cache checks, 96 distinct-capacity checks, 222 linked replay checks and 30 original and decoded results passed. Public entry addresses match within each pair. The two alternative offsets provide separate diagnostics. The reached loop words match the compiler objects.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.092× → 2.859× | -26.8% | 1.495× → 1.573× | -4.9% |
| Stencil 2D, stock | 2.031× → 2.000× | +1.6% | 2.377× → 2.377× | 0.0% |
| SpMV CRS, stock | 1.620× → 1.860× | -12.9% | 1.179× → 1.217× | -3.1% |
| SpMV ELLPACK, small | 1.650× → 1.663× | -0.8% | 1.855× → 1.837× | +1.0% |
| SpMV CRS, small | 1.650× → 1.590× | +3.8% | 1.678× → 1.553× | +8.0% |
| MD KNN, small | 1.457× → 1.522× | -4.2% | 1.315× → 1.246× | +5.6% |
| MD Grid, small | 1.464× → 1.519× | -3.6% | 1.350× → 1.642× | -17.8% |
| Radix Sort, small | 1.503× → 1.468× | +2.4% | 1.438× → 1.424× | +0.9% |
| SpMV ELLPACK, large | 1.342× → 1.347× | -0.4% | 1.542× → 1.470× | +4.9% |
| Stencil 3D, large | 1.357× → 1.340× | +1.3% | 1.324× → 1.307× | +1.4% |
| Stencil 2D, large | 1.319× → 1.321× | -0.1% | 1.538× → 1.511× | +1.8% |
| Radix Sort, large | 1.309× → 1.289× | +1.6% | 1.320× → 1.321× | 0.0% |
| MD Grid, stock | 1.241× → 1.249× | -0.6% | 1.193× → 1.165× | +2.4% |
| Needleman–Wunsch, small | 1.255× → 1.204× | +4.2% | 1.343× → 1.353× | -0.7% |
| SpMV CRS, large | 1.211× → 1.192× | +1.6% | 1.459× → 1.466× | -0.5% |
| Radix Sort, stock | 1.177× → 1.174× | +0.3% | 1.194× → 1.208× | -1.1% |
| Merge Sort, small | 1.170× → 1.173× | -0.3% | 1.089× → 1.056× | +3.1% |
| MD Grid, large | 1.102× → 1.098× | +0.4% | 1.087× → 1.084× | +0.3% |
| Backprop, small | 1.058× → 1.060× | -0.1% | 1.066× → 1.069× | -0.3% |
| Backprop, stock | 1.031× → 1.031× | 0.0% | 1.030× → 1.029× | +0.1% |
| Backprop, large | 1.027× → 1.028× | -0.1% | 1.026× → 1.026× | 0.0% |
| Stencil 2D, small | 1.037× → 1.018× | +1.8% | 2.052× → 2.154× | -4.7% |
| MD KNN, stock | 0.932× → 0.920× ✓ | +1.3% | 0.955× → 0.949× ✓ | +0.6% |
| Stencil 3D, small | 0.876× → 0.876× ✓ | 0.0% | 1.154× → 1.141× | +1.1% |
| MD KNN, large | 0.847× → 0.841× ✓ | +0.8% | 0.741× → 0.729× ✓ | +1.6% |
| Merge Sort, stock | 0.826× → 0.824× ✓ | +0.2% | 0.814× → 0.814× ✓ | 0.0% |
| Merge Sort, large | 0.780× → 0.780× ✓ | -0.1% | 0.775× → 0.775× ✓ | 0.0% |
| Stencil 3D, stock | 0.742× → 0.750× ✓ | -1.1% | 0.706× → 0.696× ✓ | +1.4% |
| Needleman–Wunsch, stock | 0.536× → 0.548× ✓ | -2.1% | 0.588× → 0.593× ✓ | -0.9% |
| Needleman–Wunsch, large | 0.439× → 0.441× ✓ | -0.4% | 0.459× → 0.459× ✓ | 0.0% |

## Native instructions

| Case | Fixed checks | Reached admission instructions | Admission stack loads | Bytes per two interactions |
| --- | ---: | ---: | ---: | ---: |
| md-grid/large | 3 → 1 | 9 → 4 | 0 → 1 | 24 |
| md-grid/small | 3 → 1 | 9 → 3 | 0 → 0 | 24 |
| md-grid/stock | 3 → 1 | 9 → 4 | 0 → 1 | 24 |

## Separate fixed-address diagnostics

| Size | Boundary | Primary speedup | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | -3.6% (-14.6% to +10.1%) | +1.3% (-9.3% to +9.0%) | -0.4% (-6.8% to +13.0%) |
| md-grid/small | Compiled entry | -17.8% (-25.3% to +0.6%) | +15.4% (-2.7% to +28.9%) | -7.1% (-17.5% to +6.2%) |
| md-grid/stock | Complete call | -0.6% (-5.3% to +5.9%) | -0.4% (-9.8% to +13.3%) | -0.6% (-12.5% to +4.4%) |
| md-grid/stock | Compiled entry | +2.4% (-3.7% to +17.5%) | -13.5% (-17.0% to +2.4%) | -2.4% (-10.1% to +12.4%) |
| md-grid/large | Complete call | +0.4% (-0.2% to +10.7%) | -1.2% (-8.2% to +7.8%) | -1.6% (-6.5% to +1.9%) |
| md-grid/large | Compiled entry | +0.3% (-0.1% to +14.1%) | -1.8% (-12.4% to +6.1%) | +0.5% (-0.3% to +7.0%) |
