# Outlined full-width right product

Each admitted width has a local numerical function. The program executes the independent products in their original sequence.

The original and decoded checks matched 1,800 edge invocations. Both primary workers and Objects match for every other focused program. Every ratio uses fresh strict C measurements at the same boundary.

| Comparator | Phase | Boundary | Previous Mech/C | Outlined Mech/C | Speedup | Paired 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Selected | screen | Complete call | 0.967× | 1.200× | -19.44% | -45.63% to +1.63% |
| Selected | screen | Compiled entry | 1.289× | 1.477× | -12.71% | -22.92% to +10.35% |
| Selected | confirm | Complete call | 1.035× | 1.439× | -28.05% | -53.03% to -4.54% |
| Selected | confirm | Compiled entry | 1.325× | 1.512× | -12.37% | -18.74% to -4.76% |
| Inline full rows | screen | Complete call | 0.923× | 1.735× | -46.78% | -56.43% to -24.17% |
| Inline full rows | screen | Compiled entry | 2.570× | 1.383× | +85.88% | +21.36% to +111.51% |
| Inline full rows | confirm | Complete call | 0.887× | 1.824× | -51.41% | -59.28% to -19.26% |
| Inline full rows | confirm | Compiled entry | 2.073× | 1.355× | +52.99% | +9.10% to +94.44% |

The reached work includes 432 scalar coefficient loads, 7,784 matrix vector loads and 320 stack vector loads. The initial inline transformation used 432, 7,784 and 518 respectively. The outlined shape preserves 10,800 vector products and 10,800 ordered vector additions.

Restoring source order inside the outlined variant brought back 320 zero-vector stack reloads. Complete calls regressed in the confirmation against the selected compiler, and both meetings with the inline variant gave up its complete-call gain. The selected compiler retains the previous right-product schedule.

Run `python3 selected/verify.py` and `python3 inline/verify.py` to reconstruct the two matched comparisons.
