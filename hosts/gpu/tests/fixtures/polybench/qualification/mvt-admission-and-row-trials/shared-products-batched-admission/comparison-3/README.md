# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.052× | 1.034× | +1.72% | -7.57% to +12.29% |
| mvt | screen | entry | 0.790× | 0.806× | -1.92% | -9.24% to +12.50% |
| mvt | confirm | whole | 1.170× | 1.136× | +2.97% | -12.47% to +25.51% |
| mvt | confirm | entry | 0.847× | 0.780× | +8.60% | -7.42% to +10.96% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
