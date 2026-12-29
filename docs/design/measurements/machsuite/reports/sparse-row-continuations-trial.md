# Checked SpMV CRS row continuations

Compared `6199f33732` and `d55c2a8cf1` against strict Clang 23.1.4 C on Apple M3.

The loop proves pair availability on the continuing edge and uses the original four-key guard. The paired offsets load at a fixed eight-byte displacement from the current row. The single-row route reuses the first following offset, and the final row uses the same checked reduction.
Only the three SpMV CRS numerical objects change. Small, stock and large remove 565, 985 and 1,973 reached instructions and 141, 246 and 493 branches. Small also removes 37 repeated offset reads. All arithmetic, indexed reads and destination writes match. Stack accesses match at all three sizes.
The warm same-buffer leaf diagnostic gains 2.2% to 4.4% on stock and large and loses 3.7% to 4.3% on small, across two matched key-guard positions. This diagnostic measures the numerical functions with their buffers ready.
All 30 original and decoded cases matched strict Clang C. The 633 existing native tests and 774 linked checks passed, including malformed paired keys and empty, short and invalid last rows.
For the separate two-term-per-row diagnostic, all three numerical functions gain 6.85% to 7.80% with the same buffers at the same two key-guard positions. Small has 37 short-row fallbacks in its original fixture. Row structure affects the result at the same size.
Reusing the primary and first fixed links in a single cold-call crossover gives large entry −40.58% at the primary location and −1.90% at the fixed location. The stock complete-call result changes from +22.09% to −15.00%. The stock baseline alone improves 42.93% at the fixed location (95% +22.99% to +66.02%) on the same compiler object.
Hold the variant locally. Across the four preplanned placements, stock compiled entry gains 10.01%, stock complete calls lose 9.69%, and large compiled entry loses 12.50%. Small is inconclusive at both boundaries. The public compiler stays at the published stencil revision. The holdout remained sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.983× → 2.881× | +3.5% | 3.009× → 2.841× | +5.9% |
| Stencil 2D, stock | 2.084× → 2.090× | -0.3% | 2.387× → 2.404× | -0.7% |
| MD Grid, small | 1.586× → 1.732× | -8.5% | 1.429× → 1.339× | +6.8% |
| SpMV CRS, stock | 1.697× → 1.640× | +3.5% | 1.779× → 1.729× | +2.9% |
| SpMV CRS, small | 1.621× → 1.575× | +2.9% | 1.674× → 1.693× | -1.1% |
| SpMV ELLPACK, small | 1.596× → 1.555× | +2.7% | 1.772× → 1.737× | +2.0% |
| MD KNN, small | 1.457× → 1.507× | -3.3% | 1.262× → 1.246× | +1.2% |
| Radix Sort, small | 1.476× → 1.473× | +0.2% | 1.456× → 1.452× | +0.2% |
| SpMV CRS, large | 0.928× → 1.332× | -30.3% | 1.083× → 1.979× | -45.3% |
| Radix Sort, large | 1.304× → 1.331× | -2.0% | 1.327× → 1.321× | +0.4% |
| Stencil 2D, large | 1.299× → 1.315× | -1.2% | 1.516× → 1.529× | -0.8% |
| MD Grid, stock | 1.252× → 1.256× | -0.3% | 1.193× → 1.169× | +2.0% |
| SpMV ELLPACK, large | 1.250× → 1.190× | +5.0% | 1.965× → 1.923× | +2.2% |
| Merge Sort, small | 1.149× → 1.176× | -2.3% | 1.086× → 1.086× | 0.0% |
| Radix Sort, stock | 1.181× → 1.176× | +0.5% | 1.204× → 1.206× | -0.2% |
| Needleman–Wunsch, small | 1.330× → 1.168× | +13.8% | 1.443× → 1.439× | +0.2% |
| Stencil 3D, large | 1.152× → 1.164× | -1.0% | 1.113× → 1.107× | +0.5% |
| MD Grid, large | 1.100× → 1.100× | -0.1% | 1.086× → 1.086× | -0.1% |
| Backprop, small | 0.985× → 0.976× ✓ | +0.9% | 0.961× → 0.976× ✓ | -1.5% |
| Stencil 2D, small | 0.953× → 0.962× | -1.0% | 2.107× → 2.107× | 0.0% |
| Backprop, large | 0.947× → 0.948× ✓ | -0.1% | 0.947× → 0.946× ✓ | +0.1% |
| Backprop, stock | 0.947× → 0.948× ✓ | -0.1% | 0.945× → 0.945× ✓ | 0.0% |
| Stencil 3D, small | 0.923× → 0.846× ✓ | +9.1% | 1.213× → 1.174× | +3.4% |
| Merge Sort, stock | 0.832× → 0.827× ✓ | +0.6% | 0.818× → 0.817× ✓ | +0.1% |
| MD KNN, large | 0.824× → 0.810× ✓ | +1.7% | 0.772× → 0.779× ✓ | -0.9% |
| MD KNN, stock | 0.815× → 0.798× ✓ | +2.1% | 0.934× → 0.948× ✓ | -1.5% |
| Merge Sort, large | 0.783× → 0.778× ✓ | +0.6% | 0.772× → 0.772× ✓ | 0.0% |
| Stencil 3D, stock | 0.670× → 0.688× ✓ | -2.6% | 0.627× → 0.622× ✓ | +0.8% |
| Needleman–Wunsch, stock | 0.544× → 0.538× ✓ | +1.0% | 0.588× → 0.589× ✓ | -0.1% |
| Needleman–Wunsch, large | 0.441× → 0.441× ✓ | 0.0% | 0.461× → 0.455× ✓ | +1.3% |


## SpMV CRS placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 1.621× → 1.575× | +2.9% (-3.6% to +13.5%) | +6.1% (-3.4% to +12.4%) | +3.5% (-5.7% to +12.8%) | +3.5% (-5.0% to +18.4%) | +4.0% (-0.3% to +9.2%) |
| small | Compiled entry | 1.674× → 1.693× | -1.1% (-11.9% to +9.5%) | -3.3% (-9.7% to +4.6%) | +5.8% (-7.1% to +15.1%) | +4.9% (-1.3% to +10.0%) | +1.5% (-3.5% to +5.7%) |
| stock | Complete call | 1.697× → 1.640× | +3.5% (-13.9% to +24.6%) | -17.2% (-28.5% to -9.4%) | -29.1% (-38.9% to -16.7%) | +9.5% (+2.1% to +23.3%) | -9.7% (-15.4% to -2.8%) |
| stock | Compiled entry | 1.779× → 1.729× | +2.9% (-3.3% to +7.1%) | +15.4% (+3.3% to +31.2%) | -2.7% (-13.6% to +10.4%) | +26.8% (+13.5% to +43.3%) | +10.0% (+4.5% to +16.2%) |
| large | Complete call | 0.928× → 1.332× | -30.3% (-43.5% to -4.2%) | -16.3% (-28.1% to +6.1%) | +27.4% (+7.8% to +56.8%) | -12.8% (-28.2% to 0.0%) | -10.3% (-18.1% to +1.4%) |
| large | Compiled entry | 1.083× → 1.979× | -45.3% (-48.6% to -22.0%) | +3.0% (-12.0% to +13.2%) | +6.5% (-14.1% to +34.6%) | -2.3% (-21.5% to +15.9%) | -12.5% (-19.8% to -2.8%) |

## Reached numerical instructions

| Size | Previous → new | Removed |
| --- | ---: | ---: |
| large | 39,407 → 37,434 | 1,973 |
| small | 8,724 → 8,159 | 565 |
| stock | 19,708 → 18,723 | 985 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.118× → 1.123× |
| Compiled entry | 1.193× → 1.208× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
