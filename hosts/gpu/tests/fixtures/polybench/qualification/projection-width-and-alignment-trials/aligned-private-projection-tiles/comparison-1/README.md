# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.295× | 1.337× | -3.15% | -7.45% to +1.89% |
| gramschmidt | screen | entry | 1.171× | 1.164× | +0.53% | -2.14% to +4.88% |
| gramschmidt | confirm | whole | 1.307× | 1.277× | +2.37% | -2.82% to +6.74% |
| gramschmidt | confirm | entry | 1.148× | 1.191× | -3.61% | -7.08% to +1.04% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
