# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.552× | 1.677× | -7.49% | -19.54% to +3.39% |
| 2mm | screen | entry | 1.756× | 2.231× | -21.31% | -31.90% to -14.89% |
| 2mm | confirm | whole | 1.287× | 1.782× | -27.80% | -32.35% to -22.61% |
| 2mm | confirm | entry | 1.630× | 2.247× | -27.47% | -30.26% to -23.59% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
