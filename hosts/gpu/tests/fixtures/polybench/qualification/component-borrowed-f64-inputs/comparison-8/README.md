# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 0.916× | 0.933× | -1.80% | -7.11% to +16.89% |
| mvt | screen | entry | 0.896× | 0.827× | +8.30% | +0.00% to +21.70% |
| mvt | confirm | whole | 1.090× | 1.036× | +5.13% | +0.00% to +20.29% |
| mvt | confirm | entry | 0.983× | 0.984× | -0.04% | -6.95% to +14.84% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
