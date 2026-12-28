# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 0.970× | 0.978× | -0.88% | -2.26% to +0.89% |
| deriche | screen | entry | 1.041× | 1.005× | +3.62% | -0.29% to +5.86% |
| deriche | confirm | whole | 0.980× | 0.976× | +0.44% | -1.24% to +3.63% |
| deriche | confirm | entry | 0.988× | 0.973× | +1.59% | -1.79% to +3.81% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
