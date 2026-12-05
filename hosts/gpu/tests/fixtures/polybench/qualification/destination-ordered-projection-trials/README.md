# Destination-ordered private projection trials

The two compiler candidates process complete destination-column pairs and visit their prior pivots in source order. Each phase writes each residual cell once and checks every destination before publishing the group. The incomplete path and full source replay remain available. The scored actors passed both artifact forms, exact exceptional and bounded replay, a renamed 6×8 specialization, and a 7×8 control. Seven optimization programs qualified, with changes limited to Gram–Schmidt.

The baseline is the published compiler at `6e17cf9e07`. There are four independent 24-block confirmations per proposal and boundary with fresh strict C controls. Holdout was outside these comparisons.

| Schedule | Boundary | Previous / C | Trial / C | Speedup | Paired 95% interval |
|---|---|---:|---:|---:|---:|
| Keep normalized factors across the dot and residual update | Complete call | 1.171× | 1.919× | -38.98% | -40.90% to -37.52% |
| Keep normalized factors across the dot and residual update | Compiled entry | 1.057× | 1.842× | -42.61% | -43.88% to -41.08% |
| By-element products with factor reloads | Complete call | 1.144× | 1.771× | -35.42% | -36.83% to -34.16% |
| By-element products with factor reloads | Compiled entry | 1.055× | 1.705× | -38.10% | -39.21% to -36.44% |

| Reached vector transfers | Published | Retained factors | By-element with reloads |
|---|---:|---:|---:|
| Through address registers | 12,810 | 3,630 | 5,310 |
| Through the stack pointer | 0 | 10,588 | 4,615 |
| Total | 12,810 | 14,218 | 9,925 |
| Inner-loop spill transfers | 0 | 6,300 | 1,680 |

The by-element trial executes 2,885 fewer vector transfers than the published phase. Its reached instruction order still has one SIMD sum chain per 20-row dot. The published four-column group advances two independent ordered sums. The two schedules execute the same number of reached multiply, add, subtract, division and square-root operations. Lower vector traffic alone fails to recover the lost arithmetic overlap. Both candidates were withdrawn.

## MVT call-boundary diagnostic

A separate 72-block crossover used the published MVT Object and matched fresh strict C complete calls. The diagnostic variants move one component outside the measured interval while still performing the work. The complete-call clock stays unchanged for scored results.

| Diagnostic clock | Mech / complete C | 95% interval |
|---|---:|---:|
| Published complete call | 1.200× | 1.103× to 1.270× |
| Argument binding before the clock | 1.200× | 1.151× to 1.290× |
| Result cleanup after the clock | 1.076× | 1.030× to 1.150× |

Moving argument binding produced a paired reduction of −0.001× C with an interval of −0.098× to +0.032×. Moving cleanup produced a reduction of +0.123× C with an interval of +0.016× to +0.182×. This experiment motivates reducing actual result retirement and heap teardown.
