# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.091× | 1.061× | +2.87% | -2.19% to +6.38% |
| gramschmidt | screen | entry | 1.084× | 0.988× | +9.75% | -1.70% to +14.83% |
| gramschmidt | confirm | whole | 1.108× | 1.096× | +1.08% | -3.76% to +6.08% |
| gramschmidt | confirm | entry | 1.054× | 0.994× | +6.01% | +1.75% to +10.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
