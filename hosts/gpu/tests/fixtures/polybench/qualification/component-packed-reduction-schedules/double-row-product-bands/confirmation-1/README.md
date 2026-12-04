# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.159× | 1.221× | -5.08% | -11.90% to -0.72% |
| 2mm | screen | entry | 1.966× | 2.023× | -2.82% | -10.42% to +1.70% |
| 2mm | confirm | whole | 1.219× | 1.228× | -0.72% | -10.24% to +15.94% |
| 2mm | confirm | entry | 2.085× | 2.170× | -3.92% | -12.55% to +1.70% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
