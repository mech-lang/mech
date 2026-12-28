# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.269× | 1.439× | -11.86% | -15.87% to -6.86% |
| gramschmidt | screen | entry | 1.139× | 1.277× | -10.86% | -16.66% to -3.82% |
| gramschmidt | confirm | whole | 1.319× | 1.464× | -9.88% | -14.18% to -4.56% |
| gramschmidt | confirm | entry | 1.163× | 1.253× | -7.20% | -13.19% to -0.99% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
