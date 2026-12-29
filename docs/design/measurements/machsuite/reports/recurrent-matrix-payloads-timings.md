# Reuse of retired numeric backing inside compact loops

Selected for repeatable Backprop gains at each size and timing boundary. The scope restores the ordinary allocation path in large ELLPACK and small Merge Sort. The rebuilt runtime still changes their linked workers, and some losses persist at individual placements. The fixed small Merge Sort complete-call loss at 0x2e80 has an unrounded upper speedup bound of −0.0061%, correcting the rounded interpretation in the frozen selection note. The primary matched estimates remain the basis for the parity count.

This compares compiler 5123c09415 with c41c965ef0 against strict Clang 23.1.4 C on Apple M3. Each size and boundary uses 48 paired blocks. The primary campaign aligns the two compiled-entry addresses for all 30 cases. Each reported confidence interval treats the complete matched block as the resampling unit.

All 30 cases matched C from original and decoded Mech artifacts. The 632 focused tests passed, including the new live-owner and exact-layout regression. Backprop publication and recovery checks passed in 114 comparisons each on automatic heaps, heaps with borrowed owner storage, and bounded workspaces.

The compiler selects the existing reuse policy for uninitialized eight-byte-aligned allocations inside register-return loops with a reachable tail carrying a fixed F64 matrix whose backing exceeds the scratch classes and fits the cache. For requests that miss the ordinary scratch pool, an eligible retired payload may stay in the invocation cache and satisfy a subsequent request for the exact layout. The cache holds at most eight payloads totaling 128 KiB. Each request still gets a fresh logical owner and the same accounting. Bounded workspaces use their source-order allocator.

## Backprop allocation census

| Size | Training examples | Logical payload requests | Individual backing-allocator calls | Retired payloads reused |
| --- | ---: | ---: | ---: | ---: |
| small | 41 | 820 | 213 → 9 | 204 |
| stock | 163 | 3,260 | 854 → 9 | 845 |
| large | 326 | 6,520 | 1,710 → 9 | 1,701 |

The census links the same numerical Object and checks each observed allocation caller against the linked native instructions. It distinguishes calls for individual payloads from the existing allocations of shared scratch banks and owner records.

## Backprop ratios and paired intervals

| Size | Boundary | Primary Mech/C and speedup interval | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 1.043× → 1.018×, +2.5% (+0.9% to +3.8%) | 1.040× → 1.014×, +2.5% (+1.7% to +4.6%) | 1.035× → 1.019×, +1.6% (+0.7% to +2.9%) |
| small | Compiled entry | 1.038× → 1.019×, +1.9% (+0.5% to +3.4%) | 1.032× → 1.008×, +2.3% (+0.5% to +4.5%) | 1.032× → 1.011×, +2.2% (+0.9% to +3.5%) |
| stock | Complete call | 1.019× → 1.002×, +1.7% (+1.3% to +2.2%) | 0.996× → 0.984×, +1.2% (+0.3% to +2.7%) | 1.005× → 0.983×, +2.2% (+0.8% to +3.1%) |
| stock | Compiled entry | 1.013× → 1.000×, +1.3% (+1.0% to +1.8%) | 0.996× → 0.984×, +1.2% (+0.4% to +2.3%) | 0.991× → 0.972×, +1.9% (+0.9% to +2.5%) |
| large | Complete call | 1.012× → 1.001×, +1.2% (+1.0% to +1.4%) | 1.003× → 0.993×, +1.1% (+0.6% to +1.5%) | 1.004× → 0.992×, +1.2% (+0.7% to +1.7%) |
| large | Compiled entry | 1.013× → 0.998×, +1.5% (+1.1% to +1.8%) | 1.007× → 0.986×, +2.0% (+1.3% to +2.3%) | 1.001× → 0.989×, +1.2% (+0.7% to +1.9%) |

## Equal-weight placement diagnostic

| Size | Complete call speedup and 95% interval | Compiled entry speedup and 95% interval |
| --- | ---: | ---: |
| small | +2.2% (+1.6% to +3.2%) | +2.1% (+1.3% to +3.1%) |
| stock | +1.7% (+1.1% to +2.3%) | +1.5% (+1.1% to +1.9%) |
| large | +1.1% (+0.9% to +1.4%) | +1.6% (+1.3% to +1.8%) |

## Regression placement checks

| Benchmark | Boundary | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | ---: | ---: |
| ellpack/large | Complete call | 1.478× → 1.457×, +1.5% (-13.4% to +6.4%) | 1.606× → 1.483×, +8.3% (-0.4% to +18.9%) |
| ellpack/large | Compiled entry | 1.333× → 1.488×, -10.4% (-16.1% to -3.4%) | 1.438× → 1.494×, -3.7% (-11.7% to +3.8%) |
| merge/small | Complete call | 1.227× → 1.180×, +4.0% (+0.5% to +9.4%) | 1.201× → 1.226×, -2.0% (-5.8% to 0.0%) |
| merge/small | Compiled entry | 1.131× → 1.128×, +0.3% (-3.7% to +3.1%) | 1.116× → 1.156×, -3.5% (-5.9% to -0.3%) |

## Aligned Backprop column-product helper

| Input size | Complete call Mech/C | Compiled entry Mech/C |
| --- | ---: | ---: |
| small | 1.013× → 1.008×, +0.5% (-1.2% to +3.7%) | 1.028× → 0.975×, +5.4% (+1.1% to +6.9%) |
| stock | 1.015× → 0.988×, +2.7% (+1.4% to +3.8%) | 1.009× → 0.984×, +2.5% (+1.3% to +3.2%) |
| large | 1.010× → 0.993×, +1.7% (+1.2% to +1.9%) | 1.009× → 0.994×, +1.5% (+1.1% to +1.8%) |

All 72 pairs match entry addresses and the numerical instructions in their linked Objects after relocations. Backprop's column product starts at the same address in 0/18 pairs.

## Optimization set

Complete call geometric mean 1.130× → 1.139× (-0.8%). Upper 95% bound below 1× in 7/30 → 8/30.
Compiled entry geometric mean 1.172× → 1.170× (+0.2%). Upper 95% bound below 1× in 7/30 → 8/30.
Both boundaries 7/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.096× → 2.090× | +0.3% | 2.378× → 2.394× | -0.7% |
| SpMV ELLPACK, stock | 2.063× → 2.054× | +0.4% | 1.827× → 1.923× | -5.0% |
| SpMV CRS, small | 1.735× → 1.719× | +0.9% | 1.629× → 1.593× | +2.3% |
| SpMV CRS, stock | 1.680× → 1.697× | -1.0% | 1.577× → 1.673× | -5.7% |
| SpMV ELLPACK, small | 1.709× → 1.584× | +7.9% | 1.673× → 1.724× | -3.0% |
| SpMV ELLPACK, large | 1.362× → 1.519× | -10.3% | 1.113× → 1.137× | -2.1% |
| Radix Sort, small | 1.492× → 1.501× | -0.6% | 1.440× → 1.437× | +0.2% |
| MD Grid, small | 1.546× → 1.462× | +5.7% | 1.254× → 1.583× | -20.8% |
| MD KNN, small | 1.408× → 1.429× | -1.5% | 1.204× → 1.174× | +2.6% |
| Needleman–Wunsch, small | 1.125× → 1.388× | -18.9% | 1.618× → 1.352× | +19.7% |
| Stencil 3D, large | 1.302× → 1.328× | -1.9% | 1.306× → 1.300× | +0.5% |
| Radix Sort, large | 1.292× → 1.311× | -1.5% | 1.329× → 1.326× | +0.3% |
| Stencil 2D, large | 1.301× → 1.296× | +0.4% | 1.544× → 1.518× | +1.7% |
| SpMV CRS, large | 1.096× → 1.231× | -10.9% | 1.440× → 1.119× | +28.7% |
| MD Grid, stock | 1.208× → 1.219× | -0.9% | 1.164× → 1.129× | +3.1% |
| Merge Sort, small | 1.151× → 1.187× | -3.0% | 1.075× → 1.093× | -1.7% |
| Radix Sort, stock | 1.178× → 1.180× | -0.2% | 1.204× → 1.205× | -0.1% |
| MD Grid, large | 1.089× → 1.089× | 0.0% | 1.096× → 1.091× | +0.5% |
| Backprop, small | 1.043× → 1.018× | +2.5% | 1.038× → 1.019× | +1.9% |
| Backprop, stock | 1.019× → 1.002× | +1.7% | 1.013× → 1.000× | +1.3% |
| Backprop, large | 1.012× → 1.001× | +1.2% | 1.013× → 0.998× ✓ | +1.5% |
| Stencil 2D, small | 1.000× → 1.000× | 0.0% | 2.361× → 2.444× | -3.4% |
| Stencil 3D, small | 0.901× → 0.917× ✓ | -1.7% | 1.213× → 1.333× | -9.0% |
| Merge Sort, stock | 0.824× → 0.831× ✓ | -0.8% | 0.820× → 0.812× ✓ | +1.0% |
| MD KNN, stock | 0.898× → 0.826× ✓ | +8.8% | 0.951× → 0.843× ✓ | +12.9% |
| MD KNN, large | 0.822× → 0.805× ✓ | +2.1% | 0.724× → 0.804× ✓ | -9.9% |
| Merge Sort, large | 0.780× → 0.779× ✓ | +0.1% | 0.773× → 0.775× ✓ | -0.2% |
| Stencil 3D, stock | 0.748× → 0.751× ✓ | -0.4% | 0.703× → 0.691× ✓ | +1.7% |
| Needleman–Wunsch, stock | 0.551× → 0.549× ✓ | +0.5% | 0.595× → 0.600× ✓ | -0.8% |
| Needleman–Wunsch, large | 0.444× → 0.443× ✓ | +0.2% | 0.454× → 0.459× ✓ | -0.9% |

## Frozen stock holdout

The optimization result and selection were recorded before holdout qualification. All nine stock holdouts matched C from both artifact forms. The audit verified all 864 paired triplets.

Complete call geometric mean 3.192× → 3.187× (+0.1%). Upper 95% bound below 1× in 1/9 → 1/9.
Compiled entry geometric mean 3.173× → 3.155× (+0.6%). Upper 95% bound below 1× in 1/9 → 1/9.
Both boundaries 1/9 → 1/9.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.280× → 9.273× | +0.1% | 9.295× → 9.295× | 0.0% |
| AES | 9.181× → 9.181× | 0.0% | 10.239× → 10.239× | 0.0% |
| Viterbi | 8.243× → 8.215× | +0.3% | 8.279× → 8.256× | +0.3% |
| FFT Transpose | 6.744× → 6.872× | -1.9% | 6.665× → 6.720× | -0.8% |
| BFS Queue | 2.654× → 2.702× | -1.8% | 2.671× → 2.576× | +3.7% |
| BFS Bulk | 2.356× → 2.360× | -0.2% | 2.160× → 2.183× | -1.0% |
| GEMM Blocked | 2.442× → 2.322× | +5.1% | 2.302× → 2.208× | +4.3% |
| KMP | 1.737× → 1.741× | -0.2% | 1.741× → 1.750× | -0.6% |
| GEMM Cubic | 0.274× → 0.274× ✓ | 0.0% | 0.268× → 0.270× ✓ | -0.7% |
