# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.462× | 1.145× | +27.64% | +16.22% to +43.82% |
| 2mm | screen | entry | 1.679× | 1.952× | -14.02% | -19.51% to -5.52% |
| 2mm | confirm | whole | 1.374× | 1.232× | +11.58% | -4.39% to +27.45% |
| 2mm | confirm | entry | 1.598× | 1.896× | -15.74% | -20.24% to -7.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
