# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.018× | 0.947× | +7.50% | +2.44% to +11.39% |
| gramschmidt | screen | entry | 0.932× | 0.951× | -1.97% | -7.42% to +4.62% |
| gramschmidt | confirm | whole | 1.024× | 0.976× | +4.98% | +2.41% to +9.93% |
| gramschmidt | confirm | entry | 0.916× | 0.940× | -2.55% | -5.71% to +2.62% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
