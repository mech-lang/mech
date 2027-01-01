# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.250× | 1.238× | +0.95% | -7.41% to +7.00% |
| gramschmidt | screen | entry | 1.139× | 1.122× | +1.53% | -3.98% to +6.25% |
| gramschmidt | confirm | whole | 1.287× | 1.259× | +2.28% | -6.29% to +7.47% |
| gramschmidt | confirm | entry | 1.132× | 1.120× | +1.07% | -3.72% to +4.83% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
