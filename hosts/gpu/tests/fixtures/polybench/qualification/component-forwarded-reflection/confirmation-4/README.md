# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.192× | 1.052× | +13.37% | +3.59% to +20.91% |
| durbin | screen | entry | 1.322× | 1.290× | +2.49% | -3.66% to +10.28% |
| durbin | confirm | whole | 1.243× | 1.146× | +8.47% | +3.16% to +16.67% |
| durbin | confirm | entry | 1.387× | 1.274× | +8.87% | -1.25% to +15.76% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
