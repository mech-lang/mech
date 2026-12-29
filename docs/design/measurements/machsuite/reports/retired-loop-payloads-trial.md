# Reuse of retired numeric backing inside compact loops

The broad candidate stays local. It improves Backprop at both timing boundaries and all three input sizes, with a confirmed improvement on all six primary comparisons. Primary complete-call upper bounds remain 1.000920× for stock and 1.001396× for large. Large ELLPACK and small Merge Sort regress with separate fixed-entry controls. The holdout stayed frozen.

This compares compiler 5123c09415 with 1b68efe03c against strict Clang 23.1.4 C on Apple M3. Each size and boundary uses 48 paired blocks. The primary campaign aligns the two compiled-entry addresses for all 30 cases. Each reported confidence interval treats the complete matched block as the resampling unit.

All 30 cases matched original and decoded C outputs. The 632 focused tests passed, including the new live-owner and exact-layout regression. Backprop publication and recovery checks passed in 114 comparisons each on automatic heaps, heaps with borrowed owner storage, and bounded workspaces.

The compiler selects the existing reuse policy for uninitialized eight-byte allocations inside loops using the register return ABI. When the ordinary small scratch pool is full, an eligible retired payload may stay in the invocation cache and satisfy a subsequent request for the exact layout. The cache holds at most eight payloads totaling 128 KiB. Each request still gets a fresh logical owner and the same accounting. Bounded workspaces use their source-order allocator.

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
| small | Complete call | 1.044× → 1.017×, +2.6% (+1.1% to +4.2%) | 1.009× → 0.983×, +2.6% (+1.1% to +4.3%) | 1.003× → 0.993×, +1.0% (-2.1% to +4.0%) |
| small | Compiled entry | 1.038× → 1.009×, +2.9% (+0.9% to +3.7%) | 0.996× → 0.977×, +1.9% (+0.4% to +3.9%) | 1.015× → 0.972×, +4.4% (+2.5% to +6.3%) |
| large | Complete call | 1.011× → 1.000×, +1.1% (+0.7% to +1.4%) | 1.009× → 1.003×, +0.6% (+0.1% to +1.3%) | 1.009× → 0.999×, +1.0% (+0.6% to +1.5%) |
| large | Compiled entry | 1.011× → 0.998×, +1.3% (+1.1% to +1.5%) | 1.009× → 0.996×, +1.3% (+0.8% to +1.9%) | 1.011× → 0.996×, +1.5% (+1.0% to +1.8%) |
| stock | Complete call | 1.016× → 0.997×, +1.9% (+1.5% to +2.2%) | 1.001× → 0.977×, +2.5% (+0.9% to +3.6%) | 1.003× → 0.984×, +2.0% (+1.0% to +2.9%) |
| stock | Compiled entry | 1.015× → 0.996×, +1.9% (+1.4% to +2.3%) | 0.992× → 0.982×, +1.0% (-0.3% to +2.0%) | 0.990× → 0.986×, +0.3% (-0.3% to +1.4%) |

## Equal-weight placement diagnostic

| Size | Complete call speedup and 95% interval | Compiled entry speedup and 95% interval |
| --- | ---: | ---: |
| small | +2.1% (+0.8% to +3.3%) | +3.1% (+2.0% to +4.0%) |
| stock | +2.1% (+1.5% to +2.6%) | +1.1% (+0.6% to +1.6%) |
| large | +0.9% (+0.6% to +1.2%) | +1.4% (+1.1% to +1.6%) |

## Regression placement checks

| Benchmark | Boundary | Fixed 0x2e00 | Fixed 0x2e80 |
| --- | --- | ---: | ---: |
| ellpack/large | Complete call | 1.472× → 2.236×, -34.2% (-38.0% to -31.5%) | 1.497× → 1.426×, +5.0% (-1.1% to +11.5%) |
| ellpack/large | Compiled entry | 1.362× → 2.123×, -35.8% (-40.7% to -33.1%) | 1.315× → 1.805×, -27.2% (-37.2% to -10.7%) |
| merge/small | Complete call | 1.201× → 1.262×, -4.9% (-9.0% to -1.2%) | 1.183× → 1.748×, -32.3% (-36.6% to -28.9%) |
| merge/small | Compiled entry | 1.102× → 1.683×, -34.5% (-37.1% to -32.1%) | 1.124× → 1.193×, -5.7% (-9.1% to -1.9%) |

All 72 pairs match entry addresses and the numerical instructions in their linked Objects after relocations. Backprop's column product starts at the same address in 0/18 pairs.

## Optimization set

Complete call geometric mean 1.139× → 1.174× (-2.9%). Upper 95% bound below 1× in 8/30 → 7/30.
Compiled entry geometric mean 1.176× → 1.209× (-2.7%). Upper 95% bound below 1× in 6/30 → 9/30.
Both boundaries 6/30 → 7/30.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Stencil 2D, stock | 2.058× → 2.258× | -8.9% | 2.417× → 2.375× | +1.8% |
| SpMV ELLPACK, large | 1.446× → 2.231× | -35.2% | 1.181× → 1.211× | -2.5% |
| SpMV ELLPACK, small | 1.662× → 1.913× | -13.1% | 1.650× → 1.784× | -7.5% |
| SpMV ELLPACK, stock | 2.026× → 1.799× | +12.6% | 1.849× → 2.104× | -12.1% |
| Radix Sort, small | 1.501× → 1.676× | -10.5% | 1.442× → 1.618× | -10.9% |
| SpMV CRS, small | 1.742× → 1.652× | +5.5% | 1.730× → 1.499× | +15.4% |
| MD Grid, small | 1.559× → 1.617× | -3.6% | 1.270× → 1.503× | -15.5% |
| SpMV CRS, stock | 1.708× → 1.591× | +7.3% | 1.569× → 1.677× | -6.4% |
| Merge Sort, small | 1.157× → 1.417× | -18.3% | 1.082× → 1.530× | -29.3% |
| MD KNN, small | 1.352× → 1.415× | -4.5% | 1.256× → 1.225× | +2.6% |
| Stencil 3D, large | 1.320× → 1.340× | -1.5% | 1.306× → 1.332× | -1.9% |
| Stencil 2D, large | 1.320× → 1.333× | -1.0% | 1.512× → 1.537× | -1.7% |
| Radix Sort, large | 1.294× → 1.301× | -0.6% | 1.321× → 1.329× | -0.6% |
| Needleman–Wunsch, small | 1.165× → 1.255× | -7.2% | 1.643× → 1.348× | +21.9% |
| Radix Sort, stock | 1.194× → 1.195× | 0.0% | 1.207× → 1.215× | -0.7% |
| MD Grid, stock | 1.227× → 1.179× | +4.1% | 1.059× → 1.206× | -12.2% |
| Stencil 2D, small | 1.000× → 1.147× | -12.8% | 2.500× → 2.555× | -2.2% |
| SpMV CRS, large | 1.163× → 1.112× | +4.6% | 1.402× → 1.465× | -4.3% |
| MD Grid, large | 1.084× → 1.078× | +0.6% | 1.090× → 1.090× | 0.0% |
| Stencil 3D, small | 0.945× → 1.062× | -11.0% | 1.211× → 1.342× | -9.8% |
| Backprop, small | 1.044× → 1.017× | +2.6% | 1.038× → 1.009× | +2.9% |
| Backprop, large | 1.011× → 1.000× | +1.1% | 1.011× → 0.998× ✓ | +1.3% |
| Backprop, stock | 1.016× → 0.997× | +1.9% | 1.015× → 0.996× ✓ | +1.9% |
| Merge Sort, stock | 0.850× → 0.854× ✓ | -0.6% | 0.818× → 0.828× ✓ | -1.3% |
| MD KNN, large | 0.838× → 0.849× ✓ | -1.3% | 0.714× → 0.781× ✓ | -8.5% |
| MD KNN, stock | 0.939× → 0.805× ✓ | +16.7% | 0.974× → 0.862× ✓ | +13.0% |
| Merge Sort, large | 0.781× → 0.779× ✓ | +0.3% | 0.776× → 0.773× ✓ | +0.4% |
| Stencil 3D, stock | 0.748× → 0.746× ✓ | +0.2% | 0.681× → 0.696× ✓ | -2.2% |
| Needleman–Wunsch, stock | 0.546× → 0.543× ✓ | +0.5% | 0.598× → 0.592× ✓ | +1.0% |
| Needleman–Wunsch, large | 0.436× → 0.438× ✓ | -0.5% | 0.458× → 0.459× ✓ | -0.2% |
