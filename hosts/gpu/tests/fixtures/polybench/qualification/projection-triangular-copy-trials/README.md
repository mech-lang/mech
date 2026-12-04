# Preserve the inherited triangle in private projection results

A complete admitted projection writes the diagonal and upper triangle before publication. The compiler traces the original guarded traversal and the row store to prove that only the strictly lower triangle needs a seed. Partial traversals still copy the original banks. Speculative failure discards the unpublished banks and replays the original source.

Both artifact forms preserve signed zeros and NaN payloads in the inherited cells. Exact output and failure checks also cover shared inputs, partial limits, exceptional arithmetic and allocation denial. The compact variant passed additional odd-width and even-width shapes.

| Variant | Staging bytes copied | Compiled entry bytes | Numerical phase bytes |
| --- | ---: | ---: | ---: |
| Published comparator | 7,360 | 41,968 | 3,532 |
| Straight-line | 3,640 | 44,104 | 3,532 |
| Compact vector loop | 3,640 | 43,628 | 3,532 |

The copy counters come from separately instrumented artifacts that match the scored output. Both variants kept the numerical phase machine bytes identical to the comparator and retained three output reservations.

The first trial pools four and the compact version pools eight independent 24-block confirmations at each boundary. Every comparison uses fresh strict C observations and the original source programs.

| Variant | Boundary | Previous / C | Trial / C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Straight-line | Complete call | 1.250× | 1.251× | -0.06% | -3.62% to +2.82% |
| Straight-line | Compiled entry | 1.158× | 1.135× | +2.11% | -0.63% to +4.84% |
| Compact vector loop | Complete call | 1.245× | 1.237× | +0.62% | -1.04% to +2.66% |
| Compact vector loop | Compiled entry | 1.142× | 1.123× | +1.61% | +0.13% to +4.00% |

Retain the compact triangular copy for its confirmed compiled-entry improvement. Eight matched comparisons put complete calls at 1.245× → 1.237× C (+0.62%, paired 95% interval −1.04% to +2.66%) and compiled entry at 1.142× → 1.123× C (+1.61%, +0.13% to +4.00%). The complete-call effect remains inconclusive. Both artifacts preserve the exact outputs, successful allocation count and failure behavior.

Each confirmation contains a verifier for worker fingerprints, process output, ratios and paired intervals.
