# Pack ordered reductions in fixed connected column products

A connected product with a checked contiguous matrix pitch can reuse the compiler’s four-row ordered reduction. Two successive terms arrive in SIMD packs. Each row starts from positive zero and receives its separately rounded products in the original order. The final epilogue uses the completed row sums.

On the recorded GEMVER input the forward dot goes from 400 to 200 iterations per call. The reached loops issue 2,600 fewer instructions. The connected helper goes from 1,024 to 1,152 code bytes. [Executed work](executed-work.json) · [Previous helper](previous-helper.s.txt) · [Current helper](current-helper.s.txt)

| GEMVER run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.535× | 1.48461× | +3.40% |
| Focused | Compiled entry | 1.083× | 0.98985× | +9.38% |
| Confirmation | Complete call | 1.390× | 1.32973× | +4.55% |
| Confirmation | Compiled entry | 1.067× | 1.00002× | +6.71% |
| Second confirmation | Complete call | 1.377× | 1.40818× | -2.19% |
| Second confirmation | Compiled entry | 1.088× | 1.05880× | +2.78% |
| First full run | Complete call | 1.424× | 1.37645× | +3.45% |
| First full run | Compiled entry | 1.044× | 0.98920× | +5.58% |
| Full repeat | Complete call | 1.379× | 1.36800× | +0.83% |
| Full repeat | Compiled entry | 1.000× | 1.01063× | -1.06% |
| Precision 1 | Complete call | 1.377× | 1.43889× | -4.27% |
| Precision 1 | Compiled entry | 1.135× | 1.05782× | +7.29% |
| Precision 2 | Complete call | 1.334× | 1.42187× | -6.21% |
| Precision 2 | Compiled entry | 1.069× | 0.96062× | +11.33% |
| Precision 3 | Complete call | 1.291× | 1.38872× | -7.01% |
| Precision 3 | Compiled entry | 1.127× | 0.99998× | +12.73% |
| Pooled | Complete call | 1.387× | 1.40135× | -1.03% |
| Pooled | Compiled entry | 1.076× | 1.00786× | +6.76% |

The pooled ratios give equal weight to eight fresh matches. The 95% matched-triple speedup intervals are -4.63% to +2.87% for complete calls and +2.22% to +10.84% for compiled entry. The unrounded GEMVER entry ratio is below 1× in 4 of the eight runs. [Pooled timing](pooled-gemver.json) · [Precision plan](precision-plan.json)

The complete-call result is inconclusive. Two diagnostics using byte-identical complete-call workers produced apparent slowdowns of 0.72% and 7.36%. The outer compiled GEMVER entry has identical machine bytes and a 976-byte frame in the two measured Objects. The packed work is in its called numerical helper. [Identical-worker controls](identical-worker-controls.json) · [Entry comparison](entry-comparison.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.983× | 0.946× | 10/15 | 9/15 | 8/15 |
| Optimization, full repeat | 0.996× | 0.938× | 10/15 | 8/15 | 8/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

GEMVER is the sole changed Object and timed worker in the full comparisons. LUDCMP and Trisolv measured above 1× on compiled entry in the full repeat with the same workers as the previous compiler. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.251× | 1.456× |
| adi | 1.415× | 1.400× |
| gemver | 1.368× | 1.011× |
| jacobi-2d | 1.210× | 1.101× |
| fdtd-2d | 1.137× | 1.101× |
| floyd-warshall | 0.943× | 0.949× |
| heat-3d | 0.908× | 0.864× |
| syr2k | 0.901× | 0.814× |
| ludcmp | 0.890× | 1.027× |
| trmm | 0.874× | 0.607× |
| symm | 0.871× | 0.931× |
| trisolv | 0.865× | 1.001× |
| syrk | 0.819× | 0.647× |
| lu | 0.676× | 0.682× |
| gesummv | 0.625× | 0.903× |

All 30 programs pass strict C qualification and reproduce the prior output bits in original and decoded form. Linked inputs cover signed zeros, distinct NaNs, infinities, changed geometry, and allocation denial. A separate 5 by 7 connected expression exercises the odd reduction term and the final scalar row. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate shape](alternate-shape.json)
