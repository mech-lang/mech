# Ordered gather-fold padding after the first active pair

Archived the revised compiler experiment. Preserving the common OR dependencies keeps the same saving of indexed loads. In the fresh primary comparison, stock complete calls lost 42.3% and large compiled entry lost 12.5%. At equal layouts the stock complete-call effect ranges from +27.0% to −28.3% in the two additional placements, with −19.3% across all three. The instrumented stage diagnosis used the same numerical words and did not reproduce that stock loss. Large alternate results recover the compiled-entry loss to inconclusive and show one supported complete-call gain. The aggregate results support retaining the published compiler. The holdout stayed sealed.

Compared c41c965ef0 with fe766847fc against the same strict Clang 23.1.4 workers on Apple M3. Each optimization case and boundary uses 48 balanced matched blocks. All 30 cases matched the reference in source and decoded form. All 631 focused native tests and 69,568 linked output and recovery checks passed.

The compiler keeps a separate summary of the words after the first suffix pair. It keeps the original whole-suffix shortcut, and after the first suffix pair passes bounds checks and accumulates in order, it can finish with one correctly signed zero. Nonfinite zero products or unordered carries execute the original remaining terms.

| Input size | Shortened rows | Reached indexed loads | Reached instructions |
| --- | ---: | ---: | ---: |
| small | 16 of 247 | 933 → 869 | 11,066 → 10,834 |
| stock | 53 of 494 | 2,323 → 2,111 | 24,544 → 23,837 |
| large | 106 of 988 | 4,853 → 4,429 | 57,578 → 56,076 |

The traces verify every output word against the ordered reference and all issued addresses. Native stack traffic and prefetch addresses agree.

The streamed large loop retains the original OR dependency tree for all 12 raw words in the common padding test. The final pair of each stream reaches that test through one fewer dependent OR than in the first experiment. The extra remainder union is confined to the ordinary path.

## ELLPACK ratios

| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | --- | --- | --- |
| stock | Complete call | 1.526× → 2.642×, -42.3% (-47.2% to -25.8%) | 2.141× → 1.686×, +27.0% (+12.8% to +49.0%) | 1.862× → 2.596×, -28.3% (-35.7% to -15.0%) |
| stock | Compiled entry | 1.826× → 1.923×, -5.0% (-11.7% to +2.0%) | 1.556× → 1.667×, -6.7% (-16.4% to +0.6%) | 2.265× → 1.882×, +20.3% (+5.3% to +51.5%) |
| small | Complete call | 1.743× → 1.643×, +6.1% (-3.3% to +10.9%) | 1.623× → 1.779×, -8.7% (-13.9% to -1.4%) | 1.829× → 1.872×, -2.3% (-11.4% to +5.5%) |
| small | Compiled entry | 1.816× → 1.700×, +6.8% (-1.0% to +16.7%) | 1.834× → 1.833×, 0.0% (-7.0% to +9.6%) | 1.693× → 1.774×, -4.5% (-8.8% to +4.9%) |
| large | Complete call | 1.439× → 1.471×, -2.2% (-11.9% to +4.6%) | 1.570× → 1.524×, +3.1% (-0.6% to +22.5%) | 1.431× → 1.354×, +5.7% (+0.8% to +15.4%) |
| large | Compiled entry | 1.180× → 1.349×, -12.5% (-18.8% to -6.2%) | 1.582× → 1.541×, +2.7% (-3.9% to +13.7%) | 1.532× → 1.491×, +2.8% (-3.9% to +11.3%) |

All 18 linked comparisons match the complete entry address. The numerical leaves start at the same address in 18/18. All numerical words match their respective emitted object in every comparison. The other 27 linked optimization workers are byte-identical. Verified all 2,880 primary and 576 fixed-placement matched observations.

## All optimization cases

Complete call geometric mean 1.119× → 1.129× (-0.9%). Upper 95% bound below 1× in 8/30 → 7/30.
Compiled entry geometric mean 1.173× → 1.178× (-0.4%). Upper 95% bound below 1× in 8/30 → 7/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.526× → 2.642× | -42.3% | 1.826× → 1.923× | -5.0% |
| Stencil 2D, stock | 2.032× → 2.038× | -0.3% | 2.378× → 2.419× | -1.7% |
| SpMV ELLPACK, small | 1.743× → 1.643× | +6.1% | 1.816× → 1.700× | +6.8% |
| SpMV CRS, stock | 1.557× → 1.615× | -3.6% | 1.616× → 1.654× | -2.3% |
| SpMV CRS, small | 1.636× → 1.500× | +9.1% | 1.574× → 1.592× | -1.1% |
| SpMV ELLPACK, large | 1.439× → 1.471× | -2.2% | 1.180× → 1.349× | -12.5% |
| MD KNN, small | 1.454× → 1.468× | -1.0% | 1.229× → 1.259× | -2.4% |
| Radix Sort, small | 1.458× → 1.468× | -0.7% | 1.455× → 1.438× | +1.2% |
| MD Grid, small | 1.547× → 1.423× | +8.7% | 1.359× → 1.432× | -5.1% |
| Stencil 3D, large | 1.341× → 1.333× | +0.6% | 1.305× → 1.314× | -0.7% |
| Stencil 2D, large | 1.301× → 1.322× | -1.6% | 1.507× → 1.524× | -1.1% |
| Radix Sort, large | 1.317× → 1.303× | +1.1% | 1.318× → 1.319× | -0.1% |
| Radix Sort, stock | 1.170× → 1.171× | 0.0% | 1.213× → 1.229× | -1.3% |
| MD Grid, stock | 1.288× → 1.148× | +12.2% | 1.196× → 1.042× | +14.7% |
| Merge Sort, small | 1.162× → 1.132× | +2.6% | 1.074× → 1.060× | +1.4% |
| Needleman–Wunsch, small | 1.115× → 1.110× | +0.4% | 1.333× → 1.339× | -0.5% |
| MD Grid, large | 1.095× → 1.096× | -0.1% | 1.092× → 1.088× | +0.3% |
| SpMV CRS, large | 1.141× → 1.078× | +5.9% | 1.248× → 1.297× | -3.7% |
| Stencil 2D, small | 1.049× → 1.068× | -1.8% | 2.235× → 2.316× | -3.5% |
| Backprop, small | 1.026× → 1.026× | 0.0% | 1.028× → 1.021× | +0.7% |
| Backprop, stock | 1.001× → 1.003× | -0.2% | 0.998× → 0.997× | +0.1% |
| Backprop, large | 1.000× → 1.000× | 0.0% | 0.998× → 1.000× | -0.1% |
| Stencil 3D, small | 0.932× → 0.940× | -0.8% | 1.405× → 1.351× | +4.0% |
| MD KNN, large | 0.856× → 0.895× ✓ | -4.3% | 0.782× → 0.770× ✓ | +1.5% |
| Merge Sort, stock | 0.832× → 0.828× ✓ | +0.6% | 0.823× → 0.813× ✓ | +1.2% |
| MD KNN, stock | 0.823× → 0.794× ✓ | +3.7% | 0.951× → 0.931× ✓ | +2.1% |
| Merge Sort, large | 0.781× → 0.783× ✓ | -0.3% | 0.774× → 0.772× ✓ | +0.2% |
| Stencil 3D, stock | 0.740× → 0.767× ✓ | -3.5% | 0.690× → 0.695× ✓ | -0.7% |
| Needleman–Wunsch, stock | 0.532× → 0.540× ✓ | -1.4% | 0.598× → 0.604× ✓ | -0.9% |
| Needleman–Wunsch, large | 0.438× → 0.439× ✓ | -0.2% | 0.454× → 0.455× ✓ | -0.2% |

## Speedup across three measured layouts

This diagnostic gives each measured layout equal weight and resamples the paired blocks within that layout.

| Case | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | -1.8% (-6.6% to +1.7%) |
| small | Compiled entry | +0.7% (-3.0% to +6.5%) |
| stock | Complete call | -19.3% (-23.8% to -9.8%) |
| stock | Compiled entry | +2.2% (-3.7% to +11.3%) |
| large | Complete call | +2.1% (-1.4% to +10.1%) |
| large | Compiled entry | -2.6% (-6.1% to +2.5%) |

## Stock complete-call stage diagnostic

Added three stage timestamps to each complete-call worker and collected 48 balanced A/B blocks. Both instrumented executable entries retain the primary entry address. The verified numerical leaves match their original machine words. Their location shifts by the same amount in both binaries. The diagnostic did not reproduce the full-call loss and cannot assign it to binding, native execution, or cleanup at the primary placement.

| Stage | Speedup and 95% interval |
| --- | --- |
| binding | -16.4% (-66.4% to +132.8%) |
| native | +9.0% (-8.1% to +18.7%) |
| cleanup | 0.0% (-24.9% to +33.6%) |
| total | +5.3% (-6.7% to +20.2%) |

## Last frozen holdout

Complete call geometric mean 3.192× → 3.187× (+0.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.173× → 3.155× (+0.6%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.
