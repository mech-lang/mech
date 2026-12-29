# Backprop shared end-relative dot offset

Compared `fcaf78cded` and `b4a5a228e6` with strict Clang 23.1.4 C on Apple M3.

Retained the published compiler. The initial shared-offset variant replaced an integer add with a stack reload. Rebasing to the end of the complete pairs removed the reload and two executed loop instructions, but stock compiled entry slowed in all three matched-entry comparisons. Large entry lost 1.1% in the primary run and 0.3% after aligning the most-sampled loop. The holdout was unopened.

Both boundaries use 48 interleaved blocks per case. Reference outputs, all 30 original and decoded artifacts, 629 focused tests, 114 checked replays and 114 publication checks passed. Collecting the fixed-address samples separately keeps them out of the primary confidence intervals.

Five packed input loads use one byte offset. The negative offset reaches zero after the last full pair. The five loop bodies execute 19 instead of 21 instructions. The same indexed multiplies and ordered additions remain, with no loop stack accesses.

| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.059× → 1.073× | -1.2% (-2.5% to -0.3%) | 1.076693× |
| small | Compiled entry | 1.061× → 1.056× | +0.4% (-1.5% to +1.7%) | 1.069295× |
| stock | Complete call | 1.023× → 1.026× | -0.3% (-0.7% to 0.0%) | 1.029267× |
| stock | Compiled entry | 1.022× → 1.026× | -0.4% (-0.8% to -0.1%) | 1.028822× |
| large | Complete call | 1.021× → 1.023× | -0.2% (-0.3% to -0.1%) | 1.024365× |
| large | Compiled entry | 1.016× → 1.027× | -1.1% (-1.2% to -0.9%) | 1.028742× |

## Separate entry-placement checks

| Size | Boundary | Offset | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | --- | ---: | ---: | ---: |
| small | Complete call | 0x2e00 | 1.044× → 1.052× | -0.7% (-1.5% to 0.0%) | 1.059039× |
| small | Complete call | 0x2e80 | 1.052× → 1.048× | +0.4% (-0.3% to +1.3%) | 1.057467× |
| small | Compiled entry | 0x2e00 | 1.048× → 1.047× | +0.1% (-0.6% to +0.9%) | 1.051662× |
| small | Compiled entry | 0x2e80 | 1.047× → 1.048× | -0.1% (-1.4% to +0.6%) | 1.063568× |
| stock | Complete call | 0x2e00 | 1.020× → 1.020× | 0.0% (-0.3% to +0.7%) | 1.022447× |
| stock | Complete call | 0x2e80 | 1.019× → 1.021× | -0.2% (-0.6% to +0.3%) | 1.024681× |
| stock | Compiled entry | 0x2e00 | 1.017× → 1.021× | -0.4% (-0.9% to -0.1%) | 1.023516× |
| stock | Compiled entry | 0x2e80 | 1.018× → 1.024× | -0.5% (-1.1% to -0.1%) | 1.026233× |
| large | Complete call | 0x2e00 | 1.014× → 1.017× | -0.3% (-0.7% to +0.2%) | 1.019871× |
| large | Complete call | 0x2e80 | 1.017× → 1.018× | -0.2% (-0.4% to +0.2%) | 1.020629× |
| large | Compiled entry | 0x2e00 | 1.016× → 1.016× | 0.0% (-0.4% to +0.4%) | 1.017866× |
| large | Compiled entry | 0x2e80 | 1.014× → 1.017× | -0.3% (-0.7% to 0.0%) | 1.019569× |

## Matching the most-sampled dot loop

This diagnostic aligns the first dot loop's executed address by changing only Mach-O text alignment and link padding. It checks each timed loop word and keeps the samples separate.

| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.016× → 1.038× | -2.1% (-3.7% to +0.8%) | 1.043639× |
| small | Compiled entry | 1.027× → 1.032× | -0.5% (-2.1% to +2.3%) | 1.043520× |
| stock | Complete call | 1.019× → 1.020× | -0.1% (-0.5% to +0.3%) | 1.022964× |
| stock | Compiled entry | 1.016× → 1.019× | -0.3% (-0.6% to +0.6%) | 1.022889× |
| large | Complete call | 1.019× → 1.020× | -0.1% (-0.5% to +0.3%) | 1.023090× |
| large | Compiled entry | 1.014× → 1.017× | -0.3% (-0.6% to 0.0%) | 1.019250× |

## Warm entry profiles

The profilers run the exact measured loop instructions at the primary entry addresses. Shares describe sampled instruction locations and cannot isolate instruction latency.

| Size | Sampling period (µs) | Dot-loop share | Backedge samples |
| --- | ---: | ---: | ---: |
| stock | 173 | 14.09% → 14.88% | 19 → 510 |
| stock | 277 | 13.75% → 15.03% | 7 → 347 |
| large | 173 | 13.80% → 14.80% | 14 → 528 |
| large | 277 | 14.19% → 13.47% | 10 → 303 |

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.831× → 2.242× | +26.3% | 1.660× → 1.500× | +10.7% |
| Stencil 2D, stock | 1.950× → 1.957× | -0.3% | 2.431× → 2.406× | +1.1% |
| SpMV CRS, stock | 1.942× → 1.876× | +3.5% | 1.346× → 1.288× | +4.5% |
| SpMV ELLPACK, small | 1.636× → 1.704× | -4.0% | 1.673× → 1.673× | 0.0% |
| SpMV CRS, small | 1.661× → 1.569× | +5.9% | 1.517× → 1.517× | 0.0% |
| MD Grid, small | 1.649× → 1.528× | +8.0% | 1.378× → 1.362× | +1.2% |
| MD KNN, small | 1.478× → 1.493× | -1.0% | 1.307× → 1.260× | +3.7% |
| Radix Sort, small | 1.492× → 1.487× | +0.3% | 1.452× → 1.454× | -0.1% |
| SpMV CRS, large | 1.338× → 1.433× | -6.6% | 1.437× → 1.701× | -15.5% |
| SpMV ELLPACK, large | 1.231× → 1.366× | -9.8% | 1.476× → 1.506× | -2.0% |
| Needleman–Wunsch, small | 1.351× → 1.358× | -0.5% | 1.339× → 1.370× | -2.2% |
| Stencil 2D, large | 1.321× → 1.335× | -1.0% | 1.528× → 1.534× | -0.4% |
| Stencil 3D, large | 1.328× → 1.322× | +0.4% | 1.319× → 1.320× | -0.1% |
| Radix Sort, large | 1.293× → 1.291× | +0.1% | 1.316× → 1.319× | -0.2% |
| Radix Sort, stock | 1.182× → 1.173× | +0.8% | 1.213× → 1.194× | +1.6% |
| Merge Sort, small | 1.153× → 1.159× | -0.5% | 1.074× → 1.074× | 0.0% |
| Stencil 2D, small | 1.058× → 1.144× | -7.5% | 2.333× → 2.417× | -3.4% |
| MD Grid, stock | 1.274× → 1.140× | +11.7% | 1.237× → 1.132× | +9.3% |
| MD Grid, large | 1.101× → 1.099× | +0.2% | 1.095× → 1.081× | +1.4% |
| Backprop, small | 1.059× → 1.073× | -1.2% | 1.061× → 1.056× | +0.4% |
| Backprop, stock | 1.023× → 1.026× | -0.3% | 1.022× → 1.026× | -0.4% |
| Backprop, large | 1.021× → 1.023× | -0.2% | 1.016× → 1.027× | -1.1% |
| MD KNN, stock | 0.910× → 0.915× ✓ | -0.5% | 0.946× → 0.986× | -4.1% |
| Stencil 3D, small | 0.853× → 0.860× ✓ | -0.9% | 1.171× → 1.211× | -3.3% |
| MD KNN, large | 0.847× → 0.842× ✓ | +0.6% | 0.743× → 0.743× ✓ | 0.0% |
| Merge Sort, stock | 0.825× → 0.839× ✓ | -1.7% | 0.810× → 0.807× ✓ | +0.4% |
| Merge Sort, large | 0.779× → 0.782× ✓ | -0.4% | 0.773× → 0.773× ✓ | 0.0% |
| Stencil 3D, stock | 0.742× → 0.750× ✓ | -1.1% | 0.682× → 0.665× ✓ | +2.5% |
| Needleman–Wunsch, stock | 0.546× → 0.540× ✓ | +1.1% | 0.607× → 0.593× ✓ | +2.4% |
| Needleman–Wunsch, large | 0.444× → 0.441× ✓ | +0.6% | 0.460× → 0.458× ✓ | +0.4% |
