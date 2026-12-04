# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.041× | 1.466× | -28.98% | -35.61% to -18.75% |
| mvt | screen | entry | 0.811× | 0.973× | -16.67% | -23.71% to -7.10% |
| mvt | confirm | whole | 1.064× | 1.274× | -16.46% | -23.83% to -6.87% |
| mvt | confirm | entry | 0.800× | 0.862× | -7.16% | -25.34% to +0.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
