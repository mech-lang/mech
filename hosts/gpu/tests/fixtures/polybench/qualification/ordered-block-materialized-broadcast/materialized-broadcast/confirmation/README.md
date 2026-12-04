# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.434× | 1.708× | -16.03% | -24.72% to +2.40% |
| 2mm | screen | entry | 1.597× | 2.158× | -25.99% | -32.25% to -20.83% |
| 2mm | confirm | whole | 1.310× | 1.577× | -16.93% | -23.98% to -4.39% |
| 2mm | confirm | entry | 1.612× | 2.071× | -22.16% | -25.00% to -18.39% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
