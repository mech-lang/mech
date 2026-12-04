# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.247× | 1.156× | +7.82% | +2.50% to +15.19% |
| gramschmidt | screen | entry | 1.160× | 1.062× | +9.31% | +4.58% to +21.24% |
| gramschmidt | confirm | whole | 1.181× | 1.121× | +5.38% | +0.01% to +9.22% |
| gramschmidt | confirm | entry | 1.103× | 1.024× | +7.65% | +2.85% to +12.46% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
