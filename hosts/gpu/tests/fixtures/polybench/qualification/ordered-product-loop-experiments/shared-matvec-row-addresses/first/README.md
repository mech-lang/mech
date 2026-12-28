# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.172× | 2.069× | +4.98% | -10.62% to +17.12% |
| bicg | screen | whole | 1.010× | 1.031× | -1.95% | -11.70% to +4.12% |
| mvt | screen | entry | 1.323× | 1.170× | +13.10% | -2.19% to +17.34% |
| bicg | screen | entry | 0.986× | 1.000× | -1.35% | -10.41% to +0.00% |
| mvt | confirm | whole | 2.050× | 1.983× | +3.37% | -3.16% to +7.97% |
| bicg | confirm | whole | 1.054× | 1.054× | -0.02% | -11.80% to +10.45% |
| mvt | confirm | entry | 1.183× | 1.239× | -4.55% | -12.76% to +1.19% |
| bicg | confirm | entry | 1.027× | 1.108× | -7.29% | -12.20% to +1.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
