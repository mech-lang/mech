# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.268× | 1.281× | -0.96% | -6.58% to +3.39% |
| gramschmidt | screen | entry | 1.139× | 1.193× | -4.56% | -7.91% to +1.52% |
| gramschmidt | confirm | whole | 1.237× | 1.284× | -3.69% | -10.82% to +0.00% |
| gramschmidt | confirm | entry | 1.183× | 1.208× | -2.02% | -9.31% to +8.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
