# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.333× | 1.579× | -15.55% | -22.14% to -9.55% |
| 2mm | screen | entry | 1.714× | 2.143× | -20.00% | -39.58% to -13.45% |
| 2mm | confirm | whole | 1.490× | 1.660× | -10.23% | -16.29% to +7.10% |
| 2mm | confirm | entry | 1.774× | 2.143× | -17.23% | -29.23% to -9.38% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
