# Store ordered producer bands in the consumer layout

Full four-row bands store adjacent rows for each reduction term. The store writes the existing private band directly in that layout. Partial bands keep row-major storage. The consumer accumulates independent output rows in SIMD, in the original term order, and restores row-major lanes before the checked output epilogue.

Original and decoded calls matched the previous compiler across zero and odd dimensions, signed zero, exceptional values, shape errors and allocation denials. The other scoped original and decoded workers match exactly. The counting diagnostic preserved both calls’ full output.

| Consumer tile | Complete call / C | 95% speedup interval | Compiled entry / C | 95% speedup interval | Broadcast loads | 128-bit loads |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Four columns | 1.368× → 1.203× (+13.71%) | +8.04% to +24.94% | 1.669× → 2.089× (-20.09%) | -24.44% to -14.82% | 6,624 → 3,168 | 1,848 → 2,712 |
| Two columns | 1.500× → 1.797× (-16.49%) | -36.83% to -5.75% | 1.780× → 2.115× (-15.82%) | -20.55% to -11.16% | 6,624 → 3,168 | 1,848 → 3,576 |

The ordered arithmetic executed 13,920 multiplications and 13,632 additions in each call, including epilogues. Both layouts write the same 576 intermediate bytes within each full band.

The four-column tile grew the arithmetic helper from 1,956 to 2,428 bytes, with 12 direct stack accesses per call compared with eight. The two-column tile reduced the helper to 1,980 bytes and ten direct stack accesses. It read 864 more 128-bit vectors than the four-column tile and the compiled-entry regression persisted.

## Matched function placement for the four-column tile

The diagnostic links preserve each timed Object and put the compiled entry, generic computation and arithmetic helper at identical addresses across the two arms. The timing boundaries are the same as in the ordinary comparison.

| Comparison | Boundary | Mech/C | 95% speedup interval |
| --- | --- | ---: | ---: |
| First | entry | 2.659× → 2.153× (+23.50%) | -2.52% to +75.83% |
| First | whole | 1.819× → 1.409× (+29.05%) | +11.11% to +40.43% |
| Second | entry | 3.368× → 2.010× (+67.58%) | -3.19% to +85.34% |
| Second | whole | 1.754× → 1.331× (+31.86%) | +14.80% to +41.10% |

The compiled-entry point estimates reverse under the diagnostic placement. Both diagnostic entry intervals span zero. The original links show a repeatable regression. The specific processor or linker interaction remains unresolved.

The compiler keeps its previously published schedule.

Run `python3 verify.py` to verify exact executable fingerprints, output, ratios and intervals.
