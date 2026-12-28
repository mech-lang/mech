# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.152× | 1.219× | -5.48% | -14.97% to +0.79% |
| 2mm | screen | entry | 1.908× | 1.896× | +0.61% | -2.40% to +9.07% |
| 2mm | confirm | whole | 1.073× | 1.131× | -5.06% | -16.39% to +2.87% |
| 2mm | confirm | entry | 1.786× | 1.810× | -1.33% | -8.12% to +7.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
