# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.084× | 1.084× | +0.01% | -3.77% to +4.53% |
| gramschmidt | screen | entry | 1.036× | 1.006× | +2.99% | -2.30% to +6.68% |
| gramschmidt | confirm | whole | 1.102× | 1.084× | +1.65% | -3.33% to +5.08% |
| gramschmidt | confirm | entry | 1.024× | 1.030× | -0.60% | -7.68% to +4.78% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
