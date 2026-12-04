# SIMD spill forwarding in the inline right product

The AArch64 spill-forwarding proof admits complete SIMD slots in the unchanged inline schedule. It forwards only from a live register that still matches the private stack location. The allocated source and decoded programs pass the backend symbolic register checker.

The original and decoded checks matched 1,800 edge invocations. Both primary workers and Objects match for every other focused program. Every ratio uses fresh strict C measurements at the same boundary.

| Comparator | Phase | Boundary | Previous Mech/C | Forwarded Mech/C | Speedup | Paired 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Selected | screen | Complete call | 0.989× | 1.192× | -17.06% | -20.19% to -8.42% |
| Selected | screen | Compiled entry | 1.234× | 1.565× | -21.14% | -25.72% to -13.40% |
| Selected | confirm | Complete call | 0.977× | 1.164× | -16.01% | -25.67% to -6.56% |
| Selected | confirm | Compiled entry | 1.273× | 1.430× | -10.99% | -24.14% to -5.26% |
| Inline full rows | screen | Complete call | 0.878× | 1.163× | -24.47% | -26.47% to -18.01% |
| Inline full rows | screen | Compiled entry | 2.164× | 1.673× | +29.37% | -2.01% to +78.05% |
| Inline full rows | confirm | Complete call | 1.000× | 1.274× | -21.51% | -27.86% to -15.57% |
| Inline full rows | confirm | Compiled entry | 1.629× | 1.653× | -1.46% | -7.77% to +62.64% |

The reached work includes 432 scalar coefficient loads, 7,784 matrix vector loads and 38 stack vector loads. The initial inline transformation used 432, 7,784 and 518 respectively. The forwarded code preserves 10,800 vector products and 10,800 ordered vector additions.

The instruction comparison finds exactly 287 changed static instructions in each form. Every change replaces a stack reload with a SIMD register copy at the same offset. The standard execution reduces 518 stack loads to 38. Complete calls regressed against both comparators. The compiled-entry confirmation against the inline comparator leaves the effect inconclusive.

Run `python3 selected/verify.py` and `python3 inline/verify.py` to reconstruct the two matched comparisons.
