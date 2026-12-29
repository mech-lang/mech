# MachSuite optimization experiment 337f852317

Typed F64 vector constants replace nine instructions with three in every nonempty grid span. The small, stock and large fixtures eliminate 7,164, 23,784 and 91,866 constant setup instructions respectively. The indexed loop keeps 86 instructions per four terms. All 550 focused tests, 80,064 direct comparisons, 498 linked recovery checks and the 30 original and decoded output comparisons passed. Large MD Grid complete calls improved from 1.519× to 1.447× (+5.0%) but the interval spans −12.5% to +15.1%. None of the 12 changed measurements has a supported gain. The small grid entry regressed from 1.699× to 2.216× (−23.3%), the stock MD KNN complete call lost 4.3% and its large entry lost 5.2%. Preserve the trial for follow-up and keep the accepted parent. The holdout remains sealed for this candidate.

Compared 24f58af79b and 337f852317 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.246× → 1.250× (-0.3%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.103× → 2.161× | -2.7% | -5.5% to 0.0% | 1.994× to 2.234× |
| MD Grid, small | 2.025× → 2.030× | -0.3% | -8.0% to +8.6% | 1.989× to 2.187× |
| SpMV CRS, stock | 1.816× → 1.872× | -3.0% | -15.5% to +22.9% | 1.642× to 2.104× |
| MD Grid, stock | 1.629× → 1.644× | -0.9% | -13.0% to +16.5% | 1.404× to 1.667× |
| SpMV ELLPACK, small | 1.711× → 1.635× | +4.6% | -5.3% to +11.8% | 1.501× to 1.765× |
| SpMV CRS, small | 1.633× → 1.560× | +4.7% | -6.1% to +12.9% | 1.501× to 1.724× |
| Needleman–Wunsch, small | 1.613× → 1.546× | +4.3% | -6.4% to +13.2% | 1.452× to 1.661× |
| MD KNN, small | 1.511× → 1.545× | -2.2% | -7.4% to +3.2% | 1.486× to 1.625× |
| Radix Sort, small | 1.475× → 1.505× | -2.0% | -3.0% to +0.2% | 1.476× to 1.518× |
| MD Grid, large | 1.519× → 1.447× | +5.0% | -12.5% to +15.1% | 1.324× to 1.533× |
| SpMV ELLPACK, stock | 1.508× → 1.441× | +4.7% | -4.5% to +10.4% | 1.361× to 1.555× |
| Backprop, small | 1.454× → 1.435× | +1.3% | 0.0% to +1.6% | 1.432× to 1.451× |
| Backprop, stock | 1.419× → 1.419× | -0.1% | -0.4% to +0.2% | 1.416× to 1.422× |
| Backprop, large | 1.411× → 1.411× | 0.0% | -0.1% to +0.3% | 1.409× to 1.412× |
| Stencil 2D, large | 1.297× → 1.321× | -1.8% | -3.6% to -0.4% | 1.303× to 1.350× |
| SpMV ELLPACK, large | 1.246× → 1.313× | -5.1% | -16.2% to +3.6% | 1.222× to 1.455× |
| Radix Sort, large | 1.302× → 1.301× | +0.1% | -1.9% to +1.9% | 1.284× to 1.317× |
| Stencil 3D, large | 1.302× → 1.296× | +0.4% | -0.9% to +1.8% | 1.280× to 1.316× |
| SpMV CRS, large | 1.095× → 1.223× | -10.5% | -19.7% to +10.5% | 1.062× to 1.343× |
| Radix Sort, stock | 1.175× → 1.190× | -1.2% | -3.0% to 0.0% | 1.177× to 1.211× |
| Merge Sort, small | 1.157× → 1.174× | -1.5% | -5.9% to +1.5% | 1.148× to 1.218× |
| MD KNN, stock | 1.002× → 1.047× | -4.3% | -10.1% to -0.5% | 1.002× to 1.115× |
| Stencil 2D, small | 1.037× → 1.009× | +2.8% | -5.1% to +10.1% | 0.932× to 1.074× |
| MD KNN, large | 0.945× → 0.931× ✓ | +1.5% | -0.5% to +4.4% | 0.918× to 0.946× |
| Stencil 3D, small | 0.864× → 0.886× ✓ | -2.6% | -12.1% to +1.8% | 0.838× to 0.977× |
| Merge Sort, stock | 0.833× → 0.824× ✓ | +1.1% | -0.6% to +2.7% | 0.817× to 0.835× |
| Needleman–Wunsch, stock | 0.801× → 0.806× ✓ | -0.6% | -1.9% to +1.1% | 0.790× to 0.815× |
| Merge Sort, large | 0.777× → 0.778× ✓ | -0.1% | -0.6% to +0.5% | 0.774× to 0.780× |
| Stencil 3D, stock | 0.709× → 0.709× ✓ | 0.0% | -2.2% to +2.7% | 0.700× to 0.722× |
| Needleman–Wunsch, large | 0.688× → 0.687× ✓ | +0.1% | -0.6% to +0.5% | 0.681× to 0.693× |

## Compiled entry

Optimization geometric mean 1.335× → 1.342× (-0.5%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.476× → 2.517× | -1.6% | -3.8% to +2.0% | 2.451× to 2.608× |
| MD Grid, small | 1.699× → 2.216× | -23.3% | -25.8% to -8.3% | 2.033× to 2.282× |
| Stencil 2D, small | 2.185× → 2.106× | +3.7% | -2.3% to +11.5% | 1.840× to 2.306× |
| SpMV ELLPACK, stock | 1.940× → 1.930× | +0.5% | -4.1% to +4.2% | 1.811× to 2.040× |
| SpMV CRS, stock | 1.921× → 1.912× | +0.5% | -8.2% to +12.1% | 1.802× to 2.029× |
| Needleman–Wunsch, small | 1.750× → 1.762× | -0.7% | -3.0% to +1.2% | 1.729× to 1.811× |
| SpMV CRS, large | 1.807× → 1.633× | +10.6% | -21.8% to +43.7% | 1.400× to 2.053× |
| MD Grid, stock | 1.616× → 1.583× | +2.0% | -10.2% to +15.4% | 1.407× to 1.610× |
| Stencil 2D, large | 1.565× → 1.573× | -0.5% | -1.8% to +1.6% | 1.549× to 1.596× |
| SpMV CRS, small | 1.564× → 1.528× | +2.4% | -5.7% to +9.5% | 1.444× to 1.643× |
| MD Grid, large | 1.509× → 1.506× | +0.2% | -0.3% to +6.4% | 1.416× to 1.514× |
| SpMV ELLPACK, small | 1.526× → 1.491× | +2.3% | -4.5% to +9.7% | 1.400× to 1.629× |
| Radix Sort, small | 1.446× → 1.458× | -0.8% | -2.6% to +1.4% | 1.430× to 1.480× |
| SpMV ELLPACK, large | 1.479× → 1.437× | +2.9% | -2.4% to +9.8% | 1.382× to 1.494× |
| Backprop, small | 1.449× → 1.435× | +1.0% | 0.0% to +1.6% | 1.426× to 1.448× |
| Backprop, stock | 1.418× → 1.418× | 0.0% | -0.1% to +0.4% | 1.412× to 1.420× |
| Backprop, large | 1.409× → 1.412× | -0.2% | -0.4% to 0.0% | 1.410× to 1.413× |
| Radix Sort, large | 1.316× → 1.323× | -0.5% | -1.2% to 0.0% | 1.317× to 1.330× |
| Stencil 3D, large | 1.290× → 1.299× | -0.7% | -2.2% to +0.7% | 1.286× to 1.314× |
| MD KNN, small | 1.328× → 1.291× | +2.9% | -0.6% to +8.2% | 1.250× to 1.339× |
| Radix Sort, stock | 1.209× → 1.203× | +0.6% | -0.8% to +1.7% | 1.198× to 1.218× |
| Stencil 3D, small | 1.189× → 1.189× | 0.0% | -6.4% to +5.8% | 1.103× to 1.223× |
| MD KNN, stock | 1.083× → 1.114× | -2.7% | -6.4% to +0.8% | 1.077× to 1.163× |
| Merge Sort, small | 1.053× → 1.083× | -2.7% | -5.1% to +0.8% | 1.050× to 1.101× |
| MD KNN, large | 0.876× → 0.924× ✓ | -5.2% | -7.8% to -2.9% | 0.907× to 0.941× |
| Needleman–Wunsch, stock | 0.890× → 0.892× ✓ | -0.2% | -1.4% to +0.9% | 0.884× to 0.899× |
| Merge Sort, stock | 0.814× → 0.811× ✓ | +0.4% | -0.5% to +1.5% | 0.805× to 0.822× |
| Needleman–Wunsch, large | 0.789× → 0.793× ✓ | -0.5% | -0.8% to 0.0% | 0.787× to 0.799× |
| Merge Sort, large | 0.771× → 0.771× ✓ | -0.1% | -0.6% to +0.4% | 0.769× to 0.773× |
| Stencil 3D, stock | 0.668× → 0.672× ✓ | -0.5% | -2.9% to +1.3% | 0.662× to 0.685× |
