# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.622× | 2.128× | -23.79% | -34.17% to +6.34% |
| 2mm | screen | whole | 1.333× | 1.720× | -22.51% | -29.10% to -15.47% |
| 2mm | screen | entry | 2.375× | 2.250× | +5.57% | -1.61% to +13.21% |
| 3mm | screen | entry | 1.888× | 1.905× | -0.89% | -9.50% to +8.58% |
| 2mm | confirm | whole | 1.291× | 1.700× | -24.08% | -28.06% to -19.79% |
| 3mm | confirm | whole | 2.374× | 1.516× | +56.68% | -13.49% to +66.09% |
| 2mm | confirm | entry | 2.321× | 2.260× | +2.73% | -4.37% to +12.56% |
| 3mm | confirm | entry | 1.913× | 2.077× | -7.88% | -31.51% to +5.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
