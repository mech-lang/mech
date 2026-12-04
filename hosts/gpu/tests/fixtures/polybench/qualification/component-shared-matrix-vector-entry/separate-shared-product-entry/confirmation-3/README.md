# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.167× | 1.200× | -2.73% | -8.11% to +12.07% |
| bicg | screen | whole | 0.682× | 0.682× | +0.00% | -13.00% to +13.17% |
| mvt | screen | entry | 0.875× | 0.813× | +7.61% | -7.38% to +28.86% |
| bicg | screen | entry | 0.621× | 0.662× | -6.17% | -16.37% to +2.24% |
| mvt | confirm | whole | 1.197× | 1.089× | +9.88% | +1.53% to +18.96% |
| bicg | confirm | whole | 0.628× | 0.651× | -3.64% | -13.78% to +1.80% |
| mvt | confirm | entry | 0.905× | 0.937× | -3.38% | -12.93% to +10.76% |
| bicg | confirm | entry | 0.653× | 0.680× | -4.07% | -14.54% to +9.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
