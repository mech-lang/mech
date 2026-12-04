# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.352× | 1.770× | -23.61% | -31.25% to +0.61% |
| 2mm | screen | entry | 1.742× | 1.904× | -8.49% | -22.75% to -0.60% |
| 2mm | confirm | whole | 1.404× | 1.885× | -25.52% | -33.02% to -0.03% |
| 2mm | confirm | entry | 1.743× | 2.115× | -17.59% | -22.63% to -14.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
