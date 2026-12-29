# Staged range validation for packed stencil inputs

Keep 757c4da361. The reached unsigned pack is shorter, but the Stencil 3D entry effects remain inconclusive across fixed entry and matched packing and arithmetic addresses. Small Stencil 3D complete calls and small Stencil 2D entry have confirmed losses. No holdout opened. Test source-proved rectangular traversal independently.

Compared 757c4da361 with 6a00a2f4f1 against strict Clang 23.1.4 on Apple M3. Each case and boundary uses 48 balanced matched blocks. All 30 benchmarks qualified from source and decoded forms. Passed 631 focused tests, 576 independent signed-window checks, and 1,544 linked replay checks. Both lane widths also test outliers after a nonnegative first pack and the existing signed path.

Packing first tests one group with an unsigned peak. On success it uses unsigned peaks for the remaining complete groups. A later miss checks the exact signed extrema from the private packed bank. When the first group misses, the signed pack handles the remainder. Saturation endpoints lie outside the admitted signed magnitude cap. The original scalar tail checks and checked replay still handle their usual cases.

| Benchmark and size | Packed input bytes | Loop instructions per group | Reached packing instructions |
| --- | ---: | ---: | ---: |
| Stencil 2D, large | 66,306 | 46 → 42 | 47,700 → 43,576 |
| Stencil 2D, small | 3,906 | 46 → 42 | 2,846 → 2,622 |
| Stencil 2D, stock | 16,384 | 46 → 42 | 11,802 → 10,799 |
| Stencil 3D, large | 153,400 | 26 → 22 | 62,406 → 52,839 |
| Stencil 3D, small | 8,120 | 26 → 22 | 3,377 → 2,891 |
| Stencil 3D, stock | 65,400 | 26 → 22 | 26,653 → 22,586 |

The reached traces verify the same raw source byte addresses and the same packed output bytes in both builds.

## Matched stencil timings

| Benchmark and size | Boundary | Primary Mech/C and speedup | Fixed 0x2e00 | Fixed 0x2e80 | Matched packing loop addresses | Matched arithmetic loop addresses |
| --- | --- | --- | --- | --- | --- | --- |
| Stencil 2D, stock | Complete call | 2.025× → 2.000×, +1.3% (-3.6% to +4.4%) | 2.162× → 2.175×, -0.6% (-3.4% to +2.2%) | 2.077× → 2.096×, -0.9% (-3.9% to +5.1%) | 2.065× → 2.123×, -2.8% (-5.9% to +2.5%) | 2.090× → 2.103×, -0.6% (-3.6% to +3.8%) |
| Stencil 2D, stock | Compiled entry | 2.492× → 2.450×, +1.7% (-2.4% to +6.8%) | 2.461× → 2.453×, +0.3% (-4.2% to +2.9%) | 2.393× → 2.444×, -2.1% (-5.4% to +1.4%) | 2.499× → 2.406×, +3.9% (-0.7% to +7.1%) | 2.350× → 2.400×, -2.1% (-4.8% to +3.1%) |
| Stencil 2D, large | Complete call | 1.338× → 1.333×, +0.4% (-2.5% to +2.4%) | 1.380× → 1.378×, +0.1% (-1.8% to +2.4%) | 1.359× → 1.360×, -0.1% (-3.6% to +1.3%) | 1.339× → 1.358×, -1.5% (-4.1% to +1.5%) | 1.382× → 1.368×, +1.0% (-0.8% to +3.7%) |
| Stencil 2D, large | Compiled entry | 1.515× → 1.515×, 0.0% (-3.1% to +2.6%) | 1.596× → 1.565×, +2.0% (-0.3% to +4.4%) | 1.622× → 1.627×, -0.3% (-2.0% to +2.8%) | 1.583× → 1.583×, 0.0% (-2.5% to +2.3%) | 1.616× → 1.584×, +2.0% (+0.7% to +3.2%) |
| Stencil 3D, large | Complete call | 1.344× → 1.310×, +2.6% (-1.5% to +4.9%) | 1.358× → 1.359×, -0.1% (-3.1% to +2.3%) | 1.343× → 1.340×, +0.2% (-3.6% to +2.3%) | 1.351× → 1.349×, +0.1% (-1.9% to +3.7%) | 1.366× → 1.363×, +0.2% (-2.3% to +3.3%) |
| Stencil 3D, large | Compiled entry | 1.296× → 1.327×, -2.3% (-3.8% to +0.2%) | 1.325× → 1.307×, +1.3% (-1.0% to +2.7%) | 1.301× → 1.311×, -0.8% (-2.2% to +1.4%) | 1.344× → 1.351×, -0.6% (-2.9% to +1.4%) | 1.315× → 1.323×, -0.7% (-2.4% to +1.2%) |
| Stencil 2D, small | Complete call | 1.094× → 1.142×, -4.2% (-11.0% to 0.0%) | 1.120× → 1.161×, -3.5% (-9.8% to 0.0%) | 0.963× → 1.074×, -10.4% (-17.8% to -5.3%) | 1.087× → 1.145×, -5.0% (-12.3% to 0.0%) | 1.090× → 1.150×, -5.2% (-11.9% to +1.9%) |
| Stencil 2D, small | Compiled entry | 2.380× → 2.703×, -12.0% (-15.4% to -2.2%) | 2.527× → 2.333×, +8.3% (0.0% to +16.1%) | 2.500× → 2.417×, +3.4% (-2.2% to +13.1%) | 2.639× → 2.777×, -5.0% (-13.9% to +2.1%) | 2.674× → 2.792×, -4.2% (-13.6% to +3.3%) |
| Stencil 3D, small | Complete call | 0.853× → 0.985×, -13.4% (-17.9% to -7.5%) | 0.968× → 1.008×, -3.9% (-9.1% to +3.2%) | 1.031× → 1.000×, +3.1% (-3.1% to +12.8%) | 0.883× → 0.984×, -10.3% (-15.6% to -5.7%) | 0.894× → 0.902×, -0.9% (-9.1% to +4.4%) |
| Stencil 3D, small | Compiled entry | 1.270× → 1.378×, -7.8% (-15.7% to +1.0%) | 1.305× → 1.347×, -3.1% (-9.8% to +5.5%) | 1.385× → 1.414×, -2.0% (-6.8% to +6.4%) | 1.325× → 1.325×, 0.0% (-5.0% to +6.4%) | 1.290× → 1.381×, -6.7% (-12.5% to +1.0%) |
| Stencil 3D, stock | Complete call | 0.760× → 0.754×, +0.8% (-4.2% to +5.6%) | 0.765× → 0.759×, +0.8% (-1.7% to +3.4%) | 0.752× → 0.778×, -3.4% (-5.8% to +0.8%) | 0.778× → 0.766×, +1.5% (-2.8% to +5.1%) | 0.769× → 0.746×, +3.1% (+0.2% to +5.7%) |
| Stencil 3D, stock | Compiled entry | 0.699× → 0.687×, +1.7% (-3.0% to +4.9%) | 0.724× → 0.709×, +2.1% (-1.6% to +4.5%) | 0.703× → 0.697×, +1.0% (-0.9% to +3.4%) | 0.712× → 0.723×, -1.5% (-4.3% to +1.2%) | 0.725× → 0.714×, +1.5% (-1.4% to +4.8%) |

## Equal weight across the three matched entry placements

| Case | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| Stencil 2D, small | Complete call | -6.1% (-10.5% to -4.1%) |
| Stencil 2D, small | Compiled entry | -0.5% (-3.5% to +5.0%) |
| Stencil 2D, stock | Complete call | -0.1% (-2.1% to +2.2%) |
| Stencil 2D, stock | Compiled entry | 0.0% (-2.5% to +2.1%) |
| Stencil 2D, large | Complete call | +0.1% (-1.5% to +1.2%) |
| Stencil 2D, large | Compiled entry | +0.6% (-0.8% to +2.0%) |
| Stencil 3D, small | Complete call | -5.0% (-7.9% to -0.4%) |
| Stencil 3D, small | Compiled entry | -4.3% (-8.0% to +0.8%) |
| Stencil 3D, stock | Complete call | -0.6% (-2.5% to +1.8%) |
| Stencil 3D, stock | Compiled entry | +1.6% (-0.4% to +3.2%) |
| Stencil 3D, large | Complete call | +0.9% (-1.3% to +2.2%) |
| Stencil 3D, large | Compiled entry | -0.6% (-1.6% to +0.6%) |

## Full optimization set

Complete call geometric mean 1.117× → 1.120× (-0.3%). Upper 95% bound below 1× in 9/30 → 7/30.
Compiled entry geometric mean 1.183× → 1.201× (-1.5%). Upper 95% bound below 1× in 9/30 → 7/30.
Both boundaries 8/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.025× → 2.000× | +1.3% | 2.492× → 2.450× | +1.7% |
| SpMV ELLPACK, stock | 1.698× → 1.782× | -4.7% | 1.882× → 2.039× | -7.7% |
| SpMV ELLPACK, small | 1.691× → 1.690× | 0.0% | 1.714× → 1.785× | -4.0% |
| SpMV CRS, small | 1.588× → 1.515× | +4.8% | 1.607× → 1.624× | -1.1% |
| MD KNN, small | 1.472× → 1.493× | -1.4% | 1.265× → 1.227× | +3.1% |
| Radix Sort, small | 1.469× → 1.475× | -0.5% | 1.462× → 1.455× | +0.5% |
| MD Grid, small | 1.534× → 1.466× | +4.6% | 1.404× → 1.554× | -9.6% |
| SpMV ELLPACK, large | 1.426× → 1.432× | -0.4% | 1.365× → 1.394× | -2.1% |
| SpMV CRS, stock | 1.500× → 1.424× | +5.3% | 1.711× → 1.673× | +2.3% |
| Stencil 2D, large | 1.338× → 1.333× | +0.4% | 1.515× → 1.515× | 0.0% |
| Stencil 3D, large | 1.344× → 1.310× | +2.6% | 1.296× → 1.327× | -2.3% |
| Radix Sort, large | 1.332× → 1.295× | +2.8% | 1.349× → 1.355× | -0.4% |
| MD Grid, stock | 1.258× → 1.249× | +0.7% | 1.215× → 1.218× | -0.3% |
| Radix Sort, stock | 1.187× → 1.200× | -1.1% | 1.213× → 1.196× | +1.4% |
| Merge Sort, small | 1.172× → 1.151× | +1.8% | 1.086× → 1.138× | -4.6% |
| Needleman–Wunsch, small | 1.154× → 1.143× | +1.0% | 1.417× → 1.389× | +2.0% |
| Stencil 2D, small | 1.094× → 1.142× | -4.2% | 2.380× → 2.703× | -12.0% |
| SpMV CRS, large | 1.009× → 1.077× | -6.2% | 1.203× → 1.176× | +2.3% |
| MD Grid, large | 1.055× → 1.042× | +1.2% | 1.029× → 1.035× | -0.6% |
| Backprop, small | 1.007× → 1.007× | 0.0% | 1.007× → 1.015× | -0.8% |
| Backprop, stock | 0.998× → 0.999× | -0.1% | 0.995× → 0.998× | -0.3% |
| Backprop, large | 0.998× → 0.998× | -0.1% | 0.996× → 0.999× | -0.3% |
| Stencil 3D, small | 0.853× → 0.985× | -13.4% | 1.270× → 1.378× | -7.8% |
| MD KNN, large | 0.856× → 0.892× ✓ | -4.1% | 0.768× → 0.777× ✓ | -1.1% |
| Merge Sort, stock | 0.849× → 0.845× ✓ | +0.5% | 0.827× → 0.824× ✓ | +0.3% |
| MD KNN, stock | 0.831× → 0.819× ✓ | +1.5% | 0.940× → 0.942× ✓ | -0.3% |
| Merge Sort, large | 0.788× → 0.787× ✓ | +0.2% | 0.770× → 0.774× ✓ | -0.6% |
| Stencil 3D, stock | 0.760× → 0.754× ✓ | +0.8% | 0.699× → 0.687× ✓ | +1.7% |
| Needleman–Wunsch, stock | 0.545× → 0.549× ✓ | -0.6% | 0.600× → 0.605× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.446× → 0.440× ✓ | +1.3% | 0.459× → 0.460× ✓ | -0.2% |
