# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.988× | 1.153× | -14.28% | -25.14% to +21.92% |
| 3mm | screen | entry | 1.286× | 1.681× | -23.52% | -29.66% to -17.65% |
| 3mm | confirm | whole | 1.128× | 1.183× | -4.61% | -13.59% to +19.99% |
| 3mm | confirm | entry | 1.264× | 1.536× | -17.70% | -23.76% to -14.37% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
