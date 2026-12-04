# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.552× | 1.742× | -10.88% | -23.36% to +3.98% |
| 2mm | screen | entry | 1.762× | 2.162× | -18.49% | -25.13% to -10.11% |
| 2mm | confirm | whole | 1.486× | 1.690× | -12.06% | -19.76% to +1.28% |
| 2mm | confirm | entry | 1.707× | 2.000× | -14.62% | -21.09% to -10.24% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
