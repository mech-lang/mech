# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.949× | 0.872× | +8.81% | -3.28% to +23.33% |
| 3mm | screen | entry | 1.261× | 1.877× | -32.79% | -50.45% to -20.74% |
| 3mm | confirm | whole | 1.043× | 0.902× | +15.53% | +6.55% to +24.84% |
| 3mm | confirm | entry | 1.232× | 2.538× | -51.47% | -55.10% to -27.62% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
