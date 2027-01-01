# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.949× | 1.000× | -5.14% | -12.45% to +2.65% |
| durbin | screen | entry | 1.016× | 0.968× | +5.00% | +0.00% to +6.87% |
| durbin | confirm | whole | 0.901× | 0.927× | -2.72% | -12.18% to +5.38% |
| durbin | confirm | entry | 1.000× | 0.984× | +1.63% | -3.25% to +10.39% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
