# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.158× | 1.181× | -2.00% | -8.13% to +8.11% |
| gramschmidt | screen | entry | 1.090× | 1.066× | +2.25% | -3.43% to +5.26% |
| gramschmidt | confirm | whole | 1.127× | 1.048× | +7.48% | +3.38% to +11.79% |
| gramschmidt | confirm | entry | 1.055× | 1.031× | +2.37% | +0.01% to +4.95% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
