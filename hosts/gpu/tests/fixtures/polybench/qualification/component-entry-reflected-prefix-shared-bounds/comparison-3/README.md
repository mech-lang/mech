# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.948× | 0.923× | +2.70% | -8.11% to +5.69% |
| durbin | screen | entry | 1.032× | 1.000× | +3.15% | -4.55% to +9.38% |
| durbin | confirm | whole | 0.963× | 0.900× | +7.00% | +0.06% to +14.68% |
| durbin | confirm | entry | 1.049× | 1.065× | -1.49% | -6.11% to +6.42% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
