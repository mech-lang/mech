# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.107× | 1.107× | +0.04% | -14.20% to +8.46% |
| mvt | screen | entry | 0.883× | 0.809× | +9.08% | -0.04% to +22.63% |
| mvt | confirm | whole | 1.193× | 1.175× | +1.50% | -12.83% to +11.16% |
| mvt | confirm | entry | 0.861× | 0.811× | +6.28% | -3.94% to +15.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
