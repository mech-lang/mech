# MachSuite optimization experiment 592e676478

The fixed-span check removed 20 instructions per ten-term row but required an additional index pass. In two profiles the scan accounted for 14.6–19.5% of entry samples. The primary large complete-call gain of 14.0% reversed at both diagnostic placements. Small and stock slowed at both boundaries, and all three compiled entries slowed. The original measurements and source are retained for diagnosis. This version was set aside to test checking paired loads within the original pass.

Compared d010195f68 and 592e676478 against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.483× → 1.492× (-0.6%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.324× → 2.330× | -0.3% | -4.2% to +3.8% | 2.229× to 2.474× |
| SpMV ELLPACK, stock | 1.468× → 2.154× | -31.8% | -34.8% to -27.3% | 2.064× to 2.288× |
| MD Grid, small | 2.176× → 2.138× | +1.8% | -6.8% to +12.2% | 2.050× to 2.307× |
| Radix Sort, small | 2.015× → 2.003× | +0.6% | -0.9% to +2.2% | 1.990× to 2.035× |
| Merge Sort, small | 1.976× → 2.003× | -1.3% | -2.6% to -0.2% | 1.982× to 2.024× |
| SpMV ELLPACK, large | 2.231× → 1.957× | +14.0% | +5.0% to +18.6% | 1.869× to 2.097× |
| SpMV ELLPACK, small | 1.624× → 1.902× | -14.6% | -18.1% to -7.1% | 1.744× to 2.073× |
| MD Grid, stock | 1.829× → 1.863× | -1.8% | -9.2% to +2.8% | 1.788× to 1.893× |
| Radix Sort, large | 1.838× → 1.834× | +0.2% | -0.5% to +0.7% | 1.827× to 1.842× |
| MD KNN, small | 1.888× → 1.804× | +4.7% | 0.0% to +8.7% | 1.752× to 1.873× |
| Radix Sort, stock | 1.696× → 1.688× | +0.5% | +0.2% to +1.3% | 1.671× to 1.699× |
| Backprop, small | 1.671× → 1.671× | 0.0% | -1.1% to +1.1% | 1.655× to 1.675× |
| SpMV CRS, stock | 1.570× → 1.664× | -5.6% | -14.2% to +0.5% | 1.543× to 1.742× |
| Backprop, stock | 1.641× → 1.644× | -0.2% | -0.3% to +0.1% | 1.640× to 1.645× |
| Backprop, large | 1.637× → 1.638× | -0.1% | -0.3% to +0.1% | 1.636× to 1.642× |
| SpMV CRS, small | 1.530× → 1.636× | -6.4% | -11.1% to +4.8% | 1.501× to 1.723× |
| MD Grid, large | 1.698× → 1.623× | +4.6% | -0.1% to +10.1% | 1.540× to 1.699× |
| Merge Sort, stock | 1.606× → 1.606× | 0.0% | -0.5% to +0.5% | 1.597× to 1.622× |
| Merge Sort, large | 1.504× → 1.504× | 0.0% | -0.2% to +0.2% | 1.502× to 1.507× |
| Stencil 2D, large | 1.391× → 1.395× | -0.3% | -2.0% to +1.3% | 1.370× to 1.413× |
| MD KNN, large | 1.391× → 1.391× | 0.0% | -1.5% to +1.4% | 1.381× to 1.407× |
| Needleman–Wunsch, small | 1.398× → 1.375× | +1.7% | -1.2% to +3.8% | 1.344× to 1.405× |
| MD KNN, stock | 1.326× → 1.326× | 0.0% | -2.1% to +1.6% | 1.292× to 1.359× |
| SpMV CRS, large | 1.614× → 1.316× | +22.6% | -0.9% to +33.3% | 1.212× to 1.586× |
| Stencil 3D, large | 1.298× → 1.280× | +1.4% | -0.9% to +2.7% | 1.267× to 1.306× |
| Stencil 2D, small | 1.018× → 0.991× | +2.7% | -7.2% to +9.2% | 0.930× to 1.091× |
| Stencil 3D, small | 0.880× → 0.880× ✓ | 0.0% | -5.7% to +7.9% | 0.836× to 0.925× |
| Needleman–Wunsch, stock | 0.795× → 0.794× ✓ | +0.1% | -1.6% to +1.2% | 0.785× to 0.806× |
| Stencil 3D, stock | 0.715× → 0.710× ✓ | +0.7% | -1.3% to +2.9% | 0.700× to 0.726× |
| Needleman–Wunsch, large | 0.700× → 0.701× ✓ | -0.1% | -0.7% to +0.4% | 0.695× to 0.710× |

## Compiled entry

Optimization geometric mean 1.562× → 1.625× (-3.9%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.560× → 3.120× | -50.0% | -53.2% to -36.2% | 2.432× to 3.396× |
| Stencil 2D, stock | 2.788× → 2.780× | +0.3% | -1.4% to +3.6% | 2.675× to 2.866× |
| SpMV ELLPACK, large | 1.727× → 2.430× | -28.9% | -32.9% to -5.6% | 2.023× to 2.566× |
| Stencil 2D, small | 2.474× → 2.369× | +4.5% | -6.7% to +11.9% | 2.206× to 2.596× |
| SpMV ELLPACK, small | 1.768× → 2.179× | -18.8% | -22.6% to -14.3% | 2.033× to 2.340× |
| MD Grid, small | 2.036× → 2.047× | -0.5% | -8.4% to +4.6% | 1.997× to 2.214× |
| Radix Sort, small | 2.020× → 2.012× | +0.4% | -1.1% to +1.6% | 1.992× to 2.031× |
| Merge Sort, small | 1.929× → 1.899× | +1.6% | -0.6% to +3.1% | 1.888× to 1.926× |
| Radix Sort, large | 1.861× → 1.863× | -0.1% | -0.8% to +0.4% | 1.853× to 1.875× |
| Needleman–Wunsch, small | 1.779× → 1.785× | -0.3% | -4.9% to +4.2% | 1.752× to 1.822× |
| Radix Sort, stock | 1.782× → 1.780× | +0.1% | -0.6% to +0.8% | 1.765× to 1.792× |
| MD Grid, stock | 1.769× → 1.740× | +1.7% | -9.2% to +11.3% | 1.637× to 1.838× |
| MD KNN, small | 1.717× → 1.702× | +0.9% | -2.5% to +4.1% | 1.659× to 1.776× |
| Backprop, small | 1.672× → 1.672× | 0.0% | -0.2% to +1.3% | 1.651× to 1.674× |
| MD Grid, large | 1.665× → 1.663× | +0.1% | -1.9% to +5.6% | 1.576× to 1.681× |
| Backprop, stock | 1.646× → 1.642× | +0.2% | 0.0% to +0.4% | 1.639× to 1.646× |
| Backprop, large | 1.641× → 1.637× | +0.2% | 0.0% to +0.3% | 1.635× to 1.639× |
| SpMV CRS, large | 1.590× → 1.618× | -1.7% | -7.5% to +5.3% | 1.524× to 1.694× |
| Stencil 2D, large | 1.607× → 1.596× | +0.7% | -1.2% to +1.5% | 1.576× to 1.628× |
| Merge Sort, stock | 1.582× → 1.577× | +0.3% | -0.3% to +0.8% | 1.566× to 1.588× |
| SpMV CRS, small | 1.572× → 1.518× | +3.6% | -2.2% to +8.5% | 1.464× to 1.648× |
| Merge Sort, large | 1.497× → 1.497× | 0.0% | -0.1% to +0.1% | 1.496× to 1.499× |
| MD KNN, stock | 1.473× → 1.479× | -0.4% | -2.6% to +1.9% | 1.441× to 1.503× |
| SpMV CRS, stock | 1.375× → 1.433× | -4.0% | -18.9% to +6.5% | 1.337× to 1.715× |
| MD KNN, large | 1.351× → 1.337× | +1.1% | -0.4% to +2.6% | 1.320× to 1.348× |
| Stencil 3D, large | 1.280× → 1.296× | -1.2% | -2.7% to +1.4% | 1.282× to 1.316× |
| Stencil 3D, small | 1.237× → 1.276× | -3.1% | -10.0% to +1.0% | 1.206× to 1.324× |
| Needleman–Wunsch, stock | 0.900× → 0.895× ✓ | +0.5% | -0.7% to +2.0% | 0.884× to 0.907× |
| Needleman–Wunsch, large | 0.723× → 0.725× ✓ | -0.2% | -0.7% to +0.5% | 0.716× to 0.731× |
| Stencil 3D, stock | 0.684× → 0.671× ✓ | +2.0% | -0.7% to +3.7% | 0.661× to 0.689× |

## Code placement sensitivity

The comparisons below relink the exact same measured objects at two fixed entry offsets. They do not replace the primary result.

| Case | Boundary | Offset | Mech/C | Speedup | Speedup 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| SpMV ELLPACK, large | Entry | 2e00 | 1.409× → 1.970× | -28.5% | -31.2% to -25.5% |
| SpMV ELLPACK, large | Entry | 2e80 | 1.735× → 1.940× | -10.6% | -15.8% to +5.6% |
| SpMV ELLPACK, large | Complete | 2e00 | 1.548× → 1.784× | -13.3% | -19.2% to -7.9% |
| SpMV ELLPACK, large | Complete | 2e80 | 1.444× → 2.050× | -29.6% | -32.1% to -26.1% |
| SpMV ELLPACK, small | Entry | 2e00 | 1.789× → 2.071× | -13.6% | -20.9% to -9.4% |
| SpMV ELLPACK, small | Entry | 2e80 | 1.793× → 2.035× | -11.9% | -20.9% to -5.3% |
| SpMV ELLPACK, small | Complete | 2e00 | 1.721× → 1.972× | -12.7% | -17.0% to -4.4% |
| SpMV ELLPACK, small | Complete | 2e80 | 1.736× → 1.986× | -12.6% | -17.6% to -7.2% |
| SpMV ELLPACK, stock | Entry | 2e00 | 1.936× → 2.045× | -5.4% | -17.6% to +8.2% |
| SpMV ELLPACK, stock | Entry | 2e80 | 1.880× → 2.167× | -13.2% | -17.8% to -5.4% |
| SpMV ELLPACK, stock | Complete | 2e00 | 1.626× → 2.137× | -23.9% | -27.6% to -15.8% |
| SpMV ELLPACK, stock | Complete | 2e80 | 1.921× → 2.252× | -14.7% | -20.8% to +4.7% |
