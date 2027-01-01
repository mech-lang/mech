# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.064× | 1.113× | -4.35% | -14.52% to +2.93% |
| bicg | screen | whole | 0.587× | 0.522× | +12.50% | +3.88% to +24.89% |
| mvt | screen | entry | 0.836× | 0.866× | -3.48% | -20.29% to +13.17% |
| bicg | screen | entry | 0.653× | 0.639× | +2.19% | -17.91% to +22.57% |
| mvt | confirm | whole | 1.049× | 1.066× | -1.59% | -11.51% to +12.15% |
| bicg | confirm | whole | 0.611× | 0.533× | +14.66% | +0.05% to +33.35% |
| mvt | confirm | entry | 0.871× | 0.903× | -3.52% | -11.45% to +7.76% |
| bicg | confirm | entry | 0.630× | 0.575× | +9.49% | +0.00% to +30.97% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
