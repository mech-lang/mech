# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.006× | 1.023× | -1.67% | -8.26% to +8.04% |
| 3mm | screen | entry | 1.781× | 1.252× | +42.28% | +26.79% to +50.33% |
| 3mm | confirm | whole | 1.057× | 1.040× | +1.65% | -13.88% to +10.41% |
| 3mm | confirm | entry | 1.664× | 1.242× | +33.95% | +24.40% to +42.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
