# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.230× | 1.435× | -14.29% | -26.43% to -3.70% |
| 2mm | screen | entry | 1.741× | 3.176× | -45.18% | -54.72% to -23.27% |
| 2mm | confirm | whole | 1.433× | 1.628× | -11.97% | -30.38% to +11.74% |
| 2mm | confirm | entry | 1.713× | 2.621× | -34.65% | -48.97% to -15.64% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
