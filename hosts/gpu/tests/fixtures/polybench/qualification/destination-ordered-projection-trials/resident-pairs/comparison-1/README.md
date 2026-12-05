# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.268× | 1.926× | -34.14% | -40.01% to -30.36% |
| gramschmidt | screen | entry | 1.061× | 1.805× | -41.22% | -43.82% to -40.54% |
| gramschmidt | confirm | whole | 1.183× | 1.957× | -39.58% | -42.58% to -35.12% |
| gramschmidt | confirm | entry | 1.091× | 1.854× | -41.13% | -43.89% to -38.16% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
