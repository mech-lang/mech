# Check rank factors once for indexed packed products

The compiler collects the maximum sign and exponent words across the borrowed rank factors. One limit check proves that every factor is finite and nonnegative. Each resulting product preserves its bits when a positive-zero seed is omitted. The admitted loop uses the scalar factors directly from their SIMD lanes. The seeded schedule handles any factor that fails the check.

On GEMVER each reached rank loop iteration goes from 47 to 36 instructions. The loop issues 2,200 fewer instructions per call, and the factor check adds 220 loop instructions. The helper grows from 1,152 to 1,664 bytes with both schedules present. [Executed work](executed-work.json) · [Previous helper](previous-helper.s.txt) · [Current helper](current-helper.s.txt)

| GEMVER run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.347× | 1.25520× | +7.28% |
| Focused | Compiled entry | 0.989× | 1.01034× | -2.07% |
| Confirmation | Complete call | 1.459× | 1.44882× | +0.71% |
| Confirmation | Compiled entry | 1.098× | 1.00997× | +8.74% |
| Second confirmation | Complete call | 1.410× | 1.37294× | +2.67% |
| Second confirmation | Compiled entry | 1.090× | 1.03006× | +5.80% |
| Third confirmation | Complete call | 1.275× | 1.32376× | -3.71% |
| Third confirmation | Compiled entry | 1.010× | 1.01934× | -0.96% |
| First full run | Complete call | 1.546× | 1.48870× | +3.88% |
| First full run | Compiled entry | 1.159× | 1.02274× | +13.33% |
| Full repeat | Complete call | 1.386× | 1.39787× | -0.84% |
| Full repeat | Compiled entry | 1.090× | 0.95534× | +14.09% |
| Pooled | Complete call | 1.401× | 1.37904× | +1.60% |
| Pooled | Compiled entry | 1.071× | 1.00766× | +6.30% |

The pooled ratios give equal weight to six fresh matches. The 95% matched-triple speedup intervals are -3.07% to +5.64% for complete calls and +0.86% to +12.51% for compiled entry. The unrounded GEMVER entry ratio is below 1× in 1 of the six runs. [Pooled timing](pooled-gemver.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.009× | 0.937× | 10/15 | 8/15 | 8/15 |
| Optimization, full repeat | 0.985× | 0.937× | 10/15 | 10/15 | 9/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

The factor check alone increased all three compiled-entry medians. The indexed version removes three broadcasts per rank iteration in addition to the positive-zero seeds. GEMVER is the sole changed Object and timed worker in the full comparisons. LUDCMP crossed 1× on compiled entry with the same executable as the previous compiler. [Factor-check trial](selection-trial.json) · [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.276× | 1.703× |
| gemver | 1.398× | 0.955× |
| adi | 1.394× | 1.407× |
| jacobi-2d | 1.239× | 1.090× |
| fdtd-2d | 1.117× | 1.107× |
| floyd-warshall | 0.949× | 0.950× |
| syr2k | 0.917× | 0.823× |
| heat-3d | 0.899× | 0.881× |
| ludcmp | 0.890× | 0.995× |
| trisolv | 0.888× | 1.140× |
| syrk | 0.821× | 0.602× |
| symm | 0.765× | 0.881× |
| trmm | 0.750× | 0.584× |
| lu | 0.713× | 0.666× |
| gesummv | 0.625× | 0.840× |

All 30 programs pass strict C qualification and reproduce the prior output bits in original and decoded form. Linked inputs cover signed zeros, distinct NaNs, infinities, subnormal factors, changed geometry, and allocation denial. A separate 11 by 13 connected expression exercises the factor-scan tails and the original seeded schedule. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate shape](alternate-shape.json)
