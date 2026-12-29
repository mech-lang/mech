# MachSuite fixed sparse row experiment

Previous compiler `e6c5107c5c` and trial `c426862f02` against strict Clang 23.1.4 C on Apple M3.

The broad short-suffix schedule produced no confirmed primary gain and slowed stock on both boundaries. It improved large compiled entry at both alternate addresses. Preserve the positive large evidence and the primary stock losses for a separate size-sensitive implementation.

All 30 optimization cases used the established 48 matched blocks at both timing boundaries. The three ELLPACK cases were the only changed binaries. All 628 focused tests, 48,192 direct fixture checks, and 1,356 linked checks passed, including exceptional floating values, invalid indices, allocation denial and recovery. The holdout stayed frozen.

| Optimization set | Previous Mech/C | Trial Mech/C | Speedup | Strict parity count |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.230× | 1.232× | -0.2% | 7/30 |
| Compiled entry | 1.292× | 1.279× | +1.0% | 6/30 |

## All optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 1.748× → 2.496× | -30.0% | 1.824× → 2.111× | -13.6% |
| Stencil 2D, stock | 1.958× → 1.934× | +1.2% | 2.420× → 2.419× | 0.0% |
| SpMV CRS, stock | 2.258× → 1.859× | +21.4% | 1.398× → 1.231× | +13.6% |
| MD Grid, small | 1.683× → 1.677× | +0.3% | 1.706× → 1.870× | -8.7% |
| SpMV CRS, small | 1.632× → 1.618× | +0.9% | 1.574× → 1.525× | +3.2% |
| SpMV ELLPACK, small | 1.607× → 1.607× | 0.0% | 1.500× → 1.562× | -4.0% |
| MD KNN, small | 1.618× → 1.571× | +3.0% | 1.373× → 1.343× | +2.2% |
| Radix Sort, small | 1.475× → 1.488× | -0.9% | 1.440× → 1.446× | -0.5% |
| MD Grid, stock | 1.446× → 1.483× | -2.4% | 1.410× → 1.331× | +6.0% |
| Needleman–Wunsch, small | 1.591× → 1.468× | +8.4% | 1.771× → 1.783× | -0.7% |
| MD Grid, large | 1.427× → 1.409× | +1.3% | 1.351× → 1.397× | -3.3% |
| SpMV ELLPACK, large | 1.434× → 1.350× | +6.2% | 1.857× → 1.785× | +4.0% |
| Backprop, large | 1.216× → 1.339× | -9.1% | 1.046× → 1.046× | 0.0% |
| Stencil 3D, large | 1.362× → 1.329× | +2.5% | 1.316× → 1.310× | +0.4% |
| Stencil 2D, large | 1.333× → 1.316× | +1.3% | 1.552× → 1.599× | -2.9% |
| Radix Sort, large | 1.332× → 1.304× | +2.1% | 1.327× → 1.322× | +0.4% |
| Radix Sort, stock | 1.183× → 1.178× | +0.5% | 1.224× → 1.237× | -1.1% |
| Merge Sort, small | 1.180× → 1.162× | +1.5% | 1.073× → 1.076× | -0.3% |
| SpMV CRS, large | 1.147× → 1.124× | +2.0% | 1.600× → 1.400× | +14.3% |
| Backprop, small | 1.111× → 1.110× | +0.1% | 1.368× → 1.124× | +21.7% |
| Stencil 2D, small | 1.094× → 1.059× | +3.2% | 2.251× → 2.251× | 0.0% |
| Backprop, stock | 1.053× → 1.053× | 0.0% | 1.060× → 1.062× | -0.1% |
| MD KNN, stock | 1.035× → 1.012× | +2.3% | 1.056× → 1.070× | -1.3% |
| MD KNN, large | 0.922× → 0.937× ✓ | -1.6% | 0.892× → 0.909× ✓ | -1.8% |
| Stencil 3D, small | 0.859× → 0.923× ✓ | -6.9% | 1.231× → 1.141× | +7.9% |
| Merge Sort, stock | 0.826× → 0.826× ✓ | 0.0% | 0.817× → 0.812× ✓ | +0.6% |
| Needleman–Wunsch, stock | 0.791× → 0.799× ✓ | -1.0% | 0.886× → 0.883× ✓ | +0.3% |
| Merge Sort, large | 0.778× → 0.779× ✓ | 0.0% | 0.771× → 0.773× ✓ | -0.2% |
| Stencil 3D, stock | 0.752× → 0.767× ✓ | -1.8% | 0.696× → 0.693× ✓ | +0.5% |
| Needleman–Wunsch, large | 0.694× → 0.695× ✓ | -0.1% | 0.800× → 0.808× ✓ | -1.0% |

## Sparse row instructions and placement diagnostics

The fixed loop tests short suffixes over raw 64-bit words in integer registers. A nonzero record enters the checked gather with the same loaded keys. The weights and arithmetic are unchanged. The loop eliminates the SIMD-to-integer test and the three suffix-key pair reloads on the unpadded path. The short-suffix guard uses more load and OR instructions. Longer fixed suffixes retain the vector test.

| Size | Reached row instructions | Branches | Indirect reads |
| --- | ---: | ---: | ---: |
| Small | 12,892 → 14,567 | 1,746 → 1,746 | 1,096 |
| Stock | 27,009 → 30,242 | 3,532 → 3,532 | 2,426 |
| Large | 54,034 → 60,500 | 7,065 → 7,065 | 4,852 |

The counts use the actual emitted row branches and fixture values. Root and numerical function addresses match inside each pair. The two additional fixed offsets provide separate placement diagnostics. Each uses all 48 preselected blocks, with every output verified and all six execution orders equally represented.

| Size | Boundary | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | +0.0% (-5.0% to +9.7%) | +3.0% (-6.1% to +8.6%) | +5.5% (-4.9% to +9.7%) |
| Small | Compiled entry | -4.0% (-9.9% to +8.3%) | -3.9% (-12.5% to +4.1%) | -4.1% (-6.2% to +5.5%) |
| Stock | Complete call | -30.0% (-36.5% to -5.2%) | -15.9% (-30.8% to -0.4%) | +17.6% (-1.8% to +41.2%) |
| Stock | Compiled entry | -13.6% (-22.6% to -0.5%) | +34.9% (+20.7% to +89.8%) | +9.0% (-1.4% to +17.0%) |
| Large | Complete call | +6.2% (-2.3% to +17.3%) | +24.5% (+11.4% to +39.0%) | +1.8% (-5.5% to +9.3%) |
| Large | Compiled entry | +4.0% (-9.5% to +24.7%) | +72.9% (+55.9% to +84.2%) | +15.3% (+4.0% to +23.1%) |
