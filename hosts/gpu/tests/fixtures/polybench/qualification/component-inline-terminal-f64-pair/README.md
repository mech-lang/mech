# Automatic inline backing for terminal F64 pairs

A fresh, unexpanded owner registry lets the existing ordinary owner storage provide a 1 KiB uninitialized slot for a small complete pair. Both fields retain their own owner token and disjoint, aligned span. A pair with a live neighbor or larger geometry uses the existing allocation. The bounded workspace keeps its original source-order requests and refusal behavior.

Both programs replace one 752-byte physical allocation and release with inline placement. Each still reports two requests and 640 live payload bytes at the peak. The existing ordinary adapter creates its owner storage inside the complete-call clock. The compiled-entry clock covers all result reservation, initialization, computation and publication done by the entry.

The original and decoded workers match over 2,296 calls across the two programs and a separately written equivalent product graph. The checks cover both sides of the slot-size limit, both owner release orders, a second allocation while the first pair is live, bounded denial, exceptional data, and retry. The standalone runtime suites pass with 39 and 36 tests.

| Program | Boundary | Previous Mech/C | Inline Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.586× | 1.407× | +12.72% | +6.79% to +22.14% |
| MVT | Compiled entry | 1.204× | 1.262× | -4.60% | -8.92% to +3.04% |
| BICG | Complete call | 0.812× | 0.746× | +8.78% | +4.19% to +22.14% |
| BICG | Compiled entry | 0.941× | 0.776× | +21.18% | +6.27% to +30.63% |

All comparisons use fresh strict C observations. The main table pools two 24-block confirmations with a common runtime source tree.

The additional crossover times the original released executable, the rebound control, the candidate, and C in the same 48 blocks. Both complete-call gains reproduce against the originally released executables. The MVT entry effect remains inconclusive.

| Program | Boundary | Released Mech/C | Inline Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.559× | 1.339× | +16.49% | +6.46% to +21.25% |
| MVT | Compiled entry | 1.295× | 1.221× | +6.04% | -1.14% to +12.24% |
| BICG | Complete call | 0.926× | 0.819× | +13.00% | +4.92% to +24.36% |
| BICG | Compiled entry | 0.846× | 0.820× | +3.15% | -2.96% to +12.48% |

Run `python3 verify.py` from each component comparison directory to recompute its results. Holdouts are reserved for the frozen combined evaluation.
