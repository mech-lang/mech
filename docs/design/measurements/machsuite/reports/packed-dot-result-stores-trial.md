# Backprop packed dot result stores

Compared `fcaf78cded` and `18aca03e88` with strict Clang 23.1.4 C on Apple M3.

Preserved locally for testing together with cheaper column-band setup. Large complete calls improved by 0.2% in the primary comparison and 0.5% at the same active loop address. Large entry lost 0.2% in the primary comparison, and stock complete lost 0.4% at one alternate entry placement. The other comparisons span zero. The holdout was not opened.

Both boundaries use 48 interleaved blocks per case. Reference outputs, all 30 original and decoded artifacts, 629 focused tests, 114 checked replays and 114 publication checks passed. Collecting the fixed-address samples separately keeps them out of the primary confidence intervals.

Complete single-column bands keep all four ordered dot results in two adjacent SIMD packs. An address calculation and a paired store replace the nine-instruction scalar store sequence. The five dot loops retain the 21-instruction schedule, with the original arithmetic and load order.

| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.049× → 1.054× | -0.4% (-2.4% to +0.8%) | 1.069357× |
| small | Compiled entry | 1.041× → 1.044× | -0.3% (-1.5% to +0.9%) | 1.057883× |
| stock | Complete call | 1.021× → 1.022× | -0.1% (-0.5% to +0.3%) | 1.026164× |
| stock | Compiled entry | 1.018× → 1.020× | -0.3% (-0.5% to +0.3%) | 1.022402× |
| large | Complete call | 1.022× → 1.020× | +0.2% (+0.1% to +0.5%) | 1.020817× |
| large | Compiled entry | 1.016× → 1.019× | -0.2% (-0.5% to -0.1%) | 1.020826× |

## Separate entry-placement checks

| Size | Boundary | Offset | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | --- | ---: | ---: | ---: |
| small | Complete call | 0x2e00 | 1.066× → 1.069× | -0.3% (-1.1% to +1.1%) | 1.072563× |
| small | Complete call | 0x2e80 | 1.066× → 1.069× | -0.3% (-1.5% to +0.4%) | 1.070706× |
| small | Compiled entry | 0x2e00 | 1.059× → 1.062× | -0.2% (-0.4% to +0.2%) | 1.063537× |
| small | Compiled entry | 0x2e80 | 1.062× → 1.062× | 0.0% (-0.6% to +0.3%) | 1.065120× |
| stock | Complete call | 0x2e00 | 1.023× → 1.026× | -0.3% (-0.7% to +0.2%) | 1.029133× |
| stock | Complete call | 0x2e80 | 1.024× → 1.028× | -0.4% (-0.6% to -0.1%) | 1.030361× |
| stock | Compiled entry | 0x2e00 | 1.023× → 1.024× | -0.1% (-0.3% to +0.2%) | 1.025412× |
| stock | Compiled entry | 0x2e80 | 1.025× → 1.026× | -0.1% (-0.4% to +0.2%) | 1.027301× |
| large | Complete call | 0x2e00 | 1.015× → 1.015× | 0.0% (-0.4% to +0.2%) | 1.018356× |
| large | Complete call | 0x2e80 | 1.016× → 1.017× | -0.1% (-0.3% to +0.4%) | 1.018141× |
| large | Compiled entry | 0x2e00 | 1.016× → 1.016× | +0.1% (-0.1% to +0.3%) | 1.017115× |
| large | Compiled entry | 0x2e80 | 1.016× → 1.017× | -0.1% (-0.3% to +0.3%) | 1.017732× |

## Matching the most-sampled dot loop

This diagnostic aligns the first dot loop's executed address by changing only Mach-O text alignment and link padding. It checks each timed loop word and keeps the samples separate.

| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.006× → 1.004× | +0.3% (-0.8% to +0.9%) | 1.013550× |
| small | Compiled entry | 1.007× → 1.004× | +0.2% (-1.2% to +1.3%) | 1.021409× |
| stock | Complete call | 1.005× → 1.016× | -1.1% (-1.7% to +0.6%) | 1.019366× |
| stock | Compiled entry | 1.001× → 1.004× | -0.2% (-1.4% to +1.4%) | 1.014337× |
| large | Complete call | 1.017× → 1.012× | +0.5% (+0.1% to +1.1%) | 1.013677× |
| large | Compiled entry | 1.011× → 1.009× | +0.3% (-0.3% to +0.9%) | 1.011813× |

## Warm entry profiles

The profilers run the exact measured loop instructions at the primary entry addresses. Shares describe sampled instruction locations and cannot isolate instruction latency.

| Size | Sampling period (µs) | Dot-loop share | Backedge samples |
| --- | ---: | ---: | ---: |
| stock | 173 | 14.47% → 14.87% | 22 → 6 |
| stock | 277 | 14.87% → 15.38% | 9 → 5 |
| large | 173 | 14.19% → 14.16% | 15 → 7 |
| large | 277 | 16.05% → 14.43% | 17 → 7 |

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.607× → 2.632× | -1.0% | 1.520× → 1.620× | -6.2% |
| Stencil 2D, stock | 2.032× → 2.013× | +0.9% | 2.323× → 2.307× | +0.7% |
| SpMV CRS, stock | 1.826× → 1.909× | -4.3% | 1.219× → 1.257× | -3.0% |
| MD Grid, small | 1.551× → 1.673× | -7.3% | 1.405× → 1.490× | -5.7% |
| SpMV ELLPACK, small | 1.595× → 1.622× | -1.7% | 1.690× → 1.621× | +4.3% |
| SpMV CRS, small | 1.681× → 1.575× | +6.7% | 1.593× → 1.574× | +1.2% |
| MD KNN, small | 1.493× → 1.507× | -0.9% | 1.238× → 1.270× | -2.5% |
| Radix Sort, small | 1.480× → 1.465× | +1.0% | 1.467× → 1.458× | +0.6% |
| Stencil 3D, large | 1.313× → 1.340× | -2.0% | 1.305× → 1.296× | +0.7% |
| Stencil 2D, large | 1.334× → 1.312× | +1.7% | 1.538× → 1.521× | +1.1% |
| Needleman–Wunsch, small | 1.209× → 1.296× | -6.7% | 1.355× → 1.352× | +0.2% |
| Radix Sort, large | 1.294× → 1.296× | -0.2% | 1.319× → 1.324× | -0.4% |
| SpMV ELLPACK, large | 1.308× → 1.271× | +2.9% | 1.401× → 1.419× | -1.2% |
| SpMV CRS, large | 1.122× → 1.243× | -9.8% | 1.465× → 1.410× | +3.9% |
| Radix Sort, stock | 1.184× → 1.200× | -1.3% | 1.230× → 1.226× | +0.3% |
| Merge Sort, small | 1.163× → 1.172× | -0.8% | 1.085× → 1.085× | 0.0% |
| MD Grid, stock | 1.158× → 1.160× | -0.2% | 1.227× → 1.247× | -1.6% |
| MD Grid, large | 1.101× → 1.102× | -0.1% | 1.042× → 1.066× | -2.2% |
| Backprop, small | 1.049× → 1.054× | -0.4% | 1.041× → 1.044× | -0.3% |
| Backprop, stock | 1.021× → 1.022× | -0.1% | 1.018× → 1.020× | -0.3% |
| Backprop, large | 1.022× → 1.020× | +0.2% | 1.016× → 1.019× | -0.2% |
| Stencil 2D, small | 0.972× → 1.000× | -2.8% | 2.081× → 2.054× | +1.3% |
| MD KNN, stock | 0.906× → 0.933× ✓ | -2.9% | 0.985× → 0.953× | +3.4% |
| Stencil 3D, small | 0.873× → 0.851× ✓ | +2.6% | 1.135× → 1.189× | -4.5% |
| Merge Sort, stock | 0.834× → 0.840× ✓ | -0.8% | 0.823× → 0.821× ✓ | +0.2% |
| MD KNN, large | 0.829× → 0.840× ✓ | -1.3% | 0.733× → 0.730× ✓ | +0.4% |
| Merge Sort, large | 0.780× → 0.778× ✓ | +0.2% | 0.776× → 0.772× ✓ | +0.5% |
| Stencil 3D, stock | 0.739× → 0.745× ✓ | -0.9% | 0.680× → 0.694× ✓ | -1.9% |
| Needleman–Wunsch, stock | 0.528× → 0.533× ✓ | -1.0% | 0.596× → 0.595× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.448× → 0.442× ✓ | +1.5% | 0.459× → 0.457× ✓ | +0.5% |
