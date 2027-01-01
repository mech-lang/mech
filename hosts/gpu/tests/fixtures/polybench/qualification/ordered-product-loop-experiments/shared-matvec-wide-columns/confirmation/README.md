# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.104× | 2.070× | +1.68% | -8.02% to +13.48% |
| bicg | screen | whole | 1.176× | 1.341× | -12.29% | -20.15% to -6.17% |
| mvt | screen | entry | 1.318× | 1.454× | -9.38% | -18.75% to -2.07% |
| bicg | screen | entry | 0.959× | 1.164× | -17.62% | -24.70% to -10.02% |
| mvt | confirm | whole | 1.999× | 2.030× | -1.55% | -12.69% to +6.66% |
| bicg | confirm | whole | 1.151× | 1.442× | -20.17% | -26.01% to -14.02% |
| mvt | confirm | entry | 1.266× | 1.485× | -14.70% | -24.56% to -1.19% |
| bicg | confirm | entry | 1.041× | 1.135× | -8.34% | -15.21% to -3.45% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
