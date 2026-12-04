# Register scheduling for fused ordered products

The unchanged 2mm program supplies the timed case. The previous compiler is `75685479affc1d6d32ebbe86cce21aae48a6a1fa`. Each confirmation uses fresh balanced 24-block timings of the previous compiler, candidate compiler and strict C. Complete calls and compiled entry retain their established boundaries. These comparisons use the optimization set.

The exact workers agree over 1,932 targeted invocations per trial across 2mm and 3mm, original and decoded forms, and ordinary, bounded and denied allocation. The witnesses include width fringes, signed zeros, NaN payloads, invalid shapes, allocation refusal and ordered rounding. The other six focused Objects and both linked timing workers match across arms.

| Schedule | Numerical loads | Vector bank stores | Vector spill reloads | Vector spill stores | Arithmetic bytes |
|---|---:|---:|---:|---:|---:|
| Selected compiler | 3,592 | 512 | 0 | 0 | 3,916 |
| Complete output row pairs | 4,144 | 336 | 1,288 | 1,153 | 15,140 |
| Row pairs with placed updates | 4,144 | 336 | 0 | 0 | 14,820 |
| Rolling row pairs | 4,144 | 336 | 0 | 0 | 13,620 |
| Rolling row pairs with placed broadcasts | 4,144 | 336 | 0 | 0 | 13,620 |
| Rolling row pairs with one loaded broadcast | 4,144 | 336 | 0 | 0 | 13,564 |
| Rolling row pairs with independent coefficient addresses | 4,144 | 336 | 0 | 0 | 13,632 |

| Schedule | Confirmation | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
|---|---:|---|---:|---:|---:|---:|
| Complete output row pairs | 1 | Complete call | 1.214× | 1.554× | -21.84% | -32.28% to -4.93% |
| Complete output row pairs | 1 | Compiled entry | 1.978× | 1.580× | +25.19% | +13.53% to +40.78% |
| Complete output row pairs | 2 | Complete call | 1.130× | 1.612× | -29.94% | -36.75% to -17.67% |
| Complete output row pairs | 2 | Compiled entry | 1.830× | 1.532× | +19.47% | +6.84% to +30.82% |
| Row pairs with placed updates | 1 | Complete call | 1.218× | 1.682× | -27.58% | -36.00% to -20.89% |
| Row pairs with placed updates | 1 | Compiled entry | 1.917× | 1.941× | -1.24% | -8.12% to +2.46% |
| Row pairs with placed updates | 2 | Complete call | 1.126× | 1.567× | -28.17% | -36.27% to -17.27% |
| Row pairs with placed updates | 2 | Compiled entry | 1.872× | 1.907× | -1.83% | -5.42% to +1.90% |
| Rolling row pairs | 1 | Complete call | 1.187× | 1.107× | +7.26% | -4.32% to +13.59% |
| Rolling row pairs | 1 | Compiled entry | 1.895× | 1.419× | +33.58% | +15.70% to +42.60% |
| Rolling row pairs | 2 | Complete call | 1.192× | 1.227× | -2.83% | -11.67% to +4.32% |
| Rolling row pairs | 2 | Compiled entry | 1.987× | 1.780× | +11.64% | -0.62% to +29.85% |
| Rolling row pairs | 3 | Complete call | 1.167× | 1.228× | -4.99% | -12.50% to +15.16% |
| Rolling row pairs | 3 | Compiled entry | 2.050× | 1.625× | +26.14% | +7.14% to +42.25% |
| Rolling row pairs | 4 | Complete call | 1.236× | 1.208× | +2.31% | -11.04% to +11.12% |
| Rolling row pairs | 4 | Compiled entry | 2.050× | 1.687× | +21.49% | +1.26% to +42.25% |
| Rolling row pairs with one loaded broadcast | 1 | Complete call | 1.204× | 1.185× | +1.58% | -8.20% to +14.85% |
| Rolling row pairs with one loaded broadcast | 1 | Compiled entry | 2.059× | 2.143× | -3.89% | -9.25% to +9.45% |
| Rolling row pairs with one loaded broadcast | 2 | Complete call | 1.221× | 1.119× | +9.11% | +3.71% to +25.41% |
| Rolling row pairs with one loaded broadcast | 2 | Compiled entry | 1.905× | 1.845× | +3.22% | -4.87% to +8.49% |
| Rolling row pairs with one loaded broadcast | 3 | Complete call | 1.272× | 1.123× | +13.25% | -2.77% to +19.05% |
| Rolling row pairs with one loaded broadcast | 3 | Compiled entry | 1.955× | 1.898× | +2.97% | -3.37% to +11.28% |
| Rolling row pairs with one loaded broadcast | 4 | Complete call | 1.269× | 1.067× | +18.92% | -1.49% to +38.87% |
| Rolling row pairs with one loaded broadcast | 4 | Compiled entry | 1.919× | 1.849× | +3.80% | -4.66% to +11.12% |

## Combined broadcasts vs. the first rolling kernel

| Confirmation | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
|---:|---|---:|---:|---:|---:|
| 1 | Complete call | 1.179× | 1.170× | +0.75% | -8.47% to +21.33% |
| 1 | Compiled entry | 1.530× | 1.848× | -17.20% | -32.09% to -7.88% |
| 2 | Complete call | 1.136× | 1.118× | +1.62% | -3.96% to +16.27% |
| 2 | Compiled entry | 1.422× | 1.711× | -16.89% | -25.01% to -8.46% |

## Independent addresses vs. the combined-load kernel

| Confirmation | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
|---:|---|---:|---:|---:|---:|
| 1 | Complete call | 1.034× | 1.102× | -6.17% | -15.74% to +8.61% |
| 1 | Compiled entry | 1.824× | 1.835× | -0.63% | -7.92% to +11.65% |
| 2 | Complete call | 1.152× | 1.126× | +2.34% | -8.86% to +11.88% |
| 2 | Compiled entry | 1.860× | 1.744× | +6.66% | +1.26% to +21.82% |

## Selection

The first full-width pair schedule removed intermediate packing but spilled eight vector accumulators. Placing the accumulator updates eliminated the spill traffic. The complete-call regression persisted.

Rolling row pairs feed the consumer immediately from two producer rows. They reduce distinct numerical scratch writes from 1,280 bytes to 288 bytes without changing the ordered arithmetic. Four matched confirmations move the compiled entry from 1.994× to 1.622× C, a 22.95% speedup. The complete call moves from 1.195× to 1.191× C, a 0.33% speedup with a 95% interval spanning zero.

Placing the broadcasts alone left the original load and duplication counts intact. The placed-load use-state change lets the AArch64 backend combine all 640 pairs of scalar loads and vector duplications. It adds 320 address calculations and removes 320 instructions overall. Four matched confirmations move the complete call from 1.241× to 1.123× C, a 10.53% speedup with a 95% interval of +3.20% to +17.56%. Compiled entry moves from 1.959× to 1.930× C, a 1.48% speedup with a 95% interval spanning zero. Direct comparisons preserve evidence of the first rolling kernel's entry advantage.

The final address-carry trial eliminates the 320 additional address calculations. It produces mixed complete-call and compiled-entry effects against the combined-load kernel. The selected compiler uses the combined-load kernel on the strength of its matched complete-call gain. Full qualification confirms that only 2mm changes.

Run each comparison's `verify.py` to reconstruct the observations and matched intervals.
