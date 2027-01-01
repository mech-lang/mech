# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.275× | 1.408× | -9.51% | -12.21% to -3.60% |
| gramschmidt | screen | entry | 1.217× | 1.248× | -2.48% | -9.13% to +5.77% |
| gramschmidt | confirm | whole | 1.253× | 1.385× | -9.55% | -15.71% to +0.45% |
| gramschmidt | confirm | entry | 1.192× | 1.174× | +1.53% | -3.53% to +6.40% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
