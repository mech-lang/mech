# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.125× | 1.250× | -9.99% | -21.53% to +4.63% |
| 2mm | screen | entry | 1.939× | 1.866× | +3.91% | -1.97% to +6.57% |
| 2mm | confirm | whole | 1.211× | 1.175× | +3.09% | -15.31% to +14.02% |
| 2mm | confirm | entry | 2.000× | 2.036× | -1.75% | -5.61% to +1.83% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
