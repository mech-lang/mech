# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.281× | 1.473× | -13.01% | -16.66% to -3.25% |
| gramschmidt | screen | entry | 1.211× | 1.319× | -8.23% | -16.45% to -0.49% |
| gramschmidt | confirm | whole | 1.331× | 1.477× | -9.85% | -15.86% to -3.32% |
| gramschmidt | confirm | entry | 1.169× | 1.229× | -4.91% | -9.86% to +3.13% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
