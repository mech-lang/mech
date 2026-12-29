# MachSuite optimization experiment 5fdd071891

Sharing each output row base removed twelve address operations per group of 24 results on all three Stencil 2D sizes. The same 15 vector loads, 54 widening multiplies and 12 stores remain. For the three sizes the reduction was 732, 3,528 and 15,300 executed instructions in the full vectors, excluding the overlapping tails. No timing interval on changed code excluded zero. Large complete calls moved from 1.293× to 1.277× (+1.2%) while small entry moved from 2.542× to 2.685× (−5.3%). All 549 selected tests, 6,912 independent cases and 1,544 linked failure and recovery checks passed. Keep the evidence and move on to another computation. Unchanged executables and holdout effects were excluded from the decision.

Compared 54ac4bcea9 and 5fdd071891 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.236× → 1.243× (-0.5%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| MD Grid, small | 1.829× → 2.041× | -10.4% | -15.9% to -0.7% | 1.857× to 2.175× |
| Stencil 2D, stock | 2.006× → 2.019× | -0.6% | -4.0% to +1.6% | 1.891× to 2.131× |
| SpMV CRS, stock | 1.790× → 1.919× | -6.7% | -18.4% to +19.2% | 1.671× to 2.207× |
| SpMV ELLPACK, stock | 1.491× → 1.640× | -9.1% | -20.2% to 0.0% | 1.500× to 1.878× |
| SpMV ELLPACK, small | 1.599× → 1.599× | 0.0% | -8.7% to +6.6% | 1.446× to 1.675× |
| SpMV CRS, small | 1.593× → 1.593× | 0.0% | -7.4% to +5.9% | 1.522× to 1.702× |
| MD Grid, stock | 1.491× → 1.563× | -4.6% | -12.1% to +5.7% | 1.458× to 1.657× |
| Radix Sort, small | 1.557× → 1.547× | +0.7% | -0.9% to +3.2% | 1.527× to 1.570× |
| MD KNN, small | 1.581× → 1.482× | +6.7% | -2.7% to +11.1% | 1.441× to 1.579× |
| Needleman–Wunsch, small | 1.448× → 1.473× | -1.7% | -7.9% to +6.5% | 1.384× to 1.578× |
| MD Grid, large | 1.522× → 1.470× | +3.5% | -3.4% to +12.6% | 1.344× to 1.533× |
| Backprop, small | 1.440× → 1.439× | +0.1% | -0.7% to +1.3% | 1.436× to 1.451× |
| Backprop, stock | 1.417× → 1.415× | +0.1% | -0.2% to +0.3% | 1.414× to 1.419× |
| Backprop, large | 1.410× → 1.410× | 0.0% | -0.2% to +0.1% | 1.409× to 1.411× |
| Radix Sort, large | 1.375× → 1.375× | 0.0% | -1.4% to +1.5% | 1.356× to 1.383× |
| Stencil 3D, large | 1.301× → 1.320× | -1.4% | -3.6% to +0.9% | 1.293× to 1.347× |
| SpMV ELLPACK, large | 1.283× → 1.283× | 0.0% | -6.2% to +10.6% | 1.164× to 1.352× |
| Stencil 2D, large | 1.293× → 1.277× | +1.2% | -1.4% to +2.5% | 1.253× to 1.310× |
| Radix Sort, stock | 1.257× → 1.254× | +0.3% | -0.3% to +1.0% | 1.239× to 1.266× |
| Merge Sort, small | 1.137× → 1.131× | +0.5% | -2.6% to +2.9% | 1.115× to 1.167× |
| Stencil 2D, small | 1.056× → 1.074× | -1.7% | -8.1% to +5.6% | 0.983× to 1.167× |
| MD KNN, stock | 1.043× → 1.014× | +2.8% | -2.0% to +6.2% | 0.986× to 1.057× |
| SpMV CRS, large | 1.062× → 1.009× | +5.2% | -4.4% to +14.7% | 0.929× to 1.094× |
| MD KNN, large | 0.925× → 0.923× ✓ | +0.2% | -2.4% to +1.8% | 0.913× to 0.945× |
| Stencil 3D, small | 0.856× → 0.863× ✓ | -0.9% | -7.9% to +6.5% | 0.794× to 0.892× |
| Merge Sort, stock | 0.830× → 0.817× ✓ | +1.6% | -0.5% to +2.9% | 0.808× to 0.831× |
| Needleman–Wunsch, stock | 0.787× → 0.779× ✓ | +1.0% | -0.3% to +2.5% | 0.769× to 0.791× |
| Merge Sort, large | 0.775× → 0.777× ✓ | -0.3% | -0.6% to +0.5% | 0.772× to 0.778× |
| Stencil 3D, stock | 0.732× → 0.731× ✓ | +0.2% | -3.7% to +3.3% | 0.717× to 0.746× |
| Needleman–Wunsch, large | 0.690× → 0.690× ✓ | 0.0% | -0.8% to +1.2% | 0.683× to 0.696× |

## Compiled entry

Optimization geometric mean 1.329× → 1.332× (-0.2%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, small | 2.542× → 2.685× | -5.3% | -10.4% to +3.3% | 2.350× to 2.825× |
| Stencil 2D, stock | 2.380× → 2.397× | -0.7% | -3.7% to +1.8% | 2.314× to 2.487× |
| MD Grid, small | 1.833× → 1.869× | -1.9% | -9.1% to +1.2% | 1.834× to 2.027× |
| SpMV ELLPACK, stock | 1.860× → 1.860× | 0.0% | -6.6% to +6.0% | 1.784× to 1.980× |
| SpMV CRS, stock | 1.708× → 1.727× | -1.1% | -5.4% to +2.2% | 1.698× to 1.840× |
| Needleman–Wunsch, small | 1.673× → 1.688× | -0.9% | -3.2% to +1.8% | 1.646× to 1.752× |
| SpMV CRS, large | 1.528× → 1.577× | -3.1% | -9.4% to +1.4% | 1.493× to 1.654× |
| SpMV ELLPACK, small | 1.536× → 1.571× | -2.2% | -5.5% to +5.9% | 1.465× to 1.630× |
| Stencil 2D, large | 1.543× → 1.530× | +0.8% | -1.2% to +4.0% | 1.497× to 1.565× |
| Radix Sort, small | 1.537× → 1.529× | +0.6% | -1.0% to +2.9% | 1.503× to 1.549× |
| MD Grid, large | 1.514× → 1.513× | +0.1% | -5.7% to +2.6% | 1.473× to 1.521× |
| SpMV CRS, small | 1.419× → 1.473× | -3.7% | -8.2% to +2.5% | 1.379× to 1.615× |
| SpMV ELLPACK, large | 1.589× → 1.440× | +10.3% | +2.9% to +30.0% | 1.357× to 1.497× |
| Backprop, small | 1.439× → 1.436× | +0.2% | -1.1% to +1.1% | 1.432× to 1.451× |
| MD Grid, stock | 1.440× → 1.423× | +1.2% | -4.9% to +10.2% | 1.399× to 1.527× |
| Backprop, stock | 1.417× → 1.416× | 0.0% | -0.2% to +0.3% | 1.413× to 1.419× |
| Backprop, large | 1.405× → 1.405× | 0.0% | -0.1% to +0.2% | 1.404× to 1.406× |
| Radix Sort, large | 1.381× → 1.364× | +1.2% | -0.4% to +2.9% | 1.351× to 1.380× |
| MD KNN, small | 1.323× → 1.323× | 0.0% | -5.0% to +4.1% | 1.278× to 1.369× |
| Stencil 3D, large | 1.294× → 1.315× | -1.6% | -3.1% to +0.6% | 1.289× to 1.334× |
| Radix Sort, stock | 1.297× → 1.296× | 0.0% | -0.7% to +0.8% | 1.288× to 1.309× |
| Stencil 3D, small | 1.184× → 1.184× | 0.0% | -6.4% to +4.7% | 1.131× to 1.264× |
| MD KNN, stock | 1.060× → 1.077× | -1.6% | -5.0% to +0.8% | 1.043× to 1.103× |
| Merge Sort, small | 1.077× → 1.053× | +2.2% | -1.7% to +5.4% | 1.030× to 1.080× |
| MD KNN, large | 0.903× → 0.890× ✓ | +1.4% | -0.2% to +3.3% | 0.876× to 0.900× |
| Needleman–Wunsch, stock | 0.872× → 0.878× ✓ | -0.7% | -1.8% to +0.9% | 0.865× to 0.892× |
| Merge Sort, stock | 0.816× → 0.810× ✓ | +0.7% | -1.0% to +2.1% | 0.798× to 0.825× |
| Needleman–Wunsch, large | 0.797× → 0.797× ✓ | 0.0% | -0.7% to +0.9% | 0.789× to 0.801× |
| Merge Sort, large | 0.772× → 0.770× ✓ | +0.2% | -0.2% to +0.6% | 0.767× to 0.772× |
| Stencil 3D, stock | 0.678× → 0.678× ✓ | 0.0% | -2.4% to +1.5% | 0.669× to 0.691× |
