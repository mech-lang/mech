# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.878× | 1.163× | -24.47% | -26.47% to -18.01% |
| 3mm | screen | entry | 2.164× | 1.673× | +29.37% | -2.01% to +78.05% |
| 3mm | confirm | whole | 1.000× | 1.274× | -21.51% | -27.86% to -15.57% |
| 3mm | confirm | entry | 1.629× | 1.653× | -1.46% | -7.77% to +62.64% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
