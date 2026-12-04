# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.383× | 1.419× | -2.52% | -10.38% to +3.11% |
| gramschmidt | screen | entry | 1.274× | 1.354× | -5.86% | -13.38% to -0.95% |
| gramschmidt | confirm | whole | 1.315× | 1.494× | -11.99% | -14.81% to -4.36% |
| gramschmidt | confirm | entry | 1.165× | 1.250× | -6.83% | -15.94% to -0.02% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
