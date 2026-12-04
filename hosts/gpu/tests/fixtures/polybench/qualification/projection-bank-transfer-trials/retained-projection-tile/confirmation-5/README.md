# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.293× | 1.329× | -2.75% | -7.24% to +2.84% |
| gramschmidt | screen | entry | 1.140× | 1.171× | -2.61% | -7.15% to +3.11% |
| gramschmidt | confirm | whole | 1.218× | 1.236× | -1.46% | -5.23% to +6.46% |
| gramschmidt | confirm | entry | 1.165× | 1.122× | +3.83% | -0.51% to +9.04% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
