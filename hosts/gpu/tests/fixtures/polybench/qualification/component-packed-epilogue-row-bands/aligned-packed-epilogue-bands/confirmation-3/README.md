# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.315× | 1.585× | -17.04% | -21.73% to -9.32% |
| 2mm | screen | entry | 1.605× | 1.889× | -15.03% | -21.29% to -9.60% |
| 2mm | confirm | whole | 1.424× | 1.717× | -17.01% | -24.19% to +1.13% |
| 2mm | confirm | entry | 1.585× | 1.854× | -14.48% | -20.24% to -10.05% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
