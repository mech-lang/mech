# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.922× | 0.935× | -1.37% | -5.53% to +6.11% |
| durbin | screen | entry | 0.938× | 0.985× | -4.76% | -13.85% to +5.09% |
| durbin | confirm | whole | 0.912× | 0.924× | -1.32% | -10.49% to +9.94% |
| durbin | confirm | entry | 1.000× | 1.016× | -1.54% | -6.16% to +6.68% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
