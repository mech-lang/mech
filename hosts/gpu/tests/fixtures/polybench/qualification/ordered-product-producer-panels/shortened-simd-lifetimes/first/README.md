# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.381× | 1.628× | -15.21% | -47.55% to +10.31% |
| 2mm | screen | entry | 1.768× | 1.975× | -10.50% | -13.43% to +6.75% |
| 2mm | confirm | whole | 1.376× | 1.413× | -2.62% | -14.57% to +15.58% |
| 2mm | confirm | entry | 1.564× | 1.764× | -11.34% | -20.49% to +4.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
