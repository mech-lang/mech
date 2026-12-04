# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.076× | 0.938× | +14.65% | +2.40% to +24.65% |
| durbin | screen | entry | 1.247× | 1.082× | +15.20% | +7.30% to +25.77% |
| durbin | confirm | whole | 1.145× | 0.964× | +18.78% | +12.21% to +31.92% |
| durbin | confirm | entry | 1.200× | 1.083× | +10.78% | +0.07% to +22.70% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
