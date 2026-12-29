# Backprop carried single-column bands

Compared `fcaf78cded` and `2deaddaf86` with strict Clang 23.1.4 C on Apple M3.

Retained the published compiler. This combined change kept the earlier packed publication and used one column dispatch and carried pointers across quartets. Large regressed by 0.6% on complete calls and 0.9% at compiled entry in the primary comparison. Stock entry also lost at one alternate placement. The additional code and larger stack frame are recorded with a verified warm sample for the loop with a reload. The earlier supported packed-store complete-call gain remains available as an isolated patch.

Both boundaries use 48 interleaved blocks per case. Reference outputs, all 30 original and decoded artifacts, 629 focused tests, 114 checked replays and 114 publication checks passed. Collecting the fixed-address samples separately keeps them out of the primary confidence intervals.

The compiler dispatches on one output column before traversal and carries the input and output pointers across full bands of four rows. Each publication writes two vector packs to that output pointer. The paired dot arithmetic is preserved. One of the five loops reloads a spilled source pointer.

| Size | Boundary | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.053× → 1.057× | -0.4% (-1.8% to +0.4%) | 1.067183× |
| small | Compiled entry | 1.048× → 1.054× | -0.6% (-2.0% to +0.9%) | 1.064108× |
| stock | Complete call | 1.022× → 1.026× | -0.4% (-1.1% to +0.1%) | 1.032451× |
| stock | Compiled entry | 1.023× → 1.025× | -0.2% (-0.6% to +0.3%) | 1.029729× |
| large | Complete call | 1.020× → 1.026× | -0.6% (-0.9% to -0.2%) | 1.028627× |
| large | Compiled entry | 1.015× → 1.024× | -0.9% (-1.1% to -0.4%) | 1.025700× |

## Separate entry-placement checks

| Size | Boundary | Offset | Mech/C | Speedup and paired 95% interval | Candidate upper 95% bound |
| --- | --- | --- | ---: | ---: | ---: |
| small | Complete call | 0x2e00 | 1.036× → 1.047× | -1.0% (-3.8% to +0.2%) | 1.052691× |
| small | Complete call | 0x2e80 | 1.014× → 1.041× | -2.6% (-3.8% to +1.6%) | 1.051139× |
| small | Compiled entry | 0x2e00 | 1.016× → 1.014× | +0.2% (-2.8% to +3.1%) | 1.038788× |
| small | Compiled entry | 0x2e80 | 1.036× → 1.034× | +0.2% (-1.9% to +2.9%) | 1.044785× |
| stock | Complete call | 0x2e00 | 1.011× → 1.017× | -0.6% (-1.6% to +0.5%) | 1.024493× |
| stock | Complete call | 0x2e80 | 1.012× → 1.017× | -0.5% (-1.4% to +0.5%) | 1.022303× |
| stock | Compiled entry | 0x2e00 | 1.011× → 1.021× | -1.0% (-2.0% to -0.2%) | 1.025537× |
| stock | Compiled entry | 0x2e80 | 1.009× → 1.009× | 0.0% (-1.4% to +1.2%) | 1.020367× |
| large | Complete call | 0x2e00 | 1.014× → 1.015× | -0.2% (-0.7% to +0.5%) | 1.020248× |
| large | Complete call | 0x2e80 | 1.015× → 1.016× | -0.1% (-0.9% to +0.5%) | 1.019888× |
| large | Compiled entry | 0x2e00 | 1.010× → 1.014× | -0.4% (-0.6% to 0.0%) | 1.016616× |
| large | Compiled entry | 0x2e80 | 1.010× → 1.015× | -0.5% (-1.3% to +0.1%) | 1.021252× |

## Warm entry profiles

The profilers run the exact measured loop instructions at the primary entry addresses. Shares describe sampled instruction locations and cannot isolate instruction latency.

| Size | Sampling period (µs) | Dot-loop share | Backedge samples |
| --- | ---: | ---: | ---: |
| stock | 173 | 15.14% → 14.06% | 15 → 5 |
| stock | 277 | 13.84% → 14.65% | 15 → 5 |
| large | 173 | 14.72% → 14.66% | 18 → 10 |
| large | 277 | 14.53% → 13.77% | 10 → 5 |

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.508× → 2.720× | -7.8% | 1.612× → 1.554× | +3.7% |
| Stencil 2D, stock | 1.975× → 1.987× | -0.6% | 2.402× → 2.361× | +1.7% |
| SpMV CRS, stock | 1.764× → 1.902× | -7.3% | 1.275× → 1.324× | -3.7% |
| MD Grid, small | 1.534× → 1.635× | -6.2% | 1.369× → 1.400× | -2.2% |
| SpMV CRS, small | 1.551× → 1.551× | 0.0% | 1.571× → 1.446× | +8.7% |
| SpMV ELLPACK, small | 1.619× → 1.500× | +7.9% | 1.740× → 1.741× | 0.0% |
| MD KNN, small | 1.428× → 1.486× | -3.9% | 1.206× → 1.259× | -4.2% |
| Radix Sort, small | 1.448× → 1.460× | -0.8% | 1.464× → 1.433× | +2.2% |
| Stencil 3D, large | 1.331× → 1.352× | -1.6% | 1.301× → 1.287× | +1.0% |
| Needleman–Wunsch, small | 1.253× → 1.349× | -7.1% | 1.359× → 1.334× | +1.9% |
| Radix Sort, large | 1.288× → 1.311× | -1.8% | 1.329× → 1.329× | 0.0% |
| Stencil 2D, large | 1.295× → 1.297× | -0.1% | 1.535× → 1.533× | +0.1% |
| MD Grid, stock | 1.232× → 1.283× | -3.9% | 1.187× → 1.240× | -4.3% |
| SpMV ELLPACK, large | 1.312× → 1.196× | +9.7% | 1.433× → 1.488× | -3.7% |
| Radix Sort, stock | 1.188× → 1.188× | 0.0% | 1.232× → 1.238× | -0.5% |
| SpMV CRS, large | 1.245× → 1.159× | +7.5% | 1.329× → 1.416× | -6.2% |
| Merge Sort, small | 1.155× → 1.137× | +1.6% | 1.084× → 1.078× | +0.6% |
| MD Grid, large | 1.061× → 1.098× | -3.4% | 1.094× → 1.094× | 0.0% |
| Backprop, small | 1.053× → 1.057× | -0.4% | 1.048× → 1.054× | -0.6% |
| Stencil 2D, small | 1.018× → 1.028× | -0.9% | 2.105× → 2.000× | +5.2% |
| Backprop, stock | 1.022× → 1.026× | -0.4% | 1.023× → 1.025× | -0.2% |
| Backprop, large | 1.020× → 1.026× | -0.6% | 1.015× → 1.024× | -0.9% |
| MD KNN, stock | 0.926× → 0.939× ✓ | -1.3% | 0.957× → 0.954× ✓ | +0.3% |
| Stencil 3D, small | 0.939× → 0.862× ✓ | +9.0% | 1.158× → 1.158× | 0.0% |
| MD KNN, large | 0.827× → 0.840× ✓ | -1.6% | 0.730× → 0.728× ✓ | +0.3% |
| Merge Sort, stock | 0.828× → 0.832× ✓ | -0.4% | 0.826× → 0.825× ✓ | +0.1% |
| Merge Sort, large | 0.780× → 0.779× ✓ | +0.1% | 0.772× → 0.771× ✓ | +0.2% |
| Stencil 3D, stock | 0.735× → 0.735× ✓ | 0.0% | 0.674× → 0.681× ✓ | -1.0% |
| Needleman–Wunsch, stock | 0.547× → 0.549× ✓ | -0.3% | 0.604× → 0.602× ✓ | +0.2% |
| Needleman–Wunsch, large | 0.439× → 0.440× ✓ | -0.2% | 0.449× → 0.457× ✓ | -1.8% |
