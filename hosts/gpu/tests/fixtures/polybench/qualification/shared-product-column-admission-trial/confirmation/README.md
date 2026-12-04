# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.170× | 1.031× | +13.51% | -3.66% to +24.58% |
| bicg | screen | whole | 0.588× | 0.640× | -8.13% | -19.61% to +5.36% |
| mvt | screen | entry | 0.984× | 0.889× | +10.71% | +1.87% to +14.22% |
| bicg | screen | entry | 0.603× | 0.680× | -11.32% | -17.22% to +2.15% |
| mvt | confirm | whole | 1.267× | 1.183× | +7.07% | -2.66% to +19.17% |
| bicg | confirm | whole | 0.651× | 0.709× | -8.15% | -17.62% to +0.09% |
| mvt | confirm | entry | 1.016× | 0.983× | +3.38% | -8.18% to +14.76% |
| bicg | confirm | entry | 0.597× | 0.667× | -10.40% | -18.50% to +4.38% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
