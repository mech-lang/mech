# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.033× | 1.300× | -20.55% | -27.99% to -9.66% |
| mvt | screen | entry | 0.844× | 0.938× | -10.00% | -24.29% to +7.11% |
| mvt | confirm | whole | 1.103× | 1.378× | -20.01% | -27.96% to -8.33% |
| mvt | confirm | entry | 0.900× | 1.016× | -11.45% | -27.04% to -0.04% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
