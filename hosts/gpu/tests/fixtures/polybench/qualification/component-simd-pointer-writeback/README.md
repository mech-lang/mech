# ARM64 vector-access writeback

Durbin executed two vector loads with writeback and nine instructions per vector pair, matching strict C. The four-case compiled-entry geometric mean regressed in two confirmations. Every individual interval crosses zero in the pooled result. The previous compiler remains the selected baseline.

The backend combines a vector load or store with its pointer increment. The Durbin dot loop executed 3,420 instructions over 380 vector pairs, down from 4,180. BiCG reached 84 writeback loads and 84 writeback stores. MVT reached 100 of each. Cholesky reached 10,260 writeback loads. All 30 programs passed exact output qualification in their source and decoded forms. The eight existing complete-call wins had identical Objects and timed workers.

Durbin still carries two address dependencies across iterations. Previously the integer instructions that produced the next pointers could issue independently of the loads. Writeback ties each new pointer to the memory instruction. The timing establishes a slowdown for the four-case group at compiled entry. The address dependency is a hypothesis for the cause.

## Pooled confirmations

| Boundary | Program | Previous Mech/C | Writeback Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Complete call | bicg | 1.125× | 1.097× | +2.55% | -7.21% to +7.81% |
| Complete call | durbin | 1.214× | 1.246× | -2.58% | -14.52% to +4.12% |
| Complete call | cholesky | 1.534× | 1.515× | +1.22% | -3.33% to +5.99% |
| Complete call | mvt | 2.200× | 2.152× | +2.20% | -5.43% to +17.52% |
| Complete call | Geometric mean | 1.465× | 1.453× | +0.83% | -3.83% to +4.60% |
| Compiled entry | bicg | 1.046× | 1.068× | -2.03% | -11.46% to +7.51% |
| Compiled entry | cholesky | 1.334× | 1.356× | -1.61% | -3.52% to +1.90% |
| Compiled entry | durbin | 1.285× | 1.381× | -7.00% | -9.39% to +0.74% |
| Compiled entry | mvt | 1.423× | 1.500× | -5.11% | -15.09% to +2.40% |
| Compiled entry | Geometric mean | 1.264× | 1.316× | -3.96% | -7.41% to -0.22% |

The pooled estimates use the two fresh matched confirmations. The [independent observations](../component-simd-pointer-writeback-recheck/README.md) use the same binary hashes and a distinct balanced process order. All timing was on optimization cases.

## First campaign

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.297× | 2.157× | +6.50% | -3.91% to +13.93% |
| cholesky | screen | whole | 1.549× | 1.529× | +1.33% | -3.70% to +6.91% |
| durbin | screen | whole | 1.243× | 1.283× | -3.11% | -7.84% to +6.68% |
| bicg | screen | whole | 1.100× | 1.056× | +4.19% | -5.77% to +14.85% |
| mvt | screen | entry | 1.422× | 1.546× | -8.05% | -16.03% to +7.65% |
| cholesky | screen | entry | 1.438× | 1.435× | +0.22% | -5.21% to +6.05% |
| durbin | screen | entry | 1.333× | 1.302× | +2.43% | -4.74% to +7.32% |
| bicg | screen | entry | 1.156× | 1.212× | -4.63% | -12.47% to +7.17% |
| mvt | confirm | whole | 2.069× | 2.086× | -0.83% | -8.90% to +7.85% |
| cholesky | confirm | whole | 1.490× | 1.503× | -0.88% | -6.75% to +7.43% |
| durbin | confirm | whole | 1.164× | 1.227× | -5.12% | -10.38% to +2.19% |
| bicg | confirm | whole | 1.202× | 1.143× | +5.18% | -4.91% to +14.17% |
| mvt | confirm | entry | 1.483× | 1.534× | -3.37% | -13.04% to +5.11% |
| durbin | confirm | entry | 1.270× | 1.396× | -9.08% | -13.58% to +5.11% |
| cholesky | confirm | entry | 1.337× | 1.391× | -3.86% | -7.02% to +3.28% |
| bicg | confirm | entry | 1.110× | 1.055× | +5.17% | -13.64% to +20.83% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
