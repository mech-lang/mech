# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.244× | 1.244× | +0.00% | -3.39% to +5.04% |
| gramschmidt | screen | entry | 1.158× | 1.097× | +5.55% | -3.11% to +10.47% |
| gramschmidt | confirm | whole | 1.247× | 1.229× | +1.46% | -2.87% to +7.03% |
| gramschmidt | confirm | entry | 1.158× | 1.127× | +2.70% | -0.01% to +7.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
