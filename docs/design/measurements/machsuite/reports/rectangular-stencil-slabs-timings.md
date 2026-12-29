# Rectangular integer stencil slabs at e60213bc77

Selected on the two supported Stencil 3D compiled-entry gains and the corresponding complete-call results. Preserve the native rectangular proof. All 27 other optimization executables match. Selection was frozen before holdout measurement.

Paired with freshly measured 757c4da361 and strict Clang 23.1.4 C on Apple M3.
All 30 cases qualified both original and decoded against the frozen C results. There are 631 focused tests, 192 independent signed and asymmetric window cases, and 1,544 linked output, bounds and recovery replays. The independent probes include both copy and literal boundary expressions and eight changed object forms.

The compiler uses the proved axis strides to emit complete exterior slabs and nested interior loops. Each row is written in the original coordinate order. Packing, coefficients, source accounting and the checked recovery contract remain in effect.

| Stencil 3D size | Outer predicates removed | Reached instructions in old predicate |
| --- | ---: | ---: |
| small | 256 | 2,560 |
| stock | 1,024 | 10,240 |
| large | 1,600 | 46,400 |

The candidate adds ordinary nested-loop controls and copies exterior slabs as contiguous wide words. The last column counts the removed predicates, independent of the added loop controls.

| Stencil 3D size | Boundary | Primary Mech/C and speedup | Same entry 0x2e00 | Same entry 0x2e80 | Same arithmetic loop start |
| --- | --- | --- | --- | --- | --- |
| small | Compiled entry | 1.343× → 1.250×, +7.4% (0.0% to +19.1%) | 1.432× → 1.270×, +12.8% (+2.1% to +23.2%) | 1.378× → 1.324×, +4.1% (-5.7% to +11.8%) | 1.387× → 1.373×, +1.0% (-4.8% to +6.0%) |
| large | Compiled entry | 1.295× → 1.224×, +5.7% (+2.5% to +7.5%) | 1.328× → 1.282×, +3.6% (+2.5% to +6.3%) | 1.313× → 1.275×, +3.0% (+1.4% to +5.4%) | 1.317× → 1.277×, +3.1% (0.0% to +4.6%) |
| stock | Compiled entry | 0.688× → 0.698×, -1.4% (-4.0% to +1.2%) | 0.717× → 0.692×, +3.6% (+0.5% to +5.9%) | 0.706× → 0.701×, +0.7% (-3.3% to +3.4%) | 0.718× → 0.706×, +1.7% (-1.0% to +3.9%) |
| large | Complete call | 1.307× → 1.292×, +1.2% (-1.1% to +4.6%) | 1.336× → 1.308×, +2.2% (-3.4% to +4.6%) | 1.366× → 1.290×, +5.9% (+3.5% to +8.1%) | 1.359× → 1.297×, +4.7% (+0.6% to +7.2%) |
| small | Complete call | 0.918× → 0.917×, 0.0% (-6.5% to +7.3%) | 1.007× → 0.896×, +12.4% (+1.7% to +16.7%) | 1.059× → 0.919×, +15.2% (+9.4% to +20.8%) | 0.971× → 0.812×, +19.7% (+13.6% to +26.8%) |
| stock | Complete call | 0.759× → 0.734×, +3.5% (0.0% to +8.4%) | 0.759× → 0.756×, +0.4% (-2.7% to +3.4%) | 0.774× → 0.754×, +2.6% (0.0% to +4.9%) | 0.772× → 0.768×, +0.4% (-1.9% to +5.9%) |

The primary and alternate layouts each contribute equally to the following diagnostic.
Sampling stays paired within each layout.

| Stencil 3D size | Boundary | Speedup and 95% interval |
| --- | --- | --- |
| small | Complete call | +9.0% (+4.2% to +12.2%) |
| small | Compiled entry | +8.0% (+2.4% to +13.5%) |
| stock | Complete call | +2.1% (+0.4% to +4.1%) |
| stock | Compiled entry | +0.9% (-1.1% to +2.3%) |
| large | Complete call | +3.1% (+1.1% to +4.6%) |
| large | Compiled entry | +4.1% (+2.9% to +5.6%) |

## Optimization set

Complete call geometric mean 1.129× → 1.132× (-0.2%). Upper 95% bound below 1× in 8/30 → 8/30.
Compiled entry geometric mean 1.196× → 1.203× (-0.6%). Upper 95% bound below 1× in 7/30 → 6/30.
Both boundaries 7/30 → 6/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.000× → 1.987× | +0.6% | 2.373× → 2.302× | +3.1% |
| SpMV CRS, stock | 1.602× → 1.836× | -12.8% | 1.740× → 1.807× | -3.7% |
| SpMV CRS, small | 1.690× → 1.720× | -1.7% | 1.571× → 1.553× | +1.2% |
| SpMV ELLPACK, small | 1.645× → 1.632× | +0.8% | 1.656× → 1.759× | -5.9% |
| SpMV ELLPACK, stock | 1.609× → 1.578× | +2.0% | 1.867× → 1.905× | -2.0% |
| MD KNN, small | 1.518× → 1.517× | 0.0% | 1.285× → 1.338× | -4.0% |
| Radix Sort, small | 1.529× → 1.498× | +2.1% | 1.441× → 1.439× | +0.1% |
| MD Grid, small | 1.483× → 1.483× | 0.0% | 1.518× → 1.601× | -5.2% |
| SpMV ELLPACK, large | 1.342× → 1.342× | 0.0% | 1.473× → 1.473× | 0.0% |
| Radix Sort, large | 1.311× → 1.321× | -0.7% | 1.338× → 1.331× | +0.5% |
| Stencil 3D, large | 1.307× → 1.292× | +1.2% | 1.295× → 1.224× | +5.7% |
| MD Grid, stock | 1.229× → 1.286× | -4.4% | 1.172× → 1.186× | -1.2% |
| Stencil 2D, large | 1.286× → 1.284× | +0.1% | 1.550× → 1.531× | +1.3% |
| SpMV CRS, large | 1.318× → 1.208× | +9.0% | 1.544× → 1.557× | -0.9% |
| Needleman–Wunsch, small | 1.157× → 1.201× | -3.7% | 1.353× → 1.413× | -4.3% |
| Radix Sort, stock | 1.164× → 1.183× | -1.6% | 1.210× → 1.205× | +0.4% |
| Merge Sort, small | 1.188× → 1.170× | +1.5% | 1.071× → 1.095× | -2.2% |
| Stencil 2D, small | 1.117× → 1.117× | 0.0% | 2.282× → 2.359× | -3.3% |
| MD Grid, large | 1.088× → 1.080× | +0.8% | 1.084× → 1.086× | -0.2% |
| Backprop, small | 1.037× → 1.036× | +0.1% | 1.029× → 1.026× | +0.3% |
| Backprop, large | 1.002× → 1.002× | 0.0% | 1.000× → 1.000× | -0.1% |
| Backprop, stock | 1.001× → 1.000× | +0.1% | 0.999× → 1.001× | -0.2% |
| Stencil 3D, small | 0.918× → 0.917× ✓ | 0.0% | 1.343× → 1.250× | +7.4% |
| MD KNN, large | 0.889× → 0.884× ✓ | +0.5% | 0.782× → 0.786× ✓ | -0.6% |
| Merge Sort, stock | 0.848× → 0.843× ✓ | +0.6% | 0.817× → 0.814× ✓ | +0.4% |
| MD KNN, stock | 0.817× → 0.837× ✓ | -2.3% | 0.937× → 0.951× | -1.5% |
| Merge Sort, large | 0.783× → 0.782× ✓ | +0.2% | 0.775× → 0.776× ✓ | -0.2% |
| Stencil 3D, stock | 0.759× → 0.734× ✓ | +3.5% | 0.688× → 0.698× ✓ | -1.4% |
| Needleman–Wunsch, stock | 0.541× → 0.541× ✓ | 0.0% | 0.598× → 0.603× ✓ | -0.7% |
| Needleman–Wunsch, large | 0.443× → 0.446× ✓ | -0.5% | 0.466× → 0.463× ✓ | +0.7% |

## Frozen holdout

Complete call geometric mean 3.107× → 3.103× (+0.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.122× → 3.129× (-0.2%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.234× → 9.279× | -0.5% | 9.120× → 9.134× | -0.2% |
| Viterbi | 8.401× → 8.390× | +0.1% | 8.431× → 8.452× | -0.2% |
| AES | 7.892× → 7.917× | -0.3% | 8.999× → 8.866× | +1.5% |
| FFT Transpose | 6.467× → 6.451× | +0.3% | 6.339× → 6.411× | -1.1% |
| BFS Queue | 2.782× → 2.663× | +4.4% | 2.702× → 2.763× | -2.2% |
| BFS Bulk | 2.313× → 2.352× | -1.7% | 2.423× → 2.436× | -0.5% |
| GEMM Blocked | 2.281× → 2.295× | -0.6% | 2.154× → 2.146× | +0.3% |
| KMP | 1.722× → 1.719× | +0.2% | 1.767× → 1.759× | +0.5% |
| GEMM Cubic | 0.270× → 0.271× ✓ | -0.6% | 0.258× → 0.258× ✓ | +0.2% |
