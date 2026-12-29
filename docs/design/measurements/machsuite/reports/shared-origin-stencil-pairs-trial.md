# Shared packed inputs across paired stencil rows

Compared `8ea848cc3d` and `4c086c0fef` against strict Clang 23.1.4 C on Apple M3.

The initial paired-row compiler eliminated the intended loads and increased address instruction counts. The second row used a distant tap to anchor its first remaining load. The measured version uses one packed-address base for both rows.
Within a rectangular slab, two adjacent interior rows share a SIMD input when the compiler proves that the original input and affine offset agree. The halfword path carries packed inputs through both rows before widening. The planar row planner retains its existing admission.
For result-backed packing, the compiler proves the last pair's output stores stay before every live packed input. If separation cannot be proved, the existing row path remains available. Odd interior heights use the ordinary emitter for the last row.
The reached traces remove one seventh of packed input loads at each Stencil 3D size. The packing footprint and result writes are unchanged. The word fallback and the narrower arithmetic agree at both signed guard edges.
All 30 original and decoded cases match the strict Clang C reference. The 634 native tests, 720 independent native shape checks and 1,832 linked recovery comparisons pass.
Archived as a diagnostic. Across all four preplanned placements compiled entry loses 3.42% stock (95% −5.01% to −2.12%) and 2.63% large (−3.65% to −1.46%). Their complete-call losses are also confirmed. Both small effects are inconclusive. The published compiler was kept and the holdout remained sealed.

## All 30 optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| SpMV ELLPACK, stock | 3.009× → 3.035× | -0.9% | 3.029× → 2.882× | +5.1% |
| Stencil 2D, stock | 1.927× → 1.970× | -2.1% | 2.393× → 2.434× | -1.7% |
| MD Grid, small | 1.771× → 1.809× | -2.1% | 1.306× → 1.454× | -10.2% |
| SpMV CRS, small | 1.624× → 1.717× | -5.4% | 1.611× → 1.629× | -1.1% |
| SpMV CRS, stock | 1.664× → 1.705× | -2.4% | 1.404× → 1.567× | -10.4% |
| SpMV ELLPACK, small | 1.622× → 1.555× | +4.3% | 1.758× → 1.775× | -1.0% |
| MD KNN, small | 1.447× → 1.546× | -6.4% | 1.209× → 1.223× | -1.2% |
| Radix Sort, small | 1.501× → 1.491× | +0.7% | 1.449× → 1.440× | +0.6% |
| SpMV CRS, large | 1.114× → 1.343× | -17.0% | 1.361× → 1.306× | +4.2% |
| Radix Sort, large | 1.283× → 1.306× | -1.8% | 1.324× → 1.322× | +0.2% |
| Stencil 2D, large | 1.285× → 1.289× | -0.3% | 1.524× → 1.545× | -1.4% |
| MD Grid, stock | 1.310× → 1.284× | +2.0% | 1.185× → 1.215× | -2.5% |
| Needleman–Wunsch, small | 1.292× → 1.220× | +5.9% | 1.394× → 1.406× | -0.9% |
| Stencil 3D, large | 1.149× → 1.189× | -3.4% | 1.106× → 1.145× | -3.5% |
| Radix Sort, stock | 1.195× → 1.183× | +1.0% | 1.226× → 1.231× | -0.5% |
| SpMV ELLPACK, large | 1.226× → 1.183× | +3.6% | 2.012× → 1.982× | +1.5% |
| Merge Sort, small | 1.172× → 1.151× | +1.8% | 1.089× → 1.071× | +1.7% |
| MD Grid, large | 1.091× → 1.092× | -0.1% | 1.087× → 1.091× | -0.3% |
| Stencil 2D, small | 1.048× → 1.019× | +2.8% | 2.159× → 2.132× | +1.2% |
| Backprop, small | 0.977× → 0.985× ✓ | -0.8% | 0.977× → 0.967× ✓ | +1.0% |
| Backprop, large | 0.949× → 0.950× ✓ | -0.1% | 0.947× → 0.945× ✓ | +0.2% |
| Backprop, stock | 0.950× → 0.949× ✓ | +0.2% | 0.949× → 0.949× ✓ | 0.0% |
| Stencil 3D, small | 0.873× → 0.843× ✓ | +3.6% | 1.117× → 1.260× | -11.3% |
| Merge Sort, stock | 0.837× → 0.834× ✓ | +0.4% | 0.820× → 0.818× ✓ | +0.3% |
| MD KNN, stock | 0.812× → 0.817× ✓ | -0.6% | 0.946× → 0.951× ✓ | -0.6% |
| MD KNN, large | 0.836× → 0.813× ✓ | +2.9% | 0.775× → 0.774× ✓ | +0.1% |
| Merge Sort, large | 0.781× → 0.781× ✓ | 0.0% | 0.775× → 0.772× ✓ | +0.4% |
| Stencil 3D, stock | 0.649× → 0.676× ✓ | -4.0% | 0.615× → 0.630× ✓ | -2.4% |
| Needleman–Wunsch, stock | 0.536× → 0.542× ✓ | -1.1% | 0.588× → 0.576× ✓ | +2.1% |
| Needleman–Wunsch, large | 0.440× → 0.439× ✓ | +0.2% | 0.452× → 0.452× ✓ | 0.0% |


## Stencil 3D placement controls

Each entry uses all 48 paired blocks per placement. The final interval resamples within each of the four equally weighted placements.

| Size | Boundary | Primary Mech/C | Primary speedup | Fixed 0x2e00 | Fixed 0x2e80 | Arithmetic matched | All four placements |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small | Complete call | 0.873× → 0.843× | +3.6% (-2.5% to +12.7%) | +2.7% (-2.7% to +9.5%) | -10.1% (-15.4% to -0.9%) | -4.7% (-9.7% to +4.9%) | -2.3% (-4.9% to +2.2%) |
| small | Compiled entry | 1.117× → 1.260× | -11.3% (-14.4% to -4.2%) | +14.1% (+6.0% to +21.1%) | +1.2% (-5.9% to +10.0%) | -1.1% (-6.9% to +5.3%) | +0.3% (-2.9% to +4.0%) |
| stock | Complete call | 0.649× → 0.676× | -4.0% (-6.3% to -1.6%) | -1.8% (-5.3% to +0.9%) | -3.7% (-7.3% to -1.3%) | -4.4% (-10.6% to -0.2%) | -3.5% (-5.6% to -2.0%) |
| stock | Compiled entry | 0.615× → 0.630× | -2.4% (-5.2% to +0.3%) | -4.6% (-7.5% to -0.8%) | -3.3% (-6.2% to -1.8%) | -3.4% (-6.4% to -0.3%) | -3.4% (-5.0% to -2.1%) |
| large | Complete call | 1.149× → 1.189× | -3.4% (-5.5% to -0.5%) | -3.0% (-4.8% to 0.0%) | -2.6% (-4.2% to +0.1%) | -2.7% (-4.3% to -0.4%) | -2.9% (-3.8% to -1.5%) |
| large | Compiled entry | 1.106× → 1.145× | -3.5% (-5.1% to -1.4%) | -3.9% (-6.5% to -2.1%) | -1.5% (-3.9% to +0.3%) | -1.7% (-4.1% to +1.4%) | -2.6% (-3.6% to -1.5%) |

### Ratios across four matched placements

| Size | Boundary | Previous Mech/C | New Mech/C | Speedup (95% interval) |
| --- | --- | ---: | ---: | ---: |
| small | Complete call | 0.862× | 0.882× | -2.3% (-4.9% to +2.2%) |
| small | Compiled entry | 1.167× | 1.163× | +0.3% (-2.9% to +4.0%) |
| stock | Complete call | 0.682× | 0.707× | -3.5% (-5.6% to -2.0%) |
| stock | Compiled entry | 0.615× | 0.636× | -3.4% (-5.0% to -2.1%) |
| large | Complete call | 1.160× | 1.195× | -2.9% (-3.8% to -1.5%) |
| large | Compiled entry | 1.130× | 1.161× | -2.6% (-3.6% to -1.5%) |

## Machine-code trace

| Size | Packed read bytes | Reached instructions, baseline → initial → measured | Numerical routine bytes |
| --- | ---: | ---: | ---: |
| small | 32,928 → 28,224 | 15,487 → 16,271 → 14,509 | 856 → 1,060 |
| stock | 201,600 → 172,800 | 86,406 → 88,656 → 80,556 | 2,144 → 2,556 |
| large | 485,184 → 415,872 | 208,709 → 210,153 → 190,659 | 2,208 → 2,620 |

## Primary optimization-set summary

| Boundary | Previous → new geometric mean |
| --- | ---: |
| Complete call | 1.127× → 1.135× |
| Compiled entry | 1.183× → 1.196× |

Cases below the unrounded upper 95% bound at both boundaries went from 10/30 to 10/30.


## Numerical routine on shared buffers

This diagnostic calls byte-verified generated routines on identical input, output and packed scratch addresses in the same process. Two placements match the within-page address of the reached arithmetic loop. A/A calls the identical published routine twice. Cold samples use the benchmark's cache walk followed by a single call. Warm samples repeat the direct call. The word-fallback input changes one grid cell to 5,462 and verifies the reached wide route and exact result. These ratios describe only the numerical routine on the diagnostic buffers.

| Input | Size | Placement | Pair | Regime | Speedup (95% interval) |
| --- | --- | ---: | --- | --- | ---: |
| Original input | small | 0x2d30 | AA | warm | 0.0% (-0.1% to +0.1%) |
| Original input | small | 0x2d30 | AA | cold | 0.0% (-5.5% to +5.8%) |
| Original input | small | 0x2d30 | AB | warm | +5.7% (+5.5% to +5.8%) |
| Original input | small | 0x2d30 | AB | cold | 0.0% (-10.0% to +5.6%) |
| Original input | small | 0x2db0 | AA | warm | -0.1% (-0.1% to 0.0%) |
| Original input | small | 0x2db0 | AA | cold | 0.0% (-5.3% to +2.7%) |
| Original input | small | 0x2db0 | AB | warm | +5.6% (+5.5% to +5.8%) |
| Original input | small | 0x2db0 | AB | cold | 0.0% (-5.6% to +5.8%) |
| Original input | stock | 0x2d30 | AA | warm | -0.1% (-0.6% to +0.3%) |
| Original input | stock | 0x2d30 | AA | cold | -0.3% (-2.5% to +2.3%) |
| Original input | stock | 0x2d30 | AB | warm | -4.9% (-5.2% to -4.6%) |
| Original input | stock | 0x2d30 | AB | cold | -3.3% (-4.8% to -1.5%) |
| Original input | stock | 0x2db0 | AA | warm | +0.1% (-0.2% to +0.6%) |
| Original input | stock | 0x2db0 | AA | cold | +0.9% (-0.6% to +3.9%) |
| Original input | stock | 0x2db0 | AB | warm | -4.6% (-4.9% to -4.3%) |
| Original input | stock | 0x2db0 | AB | cold | -4.2% (-6.8% to -2.5%) |
| Original input | large | 0x2d30 | AA | warm | 0.0% (-0.1% to +0.1%) |
| Original input | large | 0x2d30 | AA | cold | -0.7% (-3.1% to +2.9%) |
| Original input | large | 0x2d30 | AB | warm | -4.3% (-4.4% to -4.2%) |
| Original input | large | 0x2d30 | AB | cold | -2.0% (-5.1% to -0.4%) |
| Original input | large | 0x2db0 | AA | warm | 0.0% (-0.1% to 0.0%) |
| Original input | large | 0x2db0 | AA | cold | +1.2% (-1.0% to +4.2%) |
| Original input | large | 0x2db0 | AB | warm | -4.3% (-4.4% to -4.2%) |
| Original input | large | 0x2db0 | AB | cold | -2.4% (-5.1% to -0.1%) |
| Word fallback | small | 0x2d30 | AA | warm | 0.0% (-0.2% to +4.6%) |
| Word fallback | small | 0x2d30 | AA | cold | +5.9% (0.0% to +12.4%) |
| Word fallback | small | 0x2d30 | AB | warm | +5.6% (+3.3% to +5.7%) |
| Word fallback | small | 0x2d30 | AB | cold | -5.5% (-10.6% to +5.9%) |
| Word fallback | small | 0x2db0 | AA | warm | +3.2% (-0.2% to +4.0%) |
| Word fallback | small | 0x2db0 | AA | cold | +5.8% (-5.5% to +11.6%) |
| Word fallback | small | 0x2db0 | AB | warm | +5.8% (+4.7% to +5.8%) |
| Word fallback | small | 0x2db0 | AB | cold | -10.5% (-15.7% to -5.2%) |
| Word fallback | stock | 0x2d30 | AA | warm | 0.0% (-0.4% to +0.3%) |
| Word fallback | stock | 0x2d30 | AA | cold | -0.5% (-2.9% to +3.2%) |
| Word fallback | stock | 0x2d30 | AB | warm | -1.8% (-2.3% to -0.8%) |
| Word fallback | stock | 0x2d30 | AB | cold | -1.5% (-3.1% to +1.5%) |
| Word fallback | stock | 0x2db0 | AA | warm | 0.0% (-0.5% to +0.3%) |
| Word fallback | stock | 0x2db0 | AA | cold | +0.5% (-2.1% to +2.7%) |
| Word fallback | stock | 0x2db0 | AB | warm | -2.0% (-2.5% to -1.4%) |
| Word fallback | stock | 0x2db0 | AB | cold | -1.3% (-3.3% to -0.3%) |
| Word fallback | large | 0x2d30 | AA | warm | +0.1% (-1.3% to +1.3%) |
| Word fallback | large | 0x2d30 | AA | cold | -0.8% (-2.7% to +2.3%) |
| Word fallback | large | 0x2d30 | AB | warm | -2.1% (-3.1% to -0.1%) |
| Word fallback | large | 0x2d30 | AB | cold | -2.2% (-5.2% to -0.4%) |
| Word fallback | large | 0x2db0 | AA | warm | -0.2% (-1.7% to +1.0%) |
| Word fallback | large | 0x2db0 | AA | cold | -0.2% (-2.6% to +2.5%) |
| Word fallback | large | 0x2db0 | AB | warm | -1.3% (-2.8% to +0.7%) |
| Word fallback | large | 0x2db0 | AB | cold | -1.1% (-2.5% to +1.1%) |

The small word path gains more than 5.6% in the warmed original-input test. Its cache-evicted effect is unresolved. The larger halfword paths lose 4.3% to 4.9% with warm identical buffers. The larger word fallback does not recover a gain. The linked larger losses therefore survive removing entry setup and varying the agreed arithmetic placement.
