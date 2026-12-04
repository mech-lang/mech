# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.208× | 1.408× | -14.20% | -20.32% to -2.22% |
| 2mm | screen | entry | 1.968× | 2.173× | -9.41% | -21.26% to -1.53% |
| 2mm | confirm | whole | 1.195× | 1.469× | -18.69% | -24.71% to -13.54% |
| 2mm | confirm | entry | 2.036× | 2.191× | -7.07% | -11.99% to -2.25% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
