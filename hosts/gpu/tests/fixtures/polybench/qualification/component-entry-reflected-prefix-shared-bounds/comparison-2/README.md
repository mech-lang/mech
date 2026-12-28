# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.948× | 0.934× | +1.42% | -2.83% to +5.86% |
| durbin | screen | entry | 1.015× | 1.031× | -1.49% | -7.23% to +4.76% |
| durbin | confirm | whole | 0.963× | 0.877× | +9.83% | +0.00% to +14.68% |
| durbin | confirm | entry | 1.016× | 1.032× | -1.54% | -4.61% to +3.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
