# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.989× | 0.930× | +6.30% | -6.12% to +18.39% |
| 3mm | screen | entry | 1.278× | 1.587× | -19.49% | -24.86% to -7.82% |
| 3mm | confirm | whole | 1.040× | 1.085× | -4.18% | -15.82% to +14.26% |
| 3mm | confirm | entry | 1.242× | 1.475× | -15.82% | -22.36% to -2.59% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
