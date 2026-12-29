# Exact stencil tails at 099c1ceb4c

Selected for a repeatable large Stencil 3D gain. All nine previous joint parity cases meet both confidence bounds. The frozen holdout was opened after selection.

Compared with fresh samples of c03fd7b20f and strict Clang 23.1.4 C on Apple M3. Each case and timing boundary uses 48 balanced triplets.

The checked I32 window uses an exact two-column tail on little-endian AArch64. Full groups still use four lanes. The AArch64 backend uses a doubleword load to set the low lanes and clear the high lanes in one instruction. One wide store publishes the two sign-widened results. Three of 30 optimization numerical objects changed.

Source and decoded artifacts qualified for all 30 cases. Verified 631 focused native tests, 38 AArch64 backend tests, 240 independent signed and asymmetric window checks and 1,544 linked output and recovery checks.

| Stencil 3D size | Interior rows | Instructions removed per call | Operand bytes no longer read | Result bytes no longer written |
| --- | ---: | ---: | ---: | ---: |
| small | 196 | 588 | 10,976 | 3,136 |
| stock | 900 | 2,700 | 50,400 | 14,400 |
| large | 1,444 | 4,332 | 80,864 | 23,104 |

Counts refer to reached arithmetic row loops. The packing loop retains the same instruction count.

| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | Fixed entry 0x2e80 | Matched arithmetic loop start |
| --- | --- | --- | --- | --- | --- |
| large | Compiled entry | 1.274× → 1.233×, +3.3% (0.0% to +4.5%) | 1.238× → 1.231×, +0.6% (-0.9% to +2.2%) | 1.247× → 1.228×, +1.5% (-0.7% to +3.2%) | 1.248× → 1.232×, +1.3% (-1.1% to +3.1%) |
| small | Compiled entry | 1.175× → 1.187×, -1.1% (-8.0% to +4.4%) | 1.243× → 1.216×, +2.2% (-2.2% to +7.8%) | 1.189× → 1.216×, -2.2% (-11.6% to +4.7%) | 1.256× → 1.295×, -3.0% (-9.3% to +4.1%) |
| stock | Compiled entry | 0.688× → 0.683×, +0.7% (-1.9% to +3.4%) | 0.692× → 0.672×, +2.9% (0.0% to +5.3%) | 0.683× → 0.673×, +1.5% (-2.1% to +3.9%) | 0.681× → 0.678×, +0.5% (-1.0% to +3.2%) |
| large | Complete call | 1.293× → 1.259×, +2.7% (-1.0% to +5.7%) | 1.299× → 1.280×, +1.4% (-1.0% to +3.7%) | 1.311× → 1.290×, +1.6% (-0.9% to +4.1%) | 1.273× → 1.269×, +0.3% (-1.9% to +2.5%) |
| small | Complete call | 0.855× → 0.884×, -3.2% (-11.9% to +4.2%) | 0.918× → 0.910×, +0.8% (-6.6% to +8.0%) | 1.000× → 0.923×, +8.3% (-1.6% to +12.0%) | 0.857× → 0.893×, -4.0% (-8.1% to +3.2%) |
| stock | Complete call | 0.725× → 0.728×, -0.4% (-4.2% to +3.3%) | 0.758× → 0.756×, +0.2% (-2.8% to +4.4%) | 0.773× → 0.754×, +2.5% (-1.4% to +6.2%) | 0.748× → 0.732×, +2.2% (-1.3% to +6.4%) |

Each matched entry layout contributes equal weight to this diagnostic. The resampling preserves the triplets within each layout.

| Size | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | +1.8% (-3.2% to +5.3%) |
| small | Compiled entry | -0.4% (-4.7% to +2.9%) |
| stock | Complete call | +0.7% (-1.5% to +2.9%) |
| stock | Compiled entry | +1.7% (-0.2% to +3.0%) |
| large | Complete call | +1.9% (+0.2% to +3.4%) |
| large | Compiled entry | +1.8% (+0.4% to +2.6%) |

## Optimization set

Complete call geometric mean 1.135× → 1.136× (-0.2%). Upper 95% bound below 1× in 10/30 → 10/30.
Compiled entry geometric mean 1.205× → 1.212× (-0.6%). Upper 95% bound below 1× in 9/30 → 9/30.
Both boundaries 9/30 → 9/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.927× → 2.968× | -1.4% | 2.880× → 3.001× | -4.0% |
| Stencil 2D, stock | 2.061× → 2.067× | -0.3% | 2.423× → 2.447× | -1.0% |
| MD Grid, small | 1.635× → 1.787× | -8.5% | 1.489× → 1.412× | +5.4% |
| SpMV CRS, small | 1.616× → 1.587× | +1.8% | 1.508× → 1.559× | -3.3% |
| SpMV CRS, stock | 1.562× → 1.570× | -0.5% | 1.298× → 1.307× | -0.7% |
| MD KNN, small | 1.507× → 1.535× | -1.8% | 1.265× → 1.258× | +0.6% |
| SpMV ELLPACK, small | 1.475× → 1.501× | -1.7% | 1.794× → 1.897× | -5.4% |
| Radix Sort, small | 1.472× → 1.497× | -1.7% | 1.452× → 1.445× | +0.5% |
| Needleman–Wunsch, small | 1.316× → 1.391× | -5.4% | 1.429× → 1.426× | +0.2% |
| Stencil 2D, large | 1.311× → 1.313× | -0.1% | 1.542× → 1.542× | 0.0% |
| MD Grid, stock | 1.274× → 1.294× | -1.5% | 1.157× → 1.234× | -6.3% |
| Radix Sort, large | 1.283× → 1.293× | -0.8% | 1.317× → 1.315× | +0.1% |
| Stencil 3D, large | 1.293× → 1.259× | +2.7% | 1.274× → 1.233× | +3.3% |
| SpMV ELLPACK, large | 1.306× → 1.210× | +8.0% | 2.130× → 2.065× | +3.2% |
| Radix Sort, stock | 1.183× → 1.177× | +0.5% | 1.225× → 1.216× | +0.7% |
| Merge Sort, small | 1.145× → 1.168× | -2.0% | 1.080× → 1.077× | +0.3% |
| MD Grid, large | 1.099× → 1.091× | +0.8% | 1.085× → 1.089× | -0.4% |
| SpMV CRS, large | 1.179× → 1.057× | +11.6% | 1.407× → 1.453× | -3.2% |
| Backprop, small | 1.029× → 1.033× | -0.4% | 1.023× → 1.024× | 0.0% |
| Backprop, stock | 0.994× → 0.995× ✓ | -0.1% | 0.997× → 0.996× ✓ | +0.1% |
| Backprop, large | 0.993× → 0.994× ✓ | -0.1% | 0.990× → 0.992× ✓ | -0.1% |
| Stencil 2D, small | 0.982× → 0.965× | +1.8% | 2.103× → 2.231× | -5.7% |
| Stencil 3D, small | 0.855× → 0.884× ✓ | -3.2% | 1.175× → 1.187× | -1.1% |
| Merge Sort, stock | 0.835× → 0.837× ✓ | -0.3% | 0.812× → 0.817× ✓ | -0.6% |
| MD KNN, large | 0.825× → 0.822× ✓ | +0.3% | 0.772× → 0.776× ✓ | -0.5% |
| MD KNN, stock | 0.802× → 0.806× ✓ | -0.6% | 0.949× → 0.955× ✓ | -0.6% |
| Merge Sort, large | 0.783× → 0.783× ✓ | 0.0% | 0.773× → 0.774× ✓ | -0.1% |
| Stencil 3D, stock | 0.725× → 0.728× ✓ | -0.4% | 0.688× → 0.683× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.550× → 0.545× ✓ | +0.9% | 0.599× → 0.596× ✓ | +0.5% |
| Needleman–Wunsch, large | 0.442× → 0.444× ✓ | -0.5% | 0.460× → 0.459× ✓ | +0.2% |

## Frozen holdout

Complete call geometric mean 3.125× → 3.134× (-0.3%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.125× → 3.127× (-0.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.350× → 9.238× | +1.2% | 9.037× → 9.048× | -0.1% |
| Viterbi | 8.239× → 8.239× | 0.0% | 8.386× → 8.403× | -0.2% |
| AES | 7.754× → 7.928× | -2.2% | 8.940× → 8.940× | 0.0% |
| FFT Transpose | 6.882× → 6.908× | -0.4% | 6.682× → 6.705× | -0.3% |
| BFS Queue | 2.748× → 2.779× | -1.1% | 2.781× → 2.818× | -1.3% |
| BFS Bulk | 2.439× → 2.404× | +1.4% | 2.250× → 2.228× | +1.0% |
| GEMM Blocked | 2.211× → 2.224× | -0.6% | 2.138× → 2.145× | -0.3% |
| KMP | 1.736× → 1.744× | -0.5% | 1.762× → 1.761× | 0.0% |
| GEMM Cubic | 0.269× → 0.270× ✓ | -0.3% | 0.266× → 0.264× ✓ | +0.7% |
