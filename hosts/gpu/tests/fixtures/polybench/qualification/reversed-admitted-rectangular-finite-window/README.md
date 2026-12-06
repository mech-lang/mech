# Prove a finite window for fixed rectangular maps

The compiler bounds every floating-point node in a rectangular map by a power of two. Each map can consume part of the exponent margin available after one check of the staged input banks. A private counter tracks the proved number of map updates. Once the counter reaches zero, the existing result checks run. This applies when every consumer of the magnitude proof has an admitted fixed-row schedule.

The recorded Jacobi 2D inputs pass one scan of 1,800 values. Their proved window covers 127 maps, including all 40 maps reached in the timed program. Each reached 28-cell row removes 42 mask instructions. In total the two stages remove 47,040 result-mask instructions before accounting for the input scan and map-level guards. The same 56 vector additions and 14 vector multiplies run in each interior row. [Work census](executed-work.json) · [Previous phase](previous-phase.s.txt) · [Current phase](current-phase.s.txt)

The fixed-row proof also restores the original Floyd–Warshall Object after the prototype gave its alternating path an unused magnitude scan. The admitted Jacobi 2D Object matches the prototype. Only Jacobi 2D changes in the final comparison. [Object identities](fixed-row-admission.json)

| Jacobi 2D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.513× | 1.235× | +22.45% |
| Focused | Compiled entry | 1.342× | 1.112× | +20.66% |
| Confirmation | Complete call | 1.493× | 1.218× | +22.55% |
| Confirmation | Compiled entry | 1.401× | 1.132× | +23.76% |
| First full run | Complete call | 1.530× | 1.275× | +20.01% |
| First full run | Compiled entry | 1.466× | 1.172× | +25.10% |
| Full repeat | Complete call | 1.547× | 1.230× | +25.74% |
| Full repeat | Compiled entry | 1.367× | 1.144× | +19.48% |
| Pooled | Complete call | 1.520× | 1.239× | +22.67% |
| Pooled | Compiled entry | 1.393× | 1.140× | +22.23% |

The pooled estimate equally weights the four matched ratios of medians. The 95% matched-triple bootstrap intervals are complete call +18.60% to +24.87% and compiled entry +18.82% to +25.09%. [Pooled results](pooled-jacobi.json)

| Suite | Complete-call geometric mean | Entry geometric mean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.018× | 0.977× | 10/15 | 9/15 | 9/15 |
| Optimization, full repeat | 1.020× | 0.994× | 10/15 | 9/15 | 9/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

All 30 programs pass strict C qualification and retain the same output bits in original and decoded form. Linked tests match across four heap modes at the magnitude threshold, before and after exhaustion, and with aliases, allocation denial and exceptional values. A separate 8-by-8 program with a large coefficient reaches four proved maps, then reproduces the previous compiler's exceptional output bits after its window expires. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Growth witness](growth-window.json)
