# Outlined full-width right product

Each admitted width has a local numerical function. The independent right producer runs first so the packed stages have no live vector values across the call.

The original and decoded checks matched 1,800 edge invocations. Both primary workers and Objects match for every other focused program. Every ratio uses fresh strict C measurements at the same boundary.

| Comparator | Phase | Boundary | Previous Mech/C | Outlined Mech/C | Speedup | Paired 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Selected | screen | Complete call | 0.941× | 1.050× | -10.37% | -27.04% to +12.01% |
| Selected | screen | Compiled entry | 1.349× | 1.311× | +2.89% | -11.85% to +15.81% |
| Selected | confirm | Complete call | 1.040× | 1.160× | -10.35% | -19.25% to +16.67% |
| Selected | confirm | Compiled entry | 1.278× | 1.541× | -17.02% | -22.69% to -11.71% |
| Inline full rows | screen | Complete call | 0.862× | 0.985× | -12.43% | -21.24% to -3.25% |
| Inline full rows | screen | Compiled entry | 2.060× | 1.478× | +39.39% | +5.58% to +65.96% |
| Inline full rows | confirm | Complete call | 0.864× | 0.981× | -11.95% | -29.63% to +5.53% |
| Inline full rows | confirm | Compiled entry | 2.467× | 1.476× | +67.21% | +3.28% to +71.78% |

The reached work includes 432 scalar coefficient loads, 7,784 matrix vector loads and 0 stack vector loads. The initial inline transformation used 432, 7,784 and 518 respectively. The outlined shape preserves 10,800 vector products and 10,800 ordered vector additions.

The early outlined variant recovered compiled-entry performance against its inline parent. Its complete-call point estimates were slower than the selected compiler, with both paired intervals including zero. The compiled-entry confirmation against the selected compiler showed a loss. The selected compiler retains the previous right-product schedule.

Run `python3 selected/verify.py` and `python3 inline/verify.py` to reconstruct the two matched comparisons.
