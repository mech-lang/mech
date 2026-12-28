# Four producer rows in streamed ordered matrix products

The experiment extends the shared ordered-dot emitter to four independent rows at a time. Source-derived span and stride checks cover each row. Each output receives the same floating-point contributions in source order, including the initial addition to positive zero and the scalar tails.

| Reached work per ATAX call | Previous | Four rows |
|---|---:|---:|
| Shared input vector loads | 420 | 231 |
| Result vector loads | 399 | 210 |
| Result vector stores | 420 | 231 |
| Producer packed multiplies | 798 | 798 |
| Consumer packed multiplies | 798 | 798 |
| Integer registers saved and restored | 5 | 9 |
| Arithmetic code bytes | 1,188 | 1,932 |

The traced original and decoded Objects produced identical live-outs, with no hot-loop spills. All 30 benchmark programs qualified in both forms. A further 900 comparisons matched bitwise with normal and exceptional geometry, normal and denied allocations, signed zeros, different NaN payloads, and every row-count fringe. The other 29 programs retained identical original and decoded Objects and linked workers.

In two independent confirmations against the current compiler and strict C, both speedup intervals crossed zero. The two-row schedule remains selected.

| Boundary | Previous Mech/C | Four-row Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 0.876× | 0.942× | -7.02% | -12.24% to +3.98% |
| Compiled entry | 0.951× | 0.976× | -2.56% | -6.60% to +4.86% |

The larger function and additional register saves are measured costs. This comparison leaves their share of the timing difference unresolved.

[First comparison](first/README.md) · [Independent confirmation](recheck/README.md)
