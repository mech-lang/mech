# Padded halfword stencil rows

Compared `6199f33732` and `c4c290fbcf` against strict Clang 23.1.4 C on Apple M3.

The range-proved halfword lowering uses a single eight-lane group for a short interior row. The packed bank includes initialized padding. Only the proved interior cells are stored. The private result-buffer offset is checked for the slower advance of the padded halfword bank.
Small Stencil 3D uses 39 reached instructions per interior row, down from 59. The full trace runs 11,211 instructions, down from 15,487. Issued packed reads move from 32,928 to 21,952 bytes and packed writes from 8,120 to 4,064 bytes. Input scans read the same source span. Every result is stored once and each packed read precedes any overlapping result store.
Outside the halfword admission bound the original word path runs after one extra scan. At plus or minus 5,462 that path reaches 18,497 instructions versus 15,487 before. Both routes preserve the original heap reservation and exact output.
All 30 original and decoded benchmarks matched strict Clang C. The 634 native tests, 720 independent native shape checks and 1,832 linked recovery comparisons passed. The synthetic shapes cover four through seven interior cells and both sides of the signed sum bound.
Archived as a diagnostic. The four placement controls give a 5.14% compiled-entry loss (95% interval −9.25% to −2.14%). Complete calls are inconclusive. The holdout remained sealed. The published compiler is retained.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.923× → 3.000× | -2.6% | 2.938× → 2.979× | -1.4% |
| Stencil 2D, stock | 2.062× → 2.094× | -1.5% | 2.383× → 2.417× | -1.4% |
| SpMV CRS, stock | 1.689× → 1.631× | +3.5% | 1.236× → 1.441× | -14.3% |
| MD Grid, small | 1.699× → 1.608× | +5.7% | 1.384× → 1.304× | +6.2% |
| SpMV CRS, small | 1.516× → 1.515× | 0.0% | 1.592× → 1.574× | +1.2% |
| SpMV ELLPACK, small | 1.554× → 1.500× | +3.6% | 1.650× → 1.667× | -1.0% |
| Radix Sort, small | 1.489× → 1.484× | +0.3% | 1.456× → 1.470× | -1.0% |
| MD KNN, small | 1.500× → 1.464× | +2.5% | 1.235× → 1.281× | -3.6% |
| Stencil 2D, large | 1.321× → 1.334× | -1.0% | 1.532× → 1.498× | +2.3% |
| Needleman–Wunsch, small | 1.347× → 1.311× | +2.7% | 1.403× → 1.409× | -0.4% |
| Radix Sort, large | 1.299× → 1.287× | +1.0% | 1.307× → 1.319× | -0.9% |
| Radix Sort, stock | 1.181× → 1.184× | -0.3% | 1.240× → 1.239× | 0.0% |
| MD Grid, stock | 1.298× → 1.178× | +10.2% | 1.094× → 1.188× | -7.9% |
| Merge Sort, small | 1.181× → 1.175× | +0.5% | 1.099× → 1.099× | 0.0% |
| SpMV CRS, large | 1.164× → 1.169× | -0.4% | 1.228× → 1.283× | -4.3% |
| Stencil 3D, large | 1.149× → 1.129× | +1.8% | 1.130× → 1.121× | +0.8% |
| SpMV ELLPACK, large | 1.181× → 1.117× | +5.7% | 1.923× → 1.923× | 0.0% |
| MD Grid, large | 0.969× → 1.089× | -11.0% | 1.035× → 1.092× | -5.1% |
| Backprop, small | 0.966× → 0.970× ✓ | -0.4% | 0.958× → 0.958× ✓ | 0.0% |
| Stencil 2D, small | 0.944× → 0.963× | -1.9% | 2.167× → 2.167× | 0.0% |
| Backprop, stock | 0.945× → 0.947× ✓ | -0.2% | 0.942× → 0.943× ✓ | -0.1% |
| Backprop, large | 0.948× → 0.947× ✓ | +0.2% | 0.944× → 0.942× ✓ | +0.2% |
| Merge Sort, stock | 0.841× → 0.835× ✓ | +0.6% | 0.826× → 0.829× ✓ | -0.4% |
| Stencil 3D, small | 0.789× → 0.827× ✓ | -4.6% | 1.159× → 1.263× | -8.3% |
| MD KNN, stock | 0.804× → 0.807× ✓ | -0.3% | 0.968× → 0.956× ✓ | +1.2% |
| MD KNN, large | 0.788× → 0.803× ✓ | -1.9% | 0.750× → 0.767× ✓ | -2.2% |
| Merge Sort, large | 0.780× → 0.781× ✓ | -0.1% | 0.770× → 0.771× ✓ | 0.0% |
| Stencil 3D, stock | 0.680× → 0.676× ✓ | +0.7% | 0.610× → 0.619× ✓ | -1.4% |
| Needleman–Wunsch, stock | 0.546× → 0.548× ✓ | -0.5% | 0.596× → 0.592× ✓ | +0.6% |
| Needleman–Wunsch, large | 0.442× → 0.450× ✓ | -1.7% | 0.464× → 0.465× ✓ | -0.2% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 0.789× → 0.827× | -4.6% (-12.1% to +4.9%) | -7.9% (-15.4% to +2.5%) | +3.5% (-2.5% to +14.4%) | +11.8% (0.0% to +17.9%) | +0.4% (-3.8% to +5.4%) |
| small | Compiled entry | 1.159× → 1.263× | -8.3% (-16.8% to -2.1%) | +5.1% (-1.2% to +11.7%) | -13.4% (-20.0% to -7.5%) | -3.0% (-12.5% to +3.1%) | -5.1% (-9.2% to -2.1%) |

## Reached numerical instructions

| Size | Previous → new | Removed |
| --- | ---: | ---: |
| small | 15,487 → 11,211 | 4,276 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.114× → 1.111× |
| Compiled entry | 1.169× → 1.186× |

Cases below the unrounded upper 95% bound at both boundaries went from 9/30 to 10/30.

## Numerical leaf and entry diagnostics

The first two diagnostics use the same input and output addresses for both leaves in one process. They match the within-page arithmetic or admission loop address. The full leaves are byte-identical to the measured Objects. The admission variants return immediately after the exact checked packing and verify the resulting private banks byte for byte. The last diagnostic times the original numerical leaf within the linked entry, using a relocated call wrapper. Its leaf is 256 bytes later than the original link at both entry offsets. All instrumented input and output addresses are page-aligned. These are diagnostic speedups relative to the published Mech compiler for A/B and relative to the identical path for A/A.

| Diagnostic | Component | Placement | Pair | Speedup (95% interval) |
| --- | --- | ---: | --- | ---: |
| Repeated leaf on shared buffers | full | 0x2d30 | AA | +1.4% (-0.3% to +2.9%) |
| Repeated leaf on shared buffers | full | 0x2d30 | AB | +26.1% (+24.3% to +27.4%) |
| Repeated leaf on shared buffers | full | 0x2db0 | AA | -0.6% (-2.0% to +2.2%) |
| Repeated leaf on shared buffers | full | 0x2db0 | AB | +24.8% (+23.1% to +25.7%) |
| Repeated leaf on shared buffers | admission | 0x2d30 | AA | 0.0% (-1.3% to +3.2%) |
| Repeated leaf on shared buffers | admission | 0x2d30 | AB | +2.0% (+1.2% to +6.0%) |
| Repeated leaf on shared buffers | admission | 0x2db0 | AA | +0.1% (-2.8% to +1.6%) |
| Repeated leaf on shared buffers | admission | 0x2db0 | AB | +2.2% (+0.8% to +3.4%) |
| One leaf call after the cache walk | full | 0x2d30 | AA | +0.1% (-6.6% to +7.2%) |
| One leaf call after the cache walk | full | 0x2d30 | AB | +16.6% (+7.9% to +16.8%) |
| One leaf call after the cache walk | full | 0x2db0 | AA | +7.2% (0.0% to +11.1%) |
| One leaf call after the cache walk | full | 0x2db0 | AB | +16.8% (+7.9% to +16.8%) |
| One leaf call after the cache walk | admission | 0x2d30 | AA | 0.0% (-0.2% to +0.5%) |
| One leaf call after the cache walk | admission | 0x2d30 | AB | 0.0% (-0.5% to +0.5%) |
| One leaf call after the cache walk | admission | 0x2db0 | AA | +0.5% (-0.5% to +0.5%) |
| One leaf call after the cache walk | admission | 0x2db0 | AB | +0.5% (0.0% to +0.5%) |
| Instrumented compiled entry | entry | 0x2e00 | AA | -3.8% (-11.9% to +5.1%) |
| Instrumented compiled entry | leaf | 0x2e00 | AA | -8.7% (-13.8% to 0.0%) |
| Instrumented compiled entry | outside | 0x2e00 | AA | +0.1% (-12.4% to +18.1%) |
| Instrumented compiled entry | entry | 0x2e00 | AB | +13.7% (+3.9% to +22.9%) |
| Instrumented compiled entry | leaf | 0x2e00 | AB | +22.7% (+8.3% to +30.2%) |
| Instrumented compiled entry | outside | 0x2e00 | AB | 0.0% (-19.3% to +23.3%) |
| Instrumented compiled entry | entry | 0x2e80 | AB | +1.2% (-10.9% to +6.5%) |
| Instrumented compiled entry | leaf | 0x2e80 | AB | -3.7% (-16.1% to +8.1%) |
| Instrumented compiled entry | outside | 0x2e80 | AB | +3.2% (-16.2% to +23.0%) |
| Instrumented compiled entry | entry | 0x2e80 | AA | -6.2% (-17.1% to +5.3%) |
| Instrumented compiled entry | leaf | 0x2e80 | AA | -3.8% (-14.3% to +4.0%) |
| Instrumented compiled entry | outside | 0x2e80 | AA | -7.8% (-25.0% to +7.7%) |

The warmed same-buffer numerical result improves at both matched positions. The improvement survives the cache walk alone. Inside the instrumented entry, the benefit depends on natural leaf placement and every outside-leaf speedup interval includes zero. The four preplanned unmodified-entry layouts establish a compiled-entry loss. The independent numerical gain motivates a follow-up with a smaller hot code footprint.
