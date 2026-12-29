# Paired stencil boundary copies at 95ee2f8f8c

Selected for the small Stencil 3D compiled-entry gain across placements. The effects on stock, large and the small complete call are inconclusive. The stock Backprop complete-call upper bound is 1.000409× on identical worker bytes. Joint primary parity is 8/30 on both builds. The holdout opened after selection.

Compared with fresh samples of 099c1ceb4c and strict Clang 23.1.4 C on Apple M3. Each case and timing boundary uses 48 balanced triplets.

The compiler copies long contiguous boundary runs in two pairs of raw SIMD loads and stores per iteration. It retains the two-word and scalar tails. The loop proof uses the same checked immutable input span, private result, interior pack and arithmetic. Three of 30 optimization workers changed.

Source and decoded artifacts qualified for all 30 cases. Verified 631 focused native tests, 360 independent signed and asymmetric window checks, and 1,544 linked output and recovery checks. The witness follows the exact native instructions and compares every boundary address and final output word.

| Stencil 3D size | Cells copied in pairs | Reached instructions | Branches | Boundary loads |
| --- | ---: | ---: | ---: | ---: |
| small | 480 | 16,543 → 15,487 | 582 → 374 | 632 → 512 |
| stock | 1,984 | 140,835 → 137,115 | 5,649 → 4,905 | 2,792 → 2,296 |
| large | 3,744 | 331,892 → 324,170 | 12,976 → 11,572 | 4,760 → 3,824 |

Counts cover the reached numerical leaf, including the unchanged pack. The wide memory traffic and ordered arithmetic remain exact.

| Size | Boundary | Primary Mech/C and speedup | Fixed entry 0x2e00 | Fixed entry 0x2e80 | Matched arithmetic loop start |
| --- | --- | --- | --- | --- | --- |
| large | Compiled entry | 1.262× → 1.271×, -0.7% (-3.3% to +3.4%) | 1.254× → 1.253×, +0.1% (-2.4% to +1.4%) | 1.246× → 1.252×, -0.5% (-1.9% to +1.4%) | 1.257× → 1.229×, +2.3% (-0.1% to +3.6%) |
| small | Compiled entry | 1.308× → 1.257×, +4.1% (-3.1% to +16.5%) | 1.237× → 1.184×, +4.5% (-3.2% to +13.4%) | 1.172× → 1.131×, +3.5% (-5.4% to +9.7%) | 1.321× → 1.243×, +6.2% (-1.0% to +14.9%) |
| stock | Compiled entry | 0.682× → 0.677×, +0.7% (-2.8% to +3.3%) | 0.690× → 0.670×, +3.0% (-1.0% to +8.3%) | 0.678× → 0.680×, -0.3% (-3.1% to +2.9%) | 0.691× → 0.676×, +2.2% (+0.2% to +4.7%) |
| large | Complete call | 1.246× → 1.249×, -0.2% (-4.0% to +4.0%) | 1.279× → 1.291×, -0.9% (-4.0% to +1.9%) | 1.289× → 1.277×, +1.0% (-2.5% to +3.8%) | 1.276× → 1.281×, -0.4% (-2.4% to +3.2%) |
| small | Complete call | 0.898× → 0.861×, +4.3% (-3.3% to +13.0%) | 0.866× → 0.910×, -4.9% (-9.5% to +6.6%) | 0.918× → 0.918×, 0.0% (-8.7% to +10.5%) | 0.901× → 0.865×, +4.1% (-3.2% to +12.8%) |
| stock | Complete call | 0.733× → 0.743×, -1.3% (-5.4% to +3.1%) | 0.755× → 0.768×, -1.7% (-6.3% to +2.1%) | 0.748× → 0.751×, -0.4% (-3.7% to +3.7%) | 0.738× → 0.770×, -4.1% (-11.1% to +1.1%) |

Each matched entry layout contributes equal weight to this diagnostic. The resampling preserves the triplets within each layout.

| Size | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | -0.3% (-4.2% to +6.1%) |
| small | Compiled entry | +4.0% (-0.1% to +9.7%) |
| stock | Complete call | -1.1% (-3.5% to +1.2%) |
| stock | Compiled entry | +1.1% (-0.8% to +3.4%) |
| large | Complete call | 0.0% (-1.9% to +1.9%) |
| large | Compiled entry | -0.4% (-1.6% to +1.2%) |

## All four preplanned placements

This diagnostic weights each placement equally, including the matched interior loop. Each resample stays paired within its placement.

| Size | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | +0.8% (-2.5% to +6.3%) |
| small | Compiled entry | +4.6% (+1.0% to +9.5%) |
| stock | Complete call | -1.9% (-4.3% to +0.4%) |
| stock | Compiled entry | +1.4% (-0.2% to +3.3%) |
| large | Complete call | -0.1% (-1.6% to +1.6%) |
| large | Compiled entry | +0.3% (-0.8% to +1.5%) |

## Optimization set

Complete call geometric mean 1.130× → 1.133× (-0.3%). Upper 95% bound below 1× in 10/30 → 9/30.
Compiled entry geometric mean 1.215× → 1.238× (-1.9%). Upper 95% bound below 1× in 8/30 → 9/30.
Both boundaries 8/30 → 8/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.959× → 2.911× | +1.7% | 2.855× → 2.800× | +1.9% |
| Stencil 2D, stock | 2.024× → 2.080× | -2.7% | 2.368× → 2.480× | -4.5% |
| MD Grid, small | 1.637× → 1.874× | -12.7% | 1.429× → 1.569× | -8.9% |
| SpMV CRS, stock | 1.405× → 1.559× | -9.9% | 1.309× → 1.427× | -8.3% |
| SpMV ELLPACK, small | 1.628× → 1.551× | +5.0% | 1.809× → 1.844× | -1.9% |
| MD KNN, small | 1.452× → 1.493× | -2.8% | 1.263× → 1.301× | -2.9% |
| Radix Sort, small | 1.507× → 1.492× | +1.0% | 1.476× → 1.454× | +1.5% |
| SpMV CRS, small | 1.501× → 1.444× | +3.9% | 1.516× → 1.584× | -4.2% |
| Stencil 2D, large | 1.348× → 1.352× | -0.2% | 1.589× → 1.559× | +1.9% |
| Radix Sort, large | 1.321× → 1.331× | -0.7% | 1.326× → 1.321× | +0.4% |
| SpMV ELLPACK, large | 1.227× → 1.257× | -2.4% | 2.092× → 1.989× | +5.2% |
| SpMV CRS, large | 1.081× → 1.252× | -13.7% | 1.490× → 1.804× | -17.4% |
| Stencil 3D, large | 1.246× → 1.249× | -0.2% | 1.262× → 1.271× | -0.7% |
| Needleman–Wunsch, small | 1.357× → 1.222× | +11.0% | 1.402× → 1.562× | -10.3% |
| Radix Sort, stock | 1.189× → 1.195× | -0.4% | 1.213× → 1.229× | -1.3% |
| Merge Sort, small | 1.182× → 1.156× | +2.3% | 1.088× → 1.076× | +1.1% |
| MD Grid, stock | 1.302× → 1.130× | +15.2% | 1.168× → 1.236× | -5.5% |
| MD Grid, large | 1.091× → 1.095× | -0.4% | 1.082× → 1.083× | -0.1% |
| Backprop, small | 1.032× → 1.035× | -0.4% | 1.024× → 1.022× | +0.2% |
| Backprop, stock | 0.997× → 0.996× | +0.1% | 0.996× → 0.994× ✓ | +0.2% |
| Backprop, large | 0.993× → 0.995× ✓ | -0.2% | 0.992× → 0.993× ✓ | -0.1% |
| Stencil 2D, small | 0.947× → 0.929× | +1.9% | 2.326× → 2.380× | -2.3% |
| Stencil 3D, small | 0.898× → 0.861× ✓ | +4.3% | 1.308× → 1.257× | +4.1% |
| MD KNN, large | 0.823× → 0.843× ✓ | -2.4% | 0.800× → 0.778× ✓ | +2.9% |
| Merge Sort, stock | 0.845× → 0.839× ✓ | +0.8% | 0.824× → 0.829× ✓ | -0.6% |
| MD KNN, stock | 0.799× → 0.797× ✓ | +0.3% | 0.929× → 0.972× ✓ | -4.4% |
| Merge Sort, large | 0.782× → 0.779× ✓ | +0.4% | 0.773× → 0.773× ✓ | 0.0% |
| Stencil 3D, stock | 0.733× → 0.743× ✓ | -1.3% | 0.682× → 0.677× ✓ | +0.7% |
| Needleman–Wunsch, stock | 0.541× → 0.549× ✓ | -1.5% | 0.602× → 0.598× ✓ | +0.6% |
| Needleman–Wunsch, large | 0.442× → 0.443× ✓ | -0.2% | 0.461× → 0.462× ✓ | -0.3% |

## Frozen holdout

Complete call geometric mean 3.249× → 3.248× (0.0%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.320× → 3.309× (+0.3%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| AES | 11.686× → 11.993× | -2.6% | 15.555× → 15.388× | +1.1% |
| FFT | 9.247× → 9.142× | +1.2% | 9.027× → 9.041× | -0.2% |
| Viterbi | 8.263× → 8.286× | -0.3% | 8.449× → 8.465× | -0.2% |
| FFT Transpose | 6.850× → 6.823× | +0.4% | 6.763× → 6.679× | +1.3% |
| BFS Queue | 2.714× → 2.742× | -1.0% | 2.798× → 2.802× | -0.2% |
| BFS Bulk | 2.336× → 2.301× | +1.5% | 2.233× → 2.185× | +2.2% |
| GEMM Blocked | 2.226× → 2.210× | +0.7% | 2.132× → 2.144× | -0.6% |
| KMP | 1.713× → 1.708× | +0.3% | 1.736× → 1.737× | -0.1% |
| GEMM Cubic | 0.272× → 0.272× ✓ | +0.1% | 0.264× → 0.265× ✓ | -0.4% |
