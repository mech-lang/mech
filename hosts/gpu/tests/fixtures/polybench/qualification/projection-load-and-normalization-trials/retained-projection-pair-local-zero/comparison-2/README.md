# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.241× | 1.271× | -2.34% | -5.60% to +2.97% |
| gramschmidt | screen | entry | 1.122× | 1.183× | -5.13% | -8.16% to -1.06% |
| gramschmidt | confirm | whole | 1.288× | 1.276× | +0.96% | -7.01% to +5.26% |
| gramschmidt | confirm | entry | 1.139× | 1.175× | -3.08% | -6.06% to +1.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
