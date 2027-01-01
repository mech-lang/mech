# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.953× | 1.167× | -18.38% | -50.14% to -5.63% |
| 3mm | screen | entry | 1.739× | 1.306× | +33.16% | +27.27% to +42.93% |
| 3mm | confirm | whole | 1.075× | 1.122× | -4.17% | -25.60% to +2.24% |
| 3mm | confirm | entry | 1.659× | 1.333× | +24.40% | +17.24% to +33.11% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
