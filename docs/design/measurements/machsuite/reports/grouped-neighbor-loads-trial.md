# Grouping ordered neighbor loads and guard checks

Compared `155dd33a6b` and `732cf9c9f5` against strict Clang 23.1.4 C on Apple M3.

Two neighboring elements from each admitted stream enter one SIMD register. A single horizontal test covers the two contributions for both independent origins. Every lane must admit the original arithmetic branch. Otherwise the original loop resumes with the initial cursor and sums.
The source order of multiplications, division and accumulation is unchanged. The fixed-entry placements and the matched first vector division complement the primary entry. Each layout has equal weight.
All 30 cases in original and decoded forms matched the Clang output. The 637 focused tests, 162 linked recovery checks and 64 independent memo checks passed.
The small compiled entry improved in all four placements. Its paired gain is 9.61% (95% interval +0.37% to +15.34%). The large complete call regressed 4.54% (−7.15% to −1.52%). The two shapes with optional packed spans had slower complete calls in each placement. Keep this broad measurement as a diagnostic and test the same emitted small loop while preserving the published schedule when additional packed storage is available. The timing does not isolate the cause of the difference. Holdout remained sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.688× → 2.614× | +2.8% | 2.680× → 2.891× | -7.3% |
| Stencil 2D, stock | 2.104× → 2.086× | +0.9% | 2.397× → 2.484× | -3.5% |
| MD Grid, small | 1.732× → 1.811× | -4.3% | 1.508× → 1.457× | +3.5% |
| SpMV ELLPACK, small | 1.718× → 1.634× | +5.2% | 1.621× → 1.587× | +2.2% |
| SpMV CRS, stock | 1.571× → 1.556× | +1.0% | 1.654× → 1.264× | +30.9% |
| Radix Sort, small | 1.488× → 1.509× | -1.4% | 1.460× → 1.450× | +0.7% |
| SpMV CRS, small | 1.474× → 1.487× | -0.9% | 1.544× → 1.508× | +2.4% |
| MD KNN, small | 1.412× → 1.487× | -5.0% | 1.268× → 1.254× | +1.2% |
| Stencil 2D, large | 1.396× → 1.338× | +4.3% | 1.560× → 1.602× | -2.6% |
| Needleman–Wunsch, small | 1.284× → 1.318× | -2.6% | 1.521× → 1.476× | +3.0% |
| SpMV ELLPACK, large | 1.311× → 1.316× | -0.4% | 1.936× → 1.977× | -2.1% |
| Radix Sort, large | 1.297× → 1.311× | -1.0% | 1.322× → 1.312× | +0.8% |
| MD Grid, stock | 1.190× → 1.288× | -7.7% | 1.239× → 1.249× | -0.8% |
| Radix Sort, stock | 1.176× → 1.184× | -0.7% | 1.218× → 1.225× | -0.5% |
| Stencil 3D, large | 1.154× → 1.161× | -0.6% | 1.079× → 1.086× | -0.6% |
| SpMV CRS, large | 1.247× → 1.146× | +8.8% | 1.296× → 1.460× | -11.3% |
| MD Grid, large | 1.094× → 1.118× | -2.2% | 1.092× → 1.076× | +1.5% |
| Stencil 2D, small | 0.991× → 1.062× | -6.6% | 2.202× → 2.226× | -1.1% |
| Merge Sort, small | 1.035× → 1.038× | -0.3% | 0.962× → 0.956× ✓ | +0.6% |
| Backprop, small | 0.979× → 0.980× ✓ | -0.1% | 0.975× → 0.972× ✓ | +0.3% |
| Backprop, large | 0.950× → 0.950× ✓ | 0.0% | 0.942× → 0.944× ✓ | -0.1% |
| Backprop, stock | 0.948× → 0.950× ✓ | -0.2% | 0.948× → 0.946× ✓ | +0.3% |
| MD KNN, large | 0.857× → 0.844× ✓ | +1.5% | 0.810× → 0.813× ✓ | -0.4% |
| Stencil 3D, small | 0.852× → 0.831× ✓ | +2.5% | 1.163× → 1.200× | -3.1% |
| MD KNN, stock | 0.800× → 0.786× ✓ | +1.7% | 0.916× → 1.008× | -9.1% |
| Merge Sort, stock | 0.738× → 0.742× ✓ | -0.5% | 0.715× → 0.728× ✓ | -1.7% |
| Stencil 3D, stock | 0.708× → 0.697× ✓ | +1.6% | 0.637× → 0.611× ✓ | +4.3% |
| Merge Sort, large | 0.695× → 0.693× ✓ | +0.3% | 0.689× → 0.685× ✓ | +0.5% |
| Needleman–Wunsch, stock | 0.564× → 0.553× ✓ | +2.0% | 0.592× → 0.592× ✓ | +0.1% |
| Needleman–Wunsch, large | 0.446× → 0.444× ✓ | +0.3% | 0.462× → 0.463× ✓ | -0.2% |


## MD Grid placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Case | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | First division matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.732× → 1.811× | -4.3% (-14.3% to +10.2%) | -15.3% (-18.4% to -3.1%) | +6.3% (-6.8% to +14.2%) | +13.7% (-0.7% to +28.9%) | -0.5% (-5.5% to +6.1%) |
| md-grid/small | Compiled entry | 1.508× → 1.457× | +3.5% (-11.9% to +20.9%) | +5.0% (-15.2% to +15.5%) | +14.2% (+1.5% to +19.9%) | +16.3% (-0.8% to +21.1%) | +9.6% (+0.4% to +15.3%) |
| md-grid/stock | Complete call | 1.190× → 1.288× | -7.7% (-14.5% to +19.0%) | -3.5% (-15.0% to +4.1%) | -6.4% (-14.5% to +21.0%) | -7.9% (-19.7% to +10.6%) | -6.4% (-11.1% to +5.0%) |
| md-grid/stock | Compiled entry | 1.239× → 1.249× | -0.8% (-13.8% to +20.9%) | +4.0% (-2.9% to +15.0%) | -3.5% (-16.3% to +0.7%) | -2.7% (-11.8% to +10.4%) | -0.8% (-5.8% to +6.3%) |
| md-grid/large | Complete call | 1.094× → 1.118× | -2.2% (-3.1% to +7.2%) | -11.4% (-13.4% to -1.2%) | -2.1% (-11.8% to -1.4%) | -2.2% (-7.3% to -1.4%) | -4.5% (-7.2% to -1.5%) |
| md-grid/large | Compiled entry | 1.092× → 1.076× | +1.5% (-2.1% to +13.0%) | -1.4% (-6.4% to +13.5%) | -2.2% (-8.7% to +10.0%) | -1.9% (-2.3% to -1.1%) | -1.0% (-3.0% to +4.3%) |

### Ratios across four matched placements

| Case | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| md-grid/small | Complete call | 1.678× | 1.687× | -0.5% (-5.5% to +6.1%) |
| md-grid/small | Compiled entry | 1.619× | 1.477× | +9.6% (+0.4% to +15.3%) |
| md-grid/stock | Complete call | 1.193× | 1.274× | -6.4% (-11.1% to +5.0%) |
| md-grid/stock | Compiled entry | 1.240× | 1.250× | -0.8% (-5.8% to +6.3%) |
| md-grid/large | Complete call | 1.073× | 1.124× | -4.5% (-7.2% to -1.5%) |
| md-grid/large | Compiled entry | 1.095× | 1.106× | -1.0% (-3.0% to +4.3%) |

## Reached paired-origin work

The first column counts the two-member arithmetic path in the linked code. Dynamic counts use the frozen fixture schedule, including probes that decline and replay. The transferred predicates here are the horizontal decisions for paired origins. Wide loads reduce the number of load instructions. Declined probes increase total bytes read.

| Case | Instructions for two admitted members | SIMD transfers | Coordinate loads | Additional bytes from declined probes |
| --- | ---: | ---: | ---: | ---: |
| md-grid/small | 68 → 62 | 1,692 → 1,092 | 5,076 → 3,276 | 1,872 |
| md-grid/stock | 68 → 62 | 6,837 → 4,151 | 20,511 → 12,453 | 5,328 |
| md-grid/large | 68 → 62 | 25,004 → 15,034 | 75,012 → 45,102 | 16,608 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.115× → 1.117× |
| Compiled entry | 1.180× → 1.179× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 9/30.
