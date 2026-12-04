# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.190× | 0.975× | +22.06% | +17.46% to +31.65% |
| durbin | screen | entry | 1.290× | 1.128× | +14.33% | +5.69% to +17.68% |
| durbin | confirm | whole | 1.122× | 0.915× | +22.69% | +7.93% to +31.49% |
| durbin | confirm | entry | 1.200× | 1.083× | +10.78% | +5.89% to +16.10% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
