# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.295× | 1.422× | -8.90% | -14.74% to -2.21% |
| gramschmidt | screen | entry | 1.170× | 1.182× | -1.02% | -8.34% to +5.31% |
| gramschmidt | confirm | whole | 1.307× | 1.430× | -8.57% | -15.53% to -2.18% |
| gramschmidt | confirm | entry | 1.133× | 1.224× | -7.43% | -9.69% to -0.52% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
