# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 0.989× | 0.937× | +5.47% | +2.43% to +10.02% |
| gramschmidt | screen | entry | 0.925× | 0.948× | -2.44% | -8.24% to +4.36% |
| gramschmidt | confirm | whole | 0.994× | 0.932× | +6.70% | +0.57% to +10.07% |
| gramschmidt | confirm | entry | 0.937× | 0.948× | -1.24% | -5.81% to +3.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
