# ELLPACK row-local padding

Compared compiler commits ce6b15b845 and 0653fb1391
against strict Clang 23.1.4 C on Apple M3.

The single conditional backedge and cold replay block remove three continuing instructions per row. The direct comparison recovers large complete-call and stock and large entry time from the first suffix trial. Primary and fixed-address comparisons still show losses against the published compiler. The two tested patches and their comparison remain archived.

All 30 original and decoded cases matched C, and only the three ELLPACK objects changed. All 628 focused tests, 190,512 direct cases, and 3,090 linked checks passed. The compiler keeps suffix records in SIMD registers. Each remaining suffix check proves that all omitted weights are canonical positive zero and all omitted keys are zero. The shortened row executes the first signed-zero addition and checks its result before publication. The previous row implementation replays an unordered result.

| Optimization set | Previous ratio | New ratio | Speedup | Below C at upper 95% bound |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.155× | 1.173× | -1.5% | 8/30 → 8/30 |
| Compiled entry | 1.172× | 1.195× | -2.0% | 7/30 → 7/30 |

7/30 → 7/30 pass both boundaries.

## ELLPACK at matched addresses

| Size | Boundary | Placement | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| Small | Complete call | Primary | 1.722× | 1.943× | -11.4% (-17.6% to +1.4%) |
| Small | Complete call | 2e00 | 1.785× | 2.096× | -14.8% (-21.3% to -9.9%) |
| Small | Complete call | 2e80 | 1.622× | 2.001× | -18.9% (-24.3% to -8.4%) |
| Small | Compiled entry | Primary | 1.576× | 2.102× | -25.0% (-30.1% to -17.0%) |
| Small | Compiled entry | 2e00 | 1.869× | 1.952× | -4.2% (-14.3% to 0.0%) |
| Small | Compiled entry | 2e80 | 1.734× | 2.183× | -20.6% (-25.0% to -13.8%) |
| Stock | Complete call | Primary | 1.934× | 2.168× | -10.8% (-17.8% to -5.6%) |
| Stock | Complete call | 2e00 | 2.152× | 2.900× | -25.8% (-33.3% to -16.0%) |
| Stock | Complete call | 2e80 | 1.754× | 1.966× | -10.8% (-18.2% to -3.4%) |
| Stock | Compiled entry | Primary | 1.980× | 2.000× | -1.0% (-10.2% to +8.0%) |
| Stock | Compiled entry | 2e00 | 2.137× | 2.304× | -7.2% (-25.9% to +24.4%) |
| Stock | Compiled entry | 2e80 | 1.673× | 2.336× | -28.4% (-35.2% to -23.1%) |
| Large | Complete call | Primary | 1.353× | 1.706× | -20.7% (-30.6% to -8.2%) |
| Large | Complete call | 2e00 | 1.692× | 2.203× | -23.2% (-31.0% to -17.0%) |
| Large | Complete call | 2e80 | 1.557× | 1.781× | -12.6% (-26.3% to -6.9%) |
| Large | Compiled entry | Primary | 1.471× | 1.776× | -17.2% (-34.9% to -9.7%) |
| Large | Compiled entry | 2e00 | 1.530× | 1.560× | -1.9% (-17.2% to +4.7%) |
| Large | Compiled entry | 2e80 | 1.911× | 2.339× | -18.3% (-35.1% to -9.9%) |

## Exact loop address

| Size | Boundary | Previous ratio | New ratio | Speedup and 95% interval |
| --- | --- | ---: | ---: | ---: |
| Large | Compiled entry | 1.472× | 2.034× | -27.6% (-32.8% to -12.3%) |
| Large | Complete call | 1.437× | 2.027× | -29.1% (-34.1% to -9.8%) |
| Small | Compiled entry | 1.634× | 1.767× | -7.6% (-16.8% to +1.9%) |
| Small | Complete call | 1.721× | 1.860× | -7.5% (-16.2% to -1.5%) |
| Stock | Compiled entry | 2.000× | 2.221× | -10.0% (-18.1% to -4.7%) |
| Stock | Complete call | 1.943× | 2.645× | -26.5% (-35.0% to -13.9%) |

## Separate comparison between the two unpublished suffix schedules

The first suffix trial is the comparator below. Both public entries and both loop starts match.

| Size | Boundary | First trial ratio | Revised ratio | Speedup and 95% interval |
| --- | --- | ---: | ---: | ---: |
| Large | Compiled entry | 1.907× | 1.669× | +14.3% (+0.3% to +30.5%) |
| Large | Complete call | 2.027× | 1.611× | +25.8% (+3.7% to +48.9%) |
| Small | Compiled entry | 2.190× | 2.121× | +3.2% (-1.6% to +10.3%) |
| Small | Complete call | 1.931× | 1.972× | -2.1% (-6.6% to +4.3%) |
| Stock | Compiled entry | 2.248× | 1.981× | +13.5% (+7.3% to +21.8%) |
| Stock | Complete call | 1.865× | 2.118× | -11.9% (-18.0% to -4.8%) |

## Verified instructions

Every linked numerical instruction matches the emitted object. Public entries and leaf starts were placed at the same addresses within each comparison. The loop offsets within those leaves differ.

| Size | Row instructions | Gathers | Output stores | Leaf bytes |
| --- | ---: | ---: | ---: | ---: |
| Small | 11,032 → 11,741 | 932 → 744 | 124 → 247 | 1,700 → 812 |
| Stock | 24,513 → 26,461 | 2,322 → 1,886 | 247 → 494 | 1,328 → 812 |
| Large | 59,512 → 52,936 | 4,852 → 3,772 | 988 → 988 | 512 → 868 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.934× → 2.168× | -10.8% | 1.980× → 2.000× | -1.0% |
| Stencil 2D, stock | 2.050× → 2.044× | +0.3% | 2.418× → 2.434× | -0.7% |
| SpMV CRS, stock | 2.033× → 1.968× | +3.3% | 1.207× → 1.189× | +1.5% |
| SpMV ELLPACK, small | 1.722× → 1.943× | -11.4% | 1.576× → 2.102× | -25.0% |
| SpMV CRS, small | 1.717× → 1.718× | 0.0% | 1.535× → 1.607× | -4.5% |
| SpMV ELLPACK, large | 1.353× → 1.706× | -20.7% | 1.471× → 1.776× | -17.2% |
| MD Grid, small | 1.693× → 1.671× | +1.3% | 1.435× → 1.400× | +2.5% |
| MD KNN, small | 1.479× → 1.514× | -2.3% | 1.276× → 1.231× | +3.6% |
| Radix Sort, small | 1.493× → 1.497× | -0.2% | 1.448× → 1.441× | +0.5% |
| Needleman–Wunsch, small | 1.323× → 1.358× | -2.6% | 1.393× → 1.363× | +2.2% |
| Stencil 2D, large | 1.337× → 1.343× | -0.4% | 1.522× → 1.524× | -0.1% |
| Stencil 3D, large | 1.329× → 1.324× | +0.3% | 1.320× → 1.314× | +0.4% |
| MD Grid, stock | 1.305× → 1.302× | +0.2% | 1.161× → 1.219× | -4.8% |
| Radix Sort, large | 1.291× → 1.288× | +0.3% | 1.321× → 1.319× | +0.1% |
| Radix Sort, stock | 1.193× → 1.186× | +0.6% | 1.221× → 1.212× | +0.7% |
| Merge Sort, small | 1.182× → 1.171× | +1.0% | 1.077× → 1.089× | -1.1% |
| SpMV CRS, large | 1.164× → 1.126× | +3.3% | 1.389× → 1.597× | -13.0% |
| MD Grid, large | 1.094× → 1.095× | -0.1% | 1.082× → 1.085× | -0.3% |
| Backprop, small | 1.072× → 1.072× | 0.0% | 1.069× → 1.068× | +0.1% |
| Backprop, stock | 1.032× → 1.032× | 0.0% | 1.031× → 1.028× | +0.3% |
| Backprop, large | 1.028× → 1.027× | +0.1% | 1.027× → 1.026× | +0.1% |
| Stencil 2D, small | 1.027× → 1.019× | +0.9% | 2.185× → 2.159× | +1.2% |
| MD KNN, stock | 0.903× → 0.919× ✓ | -1.8% | 0.941× → 0.955× ✓ | -1.5% |
| Stencil 3D, small | 0.837× → 0.874× ✓ | -4.2% | 1.208× → 1.169× | +3.3% |
| MD KNN, large | 0.847× → 0.847× ✓ | 0.0% | 0.751× → 0.741× ✓ | +1.5% |
| Merge Sort, stock | 0.831× → 0.835× ✓ | -0.5% | 0.817× → 0.821× ✓ | -0.4% |
| Merge Sort, large | 0.784× → 0.780× ✓ | +0.4% | 0.776× → 0.774× ✓ | +0.3% |
| Stencil 3D, stock | 0.736× → 0.741× ✓ | -0.6% | 0.676× → 0.696× ✓ | -2.9% |
| Needleman–Wunsch, stock | 0.558× → 0.547× ✓ | +2.0% | 0.602× → 0.595× ✓ | +1.3% |
| Needleman–Wunsch, large | 0.442× → 0.442× ✓ | -0.1% | 0.458× → 0.457× ✓ | +0.2% |
