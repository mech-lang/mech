# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.322× | 1.543× | -14.29% | -23.44% to -7.48% |
| 2mm | screen | entry | 1.701× | 1.920× | -11.40% | -16.39% to +6.01% |
| 2mm | confirm | whole | 1.522× | 1.593× | -4.43% | -17.74% to +9.10% |
| 2mm | confirm | entry | 1.667× | 2.148× | -22.41% | -28.10% to -14.46% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
