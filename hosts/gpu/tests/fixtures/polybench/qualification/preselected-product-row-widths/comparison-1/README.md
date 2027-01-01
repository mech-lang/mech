# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.098× | 1.260× | -12.90% | -21.66% to -4.69% |
| 2mm | screen | entry | 1.978× | 1.915× | +3.33% | -7.00% to +11.30% |
| 2mm | confirm | whole | 1.137× | 1.245× | -8.68% | -12.87% to -3.36% |
| 2mm | confirm | entry | 1.812× | 1.859× | -2.55% | -11.45% to +7.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
