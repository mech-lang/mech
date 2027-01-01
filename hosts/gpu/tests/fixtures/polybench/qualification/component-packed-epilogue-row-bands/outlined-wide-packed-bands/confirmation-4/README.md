# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.457× | 1.610× | -9.47% | -15.07% to -1.80% |
| 2mm | screen | entry | 1.737× | 2.337× | -25.67% | -48.65% to -13.95% |
| 2mm | confirm | whole | 1.459× | 1.615× | -9.65% | -13.79% to +1.24% |
| 2mm | confirm | entry | 1.641× | 2.038× | -19.50% | -51.87% to -13.49% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
