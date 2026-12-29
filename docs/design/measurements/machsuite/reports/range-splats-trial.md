# MachSuite optimization experiment 9286b711bb

The compiler prepares up to four distinct bit-exact F64 vector literals before a guarded sequence of ranges. It never moves a fixed input load, comparison, division or accumulator update above its guard. In MD Grid the three constants now cost 855 instead of 10,746 setup instructions on small, 2,304 instead of 35,676 on stock and 7,209 instead of 137,799 on large. The paired and scalar arithmetic loops retain 38 and 34 instructions and the 688-byte frame is unchanged. All 623 focused tests, 54,720 independent comparisons, 162 linked recovery checks and both artifact forms of the 30 optimization cases passed. The 27 unrelated executables were identical. Small complete calls regressed from 2.201× to 2.375× C (−7.3%) and entry from 2.035× to 2.204× (−7.7%). No changed endpoint had a speedup interval wholly above zero. Alternate entry offsets did not resolve the small regression. Stock entry gained 14.9% at one offset but lost 1.5% at the other, with the latter interval spanning zero. All diagnostic runs are retained separately. The small paired loop moved from byte 44 to byte 68 within a 128-byte block. The changed layout is a possible contributor, without evidence of a uniquely determined cause. Keep the accepted compiler and retain this patch to test in combination with a larger reduction in per-range work.

Compared 4aec4a6f63 and 9286b711bb against strict Clang C. Each row uses the medians of 48 interleaved blocks and paired 95% intervals. C is the common denominator. Positive speedup favors the candidate. The holdout was left untouched.

## Complete call

Optimization geometric mean 1.268× → 1.277× (-0.7%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.638× → 2.574× | +2.5% | -12.4% to +27.6% | 2.031× to 3.008× |
| MD Grid, small | 2.201× → 2.375× | -7.3% | -11.8% to -3.1% | 2.299× to 2.492× |
| Stencil 2D, stock | 1.954× → 1.954× | 0.0% | -5.1% to +7.3% | 1.572× to 2.085× |
| SpMV CRS, stock | 1.639× → 1.855× | -11.6% | -25.0% to +9.2% | 1.431× to 2.573× |
| MD KNN, small | 1.880× → 1.797× | +4.6% | -24.0% to +30.7% | 1.474× to 2.311× |
| Needleman–Wunsch, small | 1.719× → 1.697× | +1.3% | -8.0% to +12.0% | 1.537× to 1.842× |
| MD Grid, stock | 1.620× → 1.659× | -2.4% | -5.8% to +4.6% | 1.547× to 1.683× |
| MD Grid, large | 1.519× → 1.503× | +1.0% | -0.5% to +3.0% | 1.479× to 1.517× |
| SpMV ELLPACK, small | 1.255× → 1.463× | -14.2% | -40.4% to +2.2% | 0.972× to 2.092× |
| Radix Sort, small | 1.479× → 1.458× | +1.4% | -3.3% to +5.5% | 1.393× to 1.528× |
| SpMV CRS, small | 1.564× → 1.449× | +7.9% | -16.3% to +23.8% | 0.964× to 1.987× |
| SpMV CRS, large | 1.509× → 1.408× | +7.2% | -16.6% to +45.7% | 0.977× to 1.539× |
| Stencil 3D, large | 1.368× → 1.328× | +3.1% | -1.5% to +7.0% | 1.282× to 1.369× |
| Radix Sort, large | 1.330× → 1.317× | +1.0% | -1.1% to +3.6% | 1.289× to 1.338× |
| Stencil 2D, large | 1.305× → 1.308× | -0.3% | -2.7% to +1.9% | 1.280× to 1.348× |
| SpMV ELLPACK, large | 1.218× → 1.280× | -4.9% | -22.2% to +8.7% | 1.056× to 1.607× |
| Backprop, small | 1.238× → 1.239× | -0.1% | -0.8% to +0.3% | 1.234× to 1.247× |
| Backprop, stock | 1.205× → 1.207× | -0.1% | -0.3% to +0.1% | 1.204× to 1.209× |
| MD KNN, stock | 1.100× → 1.204× | -8.7% | -21.5% to +10.6% | 1.047× to 1.419× |
| Radix Sort, stock | 1.194× → 1.196× | -0.2% | -2.3% to +2.8% | 1.179× to 1.211× |
| Backprop, large | 1.196× → 1.195× | +0.1% | -0.1% to +0.2% | 1.194× to 1.196× |
| Merge Sort, small | 1.197× → 1.177× | +1.7% | -6.0% to +17.0% | 1.109× to 1.284× |
| Stencil 2D, small | 1.109× → 1.026× | +8.2% | -5.0% to +22.8% | 0.917× to 1.148× |
| MD KNN, large | 0.955× → 0.964× ✓ | -1.0% | -4.2% to +3.7% | 0.936× to 0.985× |
| Stencil 3D, small | 0.829× → 0.870× ✓ | -4.7% | -15.4% to +8.6% | 0.785× to 0.979× |
| Merge Sort, stock | 0.836× → 0.834× ✓ | +0.3% | -2.7% to +1.8% | 0.825× to 0.859× |
| Needleman–Wunsch, stock | 0.792× → 0.791× ✓ | +0.1% | -2.4% to +4.0% | 0.776× to 0.810× |
| Merge Sort, large | 0.778× → 0.778× ✓ | -0.1% | -0.7% to +0.9% | 0.770× to 0.784× |
| Stencil 3D, stock | 0.761× → 0.760× ✓ | +0.2% | -6.7% to +5.6% | 0.739× to 0.794× |
| Needleman–Wunsch, large | 0.690× → 0.698× ✓ | -1.2% | -2.7% to +0.2% | 0.690× to 0.708× |

## Compiled entry

Optimization geometric mean 1.362× → 1.362× (0.0%). A check requires an upper bound below 1×.

| Case | Mech/C | Speedup | Speedup 95% interval | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.480× → 2.560× | -3.1% | -18.2% to +39.2% | 1.775× to 3.072× |
| Stencil 2D, stock | 2.517× → 2.500× | +0.7% | -7.1% to +5.9% | 2.323× to 2.694× |
| Stencil 2D, small | 2.262× → 2.286× | -1.0% | -19.2% to +12.6% | 2.135× to 2.849× |
| MD Grid, small | 2.035× → 2.204× | -7.7% | -14.8% to -5.1% | 2.145× to 2.360× |
| SpMV CRS, large | 2.040× → 1.848× | +10.4% | -18.8% to +28.6% | 1.619× to 2.303× |
| Needleman–Wunsch, small | 1.851× → 1.836× | +0.8% | -7.0% to +8.5% | 1.730× to 1.976× |
| SpMV CRS, small | 1.671× → 1.771× | -5.7% | -18.6% to +17.3% | 1.361× to 2.188× |
| SpMV ELLPACK, small | 1.672× → 1.687× | -0.9% | -25.0% to +18.7% | 1.403× to 2.167× |
| SpMV CRS, stock | 1.464× → 1.643× | -10.9% | -28.3% to +8.5% | 1.324× to 1.923× |
| Stencil 2D, large | 1.583× → 1.583× | 0.0% | -1.3% to +2.9% | 1.536× to 1.618× |
| MD Grid, stock | 1.636× → 1.579× | +3.6% | -4.8% to +14.9% | 1.425× to 1.593× |
| SpMV ELLPACK, large | 1.628× → 1.576× | +3.3% | -4.1% to +13.5% | 1.465× to 1.726× |
| MD Grid, large | 1.502× → 1.484× | +1.2% | -7.5% to +3.5% | 1.446× to 1.497× |
| Radix Sort, small | 1.481× → 1.475× | +0.4% | -9.2% to +6.9% | 1.424× to 1.645× |
| MD KNN, small | 1.489× → 1.403× | +6.2% | -5.9% to +43.2% | 1.226× to 1.529× |
| Radix Sort, large | 1.325× → 1.328× | -0.2% | -0.8% to +0.5% | 1.319× to 1.341× |
| Stencil 3D, large | 1.304× → 1.284× | +1.6% | -1.3% to +5.7% | 1.259× to 1.307× |
| Radix Sort, stock | 1.229× → 1.251× | -1.7% | -2.9% to +0.6% | 1.228× to 1.265× |
| Backprop, small | 1.243× → 1.236× | +0.5% | -0.2% to +1.0% | 1.231× to 1.244× |
| Backprop, stock | 1.205× → 1.206× | -0.1% | -0.3% to +0.1% | 1.203× to 1.208× |
| Backprop, large | 1.194× → 1.195× | -0.1% | -0.2% to +0.2% | 1.193× to 1.196× |
| Stencil 3D, small | 1.241× → 1.181× | +5.1% | -6.8% to +21.1% | 1.022× to 1.296× |
| MD KNN, stock | 1.095× → 1.092× | +0.2% | -7.1% to +5.8% | 1.036× to 1.167× |
| Merge Sort, small | 1.096× → 1.059× | +3.5% | -4.0% to +10.5% | 0.997× to 1.158× |
| MD KNN, large | 0.912× → 0.937× ✓ | -2.6% | -5.1% to +1.6% | 0.923× to 0.963× |
| Needleman–Wunsch, stock | 0.899× → 0.898× ✓ | +0.1% | -6.0% to +8.4% | 0.877× to 0.978× |
| Merge Sort, stock | 0.831× → 0.821× ✓ | +1.2% | -3.2% to +2.9% | 0.811× to 0.860× |
| Needleman–Wunsch, large | 0.803× → 0.802× ✓ | +0.2% | -0.8% to +2.7% | 0.797× to 0.813× |
| Merge Sort, large | 0.778× → 0.775× ✓ | +0.4% | -0.3% to +0.9% | 0.772× to 0.779× |
| Stencil 3D, stock | 0.703× → 0.728× ✓ | -3.4% | -7.0% to -0.7% | 0.716× to 0.759× |

## Code placement sensitivity

The comparisons below relink the exact same measured objects at two fixed entry offsets. They do not replace the primary result.

| Case | Boundary | Offset | Mech/C | Speedup | Speedup 95% interval |
| --- | --- | --- | ---: | ---: | ---: |
| MD Grid, small | Entry | 2e00 | 1.797× → 1.879× | -4.4% | -9.7% to +7.8% |
| MD Grid, small | Entry | 2e80 | 1.904× → 1.890× | +0.7% | -9.8% to +7.1% |
| MD Grid, small | Complete | 2e00 | 1.986× → 1.997× | -0.6% | -10.8% to +9.3% |
| MD Grid, small | Complete | 2e80 | 2.259× → 1.950× | +15.9% | -1.7% to +28.7% |
| MD Grid, stock | Entry | 2e00 | 1.443× → 1.466× | -1.5% | -9.5% to +11.2% |
| MD Grid, stock | Entry | 2e80 | 1.555× → 1.354× | +14.9% | +1.5% to +18.2% |
| MD Grid, stock | Complete | 2e00 | 1.585× → 1.484× | +6.8% | -10.9% to +13.4% |
| MD Grid, stock | Complete | 2e80 | 1.516× → 1.445× | +4.9% | -4.3% to +12.7% |
