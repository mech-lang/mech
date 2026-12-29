# Short halfword windows with an outlined fallback

Compared `6199f33732` and `9ac7c67661` against strict Clang 23.1.4 C on Apple M3.

The compiler evaluates short interior rows in one padded halfword group. The wide-range fallback is a separate local routine when the original caller-owned banks can be reused. The fallback code matches the published word routine byte for byte.
The short routine occupies 1,080 bytes versus 1,896 for both paths in one routine. The separate wide routine occupies 856 bytes. The compiled entry root retains its 3,112 machine-code bytes.
The fixture reaches 11,212 instructions, down from 15,487. Packed reads decrease from 32,928 to 21,952 bytes. Packed writes decrease from 8,120 to 4,064 bytes. The trace verifies that reads precede any overlapping result write. Each result cell is stored once.
At a signed magnitude of 5,462 the extra admission scan and cold call increase reached instructions from 15,487 to 18,506. The exact output, status and private reservation match the original word path.
All 30 original and decoded cases match the strict Clang C reference. The 634 native tests, 720 independent native shape checks and 1,832 linked recovery comparisons pass.
Archived as a diagnostic. Across the four preplanned layouts compiled entry loses 6.71% (95% interval −9.85% to −2.68%). Complete calls are inconclusive. The published compiler is kept and the holdout remained sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 2.950× → 2.884× | +2.3% | 3.010× → 2.921× | +3.0% |
| Stencil 2D, stock | 1.975× → 2.062× | -4.2% | 2.410× → 2.393× | +0.7% |
| MD Grid, small | 1.682× → 1.702× | -1.2% | 1.460× → 1.339× | +9.1% |
| SpMV ELLPACK, small | 1.658× → 1.614× | +2.7% | 1.825× → 1.737× | +5.1% |
| SpMV CRS, stock | 1.651× → 1.594× | +3.6% | 1.365× → 1.490× | -8.4% |
| SpMV CRS, small | 1.561× → 1.516× | +3.0% | 1.556× → 1.574× | -1.2% |
| MD KNN, small | 1.478× → 1.471× | +0.5% | 1.289× → 1.273× | +1.2% |
| Radix Sort, small | 1.477× → 1.460× | +1.1% | 1.443× → 1.453× | -0.7% |
| Stencil 2D, large | 1.318× → 1.310× | +0.7% | 1.560× → 1.515× | +3.0% |
| MD Grid, stock | 1.248× → 1.294× | -3.5% | 1.196× → 1.093× | +9.5% |
| Radix Sort, large | 1.312× → 1.283× | +2.3% | 1.328× → 1.328× | 0.0% |
| SpMV ELLPACK, large | 1.253× → 1.270× | -1.3% | 1.934× → 1.821× | +6.2% |
| Needleman–Wunsch, small | 1.331× → 1.236× | +7.7% | 1.375× → 1.381× | -0.5% |
| SpMV CRS, large | 1.178× → 1.231× | -4.3% | 1.419× → 1.378× | +3.0% |
| Radix Sort, stock | 1.199× → 1.193× | +0.5% | 1.233× → 1.232× | 0.0% |
| Merge Sort, small | 1.172× → 1.181× | -0.8% | 1.070× → 1.070× | 0.0% |
| Stencil 3D, large | 1.178× → 1.148× | +2.6% | 1.129× → 1.121× | +0.7% |
| MD Grid, large | 1.052× → 1.051× | +0.1% | 1.086× → 1.092× | -0.6% |
| Stencil 2D, small | 1.059× → 1.049× | +0.9% | 2.380× → 2.645× | -10.0% |
| Backprop, small | 0.970× → 0.971× ✓ | -0.1% | 0.956× → 0.960× ✓ | -0.4% |
| Backprop, stock | 0.946× → 0.946× ✓ | 0.0% | 0.942× → 0.944× ✓ | -0.2% |
| Backprop, large | 0.948× → 0.945× ✓ | +0.3% | 0.945× → 0.943× ✓ | +0.1% |
| Stencil 3D, small | 0.877× → 0.931× | -5.8% | 1.149× → 1.108× | +3.7% |
| Merge Sort, stock | 0.849× → 0.841× ✓ | +0.9% | 0.836× → 0.832× ✓ | +0.5% |
| MD KNN, large | 0.798× → 0.802× ✓ | -0.5% | 0.761× → 0.766× ✓ | -0.6% |
| MD KNN, stock | 0.791× → 0.791× ✓ | 0.0% | 0.947× → 0.977× | -3.0% |
| Merge Sort, large | 0.783× → 0.779× ✓ | +0.5% | 0.774× → 0.775× ✓ | -0.2% |
| Stencil 3D, stock | 0.688× → 0.686× ✓ | +0.2% | 0.614× → 0.619× ✓ | -0.8% |
| Needleman–Wunsch, stock | 0.541× → 0.550× ✓ | -1.6% | 0.605× → 0.594× ✓ | +1.9% |
| Needleman–Wunsch, large | 0.442× → 0.440× ✓ | +0.4% | 0.462× → 0.460× ✓ | +0.4% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 0.877× → 0.931× | -5.8% (-16.0% to +3.5%) | -1.7% (-8.3% to +8.4%) | +1.7% (-5.0% to +10.4%) | -5.6% (-12.6% to +3.2%) | -2.9% (-7.0% to +1.5%) |
| small | Compiled entry | 1.149× → 1.108× | +3.7% (-5.5% to +10.7%) | -9.6% (-14.3% to 0.0%) | -11.8% (-16.6% to -8.6%) | -8.4% (-14.4% to +2.2%) | -6.7% (-9.8% to -2.7%) |

## Reached numerical instructions

| Size | Previous → new | Removed |
| --- | ---: | ---: |
| small | 15,487 → 11,212 | 4,275 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.129× → 1.126× |
| Compiled entry | 1.196× → 1.188× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 9/30.
