# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.023× | 1.421× | -27.98% | -48.18% to -21.43% |
| 3mm | screen | entry | 1.316× | 1.786× | -26.33% | -33.62% to -15.06% |
| 3mm | confirm | whole | 0.960× | 1.379× | -30.33% | -43.05% to -25.88% |
| 3mm | confirm | entry | 1.210× | 1.613× | -25.00% | -33.49% to -5.14% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
