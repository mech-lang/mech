# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.355× | 1.673× | -18.98% | -26.99% to -12.86% |
| 2mm | screen | entry | 1.625× | 2.023× | -19.65% | -25.24% to -12.80% |
| 2mm | confirm | whole | 1.238× | 1.611× | -23.16% | -28.64% to -14.52% |
| 2mm | confirm | entry | 1.530× | 1.964× | -22.08% | -26.17% to -16.58% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
