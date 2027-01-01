# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.329× | 1.467× | -9.38% | -14.11% to -0.86% |
| gramschmidt | screen | entry | 1.163× | 1.169× | -0.51% | -7.78% to +5.74% |
| gramschmidt | confirm | whole | 1.262× | 1.387× | -8.99% | -15.13% to -4.75% |
| gramschmidt | confirm | entry | 1.120× | 1.203× | -6.96% | -13.08% to -2.10% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
