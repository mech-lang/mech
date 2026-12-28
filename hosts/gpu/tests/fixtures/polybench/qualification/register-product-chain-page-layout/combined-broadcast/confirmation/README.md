# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.357× | 1.634× | -16.96% | -24.36% to +5.46% |
| 2mm | screen | entry | 1.743× | 3.133× | -44.35% | -55.62% to -22.32% |
| 2mm | confirm | whole | 1.345× | 1.473× | -8.65% | -19.16% to +5.71% |
| 2mm | confirm | entry | 1.691× | 3.417× | -50.52% | -55.63% to -22.63% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
