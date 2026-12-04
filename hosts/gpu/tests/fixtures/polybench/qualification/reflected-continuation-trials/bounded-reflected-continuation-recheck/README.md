# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.282× | 1.205× | +6.38% | -2.04% to +15.07% |
| durbin | screen | entry | 1.233× | 1.202× | +2.59% | -6.13% to +12.50% |
| durbin | confirm | whole | 1.276× | 1.237× | +3.22% | -5.19% to +11.40% |
| durbin | confirm | entry | 1.344× | 1.295× | +3.77% | -3.75% to +8.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
