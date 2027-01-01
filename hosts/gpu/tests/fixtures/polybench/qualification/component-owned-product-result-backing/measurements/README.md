# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.269× | 1.546× | -17.92% | -26.79% to -8.33% |
| 3mm | screen | whole | 0.979× | 1.153× | -15.07% | -19.09% to -2.29% |
| atax | screen | whole | 0.950× | 0.900× | +5.53% | -6.34% to +17.18% |
| 3mm | screen | entry | 1.447× | 2.894× | -50.00% | -55.17% to -30.95% |
| 2mm | screen | entry | 2.070× | 2.000× | +3.47% | -3.29% to +9.43% |
| atax | screen | entry | 1.064× | 1.080× | -1.52% | -13.14% to +2.98% |
| 2mm | confirm | whole | 1.163× | 1.512× | -23.12% | -26.00% to -16.70% |
| 3mm | confirm | whole | 1.098× | 1.328× | -17.31% | -26.50% to -2.06% |
| atax | confirm | whole | 0.928× | 0.964× | -3.75% | -8.65% to +6.45% |
| 3mm | confirm | entry | 1.330× | 2.771× | -51.99% | -56.68% to -47.04% |
| 2mm | confirm | entry | 1.917× | 1.881× | +1.88% | -6.56% to +9.87% |
| atax | confirm | entry | 1.051× | 1.033× | +1.69% | -11.29% to +13.14% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
