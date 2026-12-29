# Grouping ordered neighbor loads and guard checks

Compared `155dd33a6b` and `2e29fc366b` against strict Clang 23.1.4 C on Apple M3.

The direct schedule retains the earlier small object. The stock and large programs have a separate packed traversal, so their original native code is restored byte for byte. The fresh timing below includes all four planned placements.
Two neighboring elements from each admitted stream enter one SIMD register. A single horizontal test covers the two contributions for both independent origins. Every lane must admit the original arithmetic branch. Otherwise the original loop resumes with the initial cursor and sums.
The source order of multiplications, division and accumulation is unchanged. The fixed-entry placements and the matched first vector division complement the primary entry. Each layout has equal weight.
All 30 cases in original and decoded forms matched the Clang output. The 637 focused tests, 162 linked recovery checks and 64 independent memo checks passed.
Saved for further work. The fresh four-placement effects are +4.69% on complete calls and +1.65% at entry. Both intervals span zero. The earlier direct worker had a supported entry gain. All 24 corresponding before, after and Clang worker hashes agree across trials. Including both measurements at equal layout and trial weights gives 1.648× → 1.615× (+2.04%, 95% −2.13% to +5.40%) complete and 1.539× → 1.458× (+5.56%, −0.60% to +9.21%) entry. No supported regression. The broader change slowed large complete calls. The direct change restores stock and large exactly. Keep both patches for a distinct mechanism that removes more work. No holdout opened.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.307× → 2.161× | +6.7% | 2.719× → 2.835× | -4.1% |
| Stencil 2D, stock | 2.049× → 2.018× | +1.5% | 2.420× → 2.420× | 0.0% |
| MD Grid, small | 1.646× → 1.635× | +0.7% | 1.428× → 1.406× | +1.6% |
| MD KNN, small | 1.521× → 1.571× | -3.2% | 1.261× → 1.277× | -1.2% |
| SpMV ELLPACK, small | 1.667× → 1.555× | +7.2% | 1.467× → 1.517× | -3.3% |
| SpMV CRS, stock | 1.564× → 1.549× | +1.0% | 1.566× → 1.623× | -3.5% |
| SpMV CRS, small | 1.559× → 1.530× | +1.9% | 1.483× → 1.518× | -2.3% |
| Radix Sort, small | 1.482× → 1.493× | -0.8% | 1.451× → 1.451× | 0.0% |
| Stencil 2D, large | 1.330× → 1.316× | +1.0% | 1.547× → 1.536× | +0.7% |
| Radix Sort, large | 1.300× → 1.300× | 0.0% | 1.324× → 1.320× | +0.3% |
| MD Grid, stock | 1.299× → 1.275× | +1.9% | 1.216× → 1.218× | -0.1% |
| Needleman–Wunsch, small | 1.263× → 1.270× | -0.5% | 1.439× → 1.418× | +1.5% |
| Radix Sort, stock | 1.196× → 1.183× | +1.1% | 1.223× → 1.216× | +0.6% |
| SpMV ELLPACK, large | 1.157× → 1.167× | -0.9% | 1.988× → 1.912× | +4.0% |
| Stencil 3D, large | 1.131× → 1.151× | -1.7% | 1.132× → 1.118× | +1.2% |
| SpMV CRS, large | 1.100× → 1.124× | -2.1% | 1.361× → 1.252× | +8.7% |
| MD Grid, large | 1.099× → 1.100× | -0.2% | 1.078× → 1.086× | -0.8% |
| Stencil 2D, small | 1.019× → 1.028× | -0.9% | 2.367× → 2.263× | +4.6% |
| Merge Sort, small | 1.012× → 1.018× | -0.6% | 0.944× → 0.935× ✓ | +0.9% |
| Backprop, small | 0.984× → 0.984× ✓ | +0.1% | 0.979× → 0.967× ✓ | +1.3% |
| Backprop, stock | 0.951× → 0.951× ✓ | -0.1% | 0.946× → 0.946× ✓ | 0.0% |
| Backprop, large | 0.950× → 0.950× ✓ | -0.1% | 0.947× → 0.946× ✓ | +0.1% |
| Stencil 3D, small | 0.868× → 0.905× ✓ | -4.1% | 1.263× → 1.224× | +3.2% |
| MD KNN, large | 0.867× → 0.858× ✓ | +1.0% | 0.804× → 0.807× ✓ | -0.4% |
| MD KNN, stock | 0.799× → 0.808× ✓ | -1.2% | 0.934× → 0.915× ✓ | +2.2% |
| Merge Sort, stock | 0.729× → 0.736× ✓ | -0.9% | 0.722× → 0.720× ✓ | +0.4% |
| Stencil 3D, stock | 0.710× → 0.713× ✓ | -0.5% | 0.609× → 0.618× ✓ | -1.3% |
| Merge Sort, large | 0.696× → 0.694× ✓ | +0.2% | 0.688× → 0.691× ✓ | -0.3% |
| Needleman–Wunsch, stock | 0.545× → 0.539× ✓ | +1.1% | 0.598× → 0.594× ✓ | +0.7% |
| Needleman–Wunsch, large | 0.439× → 0.443× ✓ | -0.9% | 0.459× → 0.456× ✓ | +0.7% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.646× → 1.635× | +0.7% (-16.0% to +9.4%) | 0.0% (-8.3% to +3.4%) | +0.9% (-8.4% to +7.3%) | +18.2% (+7.7% to +26.0%) | +4.7% (-1.8% to +7.8%) |
| md-grid/small | Compiled entry | 1.428× → 1.406× | +1.6% (-13.8% to +16.3%) | +3.3% (-12.7% to +15.1%) | +3.9% (-12.7% to +10.7%) | -2.1% (-14.0% to +12.8%) | +1.6% (-5.4% to +7.4%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.618× | 1.546× | +4.7% (-1.8% to +7.8%) |
| md-grid/small | Compiled entry | 1.464× | 1.440× | +1.6% (-5.4% to +7.4%) |

## Reached paired-origin work

The first column counts the two-member arithmetic path in the linked code. Dynamic counts use the frozen fixture schedule, including probes that decline and replay. The transferred predicates here are the horizontal decisions for paired origins. Wide loads reduce the number of load instructions. Declined probes increase total bytes read.

| Case | Instructions for two admitted members | SIMD transfers | Coordinate loads | Additional bytes from declined probes |
| --- | ---: | ---: | ---: | ---: |
| md-grid/small | 68 → 62 | 1,692 → 1,092 | 5,076 → 3,276 | 1,872 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.101× → 1.099× |
| Compiled entry | 1.177× → 1.171× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.
