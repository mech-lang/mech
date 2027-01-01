# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.907× | 0.947× | -4.17% | -9.28% to +0.00% |
| durbin | screen | entry | 1.016× | 1.000× | +1.59% | -7.56% to +4.92% |
| durbin | confirm | whole | 0.949× | 0.987× | -3.90% | -7.50% to +2.66% |
| durbin | confirm | entry | 1.033× | 0.984× | +4.96% | -4.88% to +10.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
