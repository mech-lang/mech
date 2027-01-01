# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.188× | 1.103× | +7.67% | +2.17% to +14.60% |
| gramschmidt | screen | entry | 1.043× | 1.030× | +1.19% | -4.50% to +6.61% |
| gramschmidt | confirm | whole | 1.164× | 1.091× | +6.70% | -1.05% to +14.46% |
| gramschmidt | confirm | entry | 1.036× | 1.030× | +0.58% | -6.05% to +4.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
