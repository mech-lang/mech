# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.090× | 1.108× | -1.59% | -12.07% to +13.12% |
| bicg | screen | whole | 0.614× | 0.591× | +3.83% | -5.81% to +17.20% |
| mvt | screen | entry | 0.850× | 0.950× | -10.53% | -26.14% to +5.88% |
| bicg | screen | entry | 0.600× | 0.685× | -12.50% | -18.70% to -2.10% |
| mvt | confirm | whole | 1.085× | 1.050× | +3.25% | -7.34% to +13.28% |
| bicg | confirm | whole | 0.628× | 0.604× | +3.97% | -3.78% to +19.20% |
| mvt | confirm | entry | 0.870× | 0.855× | +1.67% | -6.64% to +11.64% |
| bicg | confirm | entry | 0.575× | 0.740× | -22.22% | -28.53% to -8.72% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
