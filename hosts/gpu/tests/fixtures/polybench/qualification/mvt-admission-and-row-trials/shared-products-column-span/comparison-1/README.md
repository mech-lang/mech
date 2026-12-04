# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.030× | 1.031× | -0.04% | -8.54% to +16.55% |
| mvt | screen | entry | 0.902× | 0.831× | +8.46% | -6.39% to +21.77% |
| mvt | confirm | whole | 1.102× | 1.119× | -1.53% | -11.72% to +5.79% |
| mvt | confirm | entry | 0.794× | 0.824× | -3.60% | -15.82% to +8.87% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
