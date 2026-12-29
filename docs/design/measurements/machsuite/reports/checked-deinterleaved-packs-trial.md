# Checked integer input packing

The trial remained local. Large complete calls and compiled entry both slowed with either internal loop held at the same address. Small compiled entry gained at one alternate entry placement. The primary small and stock entry estimates were inconclusive. The accepted compiler remains a1917dacaa. The holdout stayed frozen.

Compared a1917dacaa and 27b90b62cb with strict Clang 23.1.4 C on Apple M3.
Both timing boundaries use 48 interleaved blocks at each size.
The placement diagnostics have their own fixed schedules and confidence intervals.

All 30 cases matched the C outputs from source and decoded artifacts. 630 focused compiler tests, 37 Cranelift AArch64 tests, 1,544 linked recovery checks and 576 independently checked signed and nonnegative window calls passed.

The first full test run recorded an intermittent retained-map work-budget failure. The complete serial rerun passed on the same executable.

Four ARM structure loads extract low and upper halfwords from 32 immutable I64 words. The low halves are written directly to the private packed bank. The fast path checks the original upper bits and the proved nonnegative cap. The original signed scan resumes at the first group that needs it. Input and result sizes, arithmetic and replay semantics are preserved.

| Size | Packing-loop instructions | Signed-loop instructions | Numerical-loop instructions | Leaf bytes by disassembly |
| --- | ---: | ---: | ---: | ---: |
| large | 46 → 32 | 46 | 109 → 109 | 1880 → 2028 |
| small | 46 → 32 | 46 | 101 → 101 | 1712 → 1856 |
| stock | 46 → 32 | 46 | 105 → 105 | 1740 → 1900 |

## Stock and scaled-size profiles

| Size | Previous pack share at both periods | Trial pack share at both periods |
| --- | ---: | ---: |
| large | 29.6%, 28.6% | 31.0%, 34.6% |
| small | 26.8%, 25.1% | 35.2%, 35.1% |
| stock | 33.0%, 32.8% | 35.4%, 34.4% |

The sampling executables use the same numerical machine words as both measured workers. Instruction samples in the new scan concentrate at the four-way loads, their dependent stores, the reduction of the upper bits and the vector-to-integer guard transfer.


## Timing and layout diagnostics

| Case | Boundary | Primary Mech/C | Primary speedup and 95% interval | Offset 0x2e00 | Offset 0x2e80 | Matched arithmetic loop | Matched packing loop |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| large | Complete call | 1.305× → 1.375× | -5.1% (-6.5% to -2.9%) | 1.378× → 1.383× -0.4% (-4.0% to +2.5%) | 1.337× → 1.377× -2.9% (-5.2% to -1.0%) | 1.330× → 1.391× -4.4% (-6.0% to -1.8%) | 1.342× → 1.384× -3.0% (-5.1% to -0.1%) |
| large | Compiled entry | 1.537× → 1.595× | -3.6% (-5.4% to -1.1%) | 1.554× → 1.612× -3.6% (-5.3% to -1.5%) | 1.556× → 1.617× -3.8% (-5.6% to -2.0%) | 1.571× → 1.638× -4.1% (-6.9% to -1.8%) | 1.580× → 1.623× -2.7% (-5.6% to -0.4%) |
| small | Complete call | 1.010× → 1.105× | -8.6% (-15.3% to -2.6%) | 1.098× → 1.138× -3.5% (-9.1% to +0.9%) | 1.019× → 1.106× -7.8% (-15.5% to 0.0%) | 1.086× → 1.124× -3.4% (-10.7% to +5.3%) | 1.019× → 1.093× -6.8% (-12.7% to -0.8%) |
| small | Compiled entry | 2.470× → 2.646× | -6.7% (-11.1% to +2.3%) | 2.531× → 2.677× -5.5% (-10.4% to +4.6%) | 2.684× → 2.427× +10.6% (+4.7% to +14.6%) | 2.448× → 2.632× -7.0% (-15.2% to 0.0%) | 2.367× → 2.263× +4.6% (-4.4% to +9.6%) |
| stock | Complete call | 2.139× → 2.119× | +0.9% (-3.7% to +4.8%) | 2.120× → 2.177× -2.6% (-5.8% to +0.6%) | 2.107× → 2.069× +1.8% (-3.0% to +5.6%) | 2.095× → 2.076× +0.9% (-3.9% to +3.4%) | 1.988× → 2.037× -2.5% (-5.5% to +0.6%) |
| stock | Compiled entry | 2.432× → 2.474× | -1.7% (-5.3% to +1.4%) | 2.474× → 2.586× -4.3% (-8.8% to +0.7%) | 2.534× → 2.500× +1.4% (-4.0% to +5.1%) | 2.474× → 2.491× -0.7% (-2.7% to +2.1%) | 2.479× → 2.412× +2.8% (-0.3% to +8.0%) |

## All 30 optimization cases

Complete call geometric mean 1.142× → 1.157×, -1.3%. 8/30 trial cases have an upper 95% bound below 1×.
Compiled entry geometric mean 1.161× → 1.167×, -0.5%. 7/30 trial cases have an upper 95% bound below 1×.

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.344× → 2.620× | -10.5% | 1.564× → 1.524× | +2.6% |
| Stencil 2D, stock | 2.139× → 2.119× | +0.9% | 2.432× → 2.474× | -1.7% |
| SpMV CRS, stock | 1.758× → 1.798× | -2.2% | 1.220× → 1.239× | -1.6% |
| MD Grid, small | 1.557× → 1.747× | -10.9% | 1.433× → 1.474× | -2.7% |
| SpMV ELLPACK, small | 1.658× → 1.715× | -3.3% | 1.725× → 1.586× | +8.7% |
| SpMV CRS, small | 1.591× → 1.591× | 0.0% | 1.537× → 1.556× | -1.2% |
| Radix Sort, small | 1.491× → 1.481× | +0.7% | 1.472× → 1.461× | +0.7% |
| MD KNN, small | 1.525× → 1.475× | +3.4% | 1.189× → 1.213× | -1.9% |
| Stencil 2D, large | 1.305× → 1.375× | -5.1% | 1.537× → 1.595× | -3.6% |
| Radix Sort, large | 1.324× → 1.335× | -0.8% | 1.374× → 1.376× | -0.2% |
| Stencil 3D, large | 1.346× → 1.326× | +1.5% | 1.315× → 1.312× | +0.2% |
| MD Grid, stock | 1.261× → 1.308× | -3.6% | 1.126× → 1.276× | -11.8% |
| Needleman–Wunsch, small | 1.293× → 1.295× | -0.2% | 1.355× → 1.355× | 0.0% |
| SpMV ELLPACK, large | 1.296× → 1.231× | +5.2% | 1.512× → 1.445× | +4.6% |
| Radix Sort, stock | 1.174× → 1.183× | -0.7% | 1.216× → 1.220× | -0.3% |
| Merge Sort, small | 1.162× → 1.180× | -1.6% | 1.068× → 1.080× | -1.1% |
| SpMV CRS, large | 1.174× → 1.149× | +2.2% | 1.347× → 1.355× | -0.5% |
| Stencil 2D, small | 1.010× → 1.105× | -8.6% | 2.470× → 2.646× | -6.7% |
| MD Grid, large | 1.035× → 1.029× | +0.6% | 1.050× → 1.055× | -0.5% |
| Backprop, small | 1.021× → 1.009× | +1.2% | 1.007× → 1.004× | +0.3% |
| Backprop, large | 1.009× → 1.006× | +0.3% | 1.004× → 1.004× | +0.1% |
| Backprop, stock | 0.996× → 1.001× | -0.5% | 1.003× → 1.002× | +0.1% |
| MD KNN, stock | 0.916× → 0.896× ✓ | +2.2% | 0.959× → 0.953× ✓ | +0.6% |
| Stencil 3D, small | 0.866× → 0.866× ✓ | 0.0% | 1.105× → 1.132× | -2.3% |
| MD KNN, large | 0.837× → 0.855× ✓ | -2.1% | 0.736× → 0.731× ✓ | +0.7% |
| Merge Sort, stock | 0.843× → 0.850× ✓ | -0.8% | 0.814× → 0.820× ✓ | -0.7% |
| Merge Sort, large | 0.794× → 0.820× ✓ | -3.2% | 0.808× → 0.784× ✓ | +3.1% |
| Stencil 3D, stock | 0.732× → 0.739× ✓ | -0.9% | 0.681× → 0.674× ✓ | +1.0% |
| Needleman–Wunsch, stock | 0.539× → 0.538× ✓ | +0.1% | 0.604× → 0.605× ✓ | -0.1% |
| Needleman–Wunsch, large | 0.442× → 0.444× ✓ | -0.4% | 0.461× → 0.462× ✓ | -0.2% |
