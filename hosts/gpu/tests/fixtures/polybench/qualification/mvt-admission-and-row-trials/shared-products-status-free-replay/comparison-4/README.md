# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.000× | 1.072× | -6.68% | -15.20% to +5.13% |
| mvt | screen | entry | 0.909× | 0.894× | +1.63% | -9.13% to +16.67% |
| mvt | confirm | whole | 1.016× | 1.080× | -5.96% | -13.53% to +12.44% |
| mvt | confirm | entry | 0.898× | 0.983× | -8.61% | -14.79% to -1.71% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
