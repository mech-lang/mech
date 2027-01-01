# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.205× | 1.289× | -6.49% | -13.65% to +6.07% |
| 2mm | screen | entry | 1.962× | 2.050× | -4.29% | -10.48% to +0.62% |
| 2mm | confirm | whole | 1.156× | 1.294× | -10.66% | -16.44% to -5.77% |
| 2mm | confirm | entry | 1.903× | 1.988× | -4.29% | -8.82% to +2.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
