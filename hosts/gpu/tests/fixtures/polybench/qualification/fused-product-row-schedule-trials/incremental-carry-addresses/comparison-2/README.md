# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.071× | 1.168× | -8.33% | -14.50% to +0.81% |
| 2mm | screen | entry | 1.860× | 1.860× | -0.01% | -5.45% to +11.72% |
| 2mm | confirm | whole | 1.152× | 1.126× | +2.34% | -8.86% to +11.88% |
| 2mm | confirm | entry | 1.860× | 1.744× | +6.66% | +1.26% to +21.82% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
