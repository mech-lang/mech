# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.244× | 1.293× | -3.78% | -7.34% to +0.02% |
| gramschmidt | screen | entry | 1.091× | 1.139× | -4.23% | -8.34% to +0.51% |
| gramschmidt | confirm | whole | 1.227× | 1.215× | +0.96% | -5.61% to +6.73% |
| gramschmidt | confirm | entry | 1.197× | 1.167× | +2.63% | -6.19% to +6.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
